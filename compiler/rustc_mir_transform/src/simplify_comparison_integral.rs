use rustc_middle::mir::{
    BasicBlock, BinOp, Body, Operand, Place, Rvalue, StatementKind, SwitchTargets, TerminatorKind,
};
use rustc_middle::ty::{self, TyCtxt};
use tracing::trace;

use crate::PassPolicy;
use crate::ssa::SsaDefinitions;

/// Pass to convert `if` conditions on integrals into switches on the integral.
/// For an example, it turns something like
///
/// ```ignore (MIR)
/// _3 = Eq(move _4, const 43i32);
/// switchInt(_3) -> [false: bb2, otherwise: bb3];
/// ```
///
/// into:
///
/// ```ignore (MIR)
/// switchInt(_4) -> [43i32: bb3, otherwise: bb2];
/// ```
pub(super) struct SimplifyComparisonIntegral;

impl<'tcx> crate::MirPass<'tcx> for SimplifyComparisonIntegral {
    fn policy(&self, ctx: &crate::PassCtx<'_>) -> PassPolicy {
        PassPolicy::optional(ctx.mir_opt_level() >= 2)
    }

    fn run_pass(&self, tcx: TyCtxt<'tcx>, body: &mut Body<'tcx>) {
        trace!("Running SimplifyComparisonIntegral on {:?}", body.source);

        let helper = OptimizationFinder { body };
        let opts = helper.find_optimizations(tcx);
        if opts.is_empty() {
            return;
        }
        let bbs = body.basic_blocks_mut();
        for opt in opts {
            trace!("SUCCESS: Applying {:?}", opt);
            let bb = &mut bbs[opt.bb_idx];

            // if the integer being compared to a const integral is being moved into the
            // comparison, e.g `_2 = Eq(move _3, const 'x');`
            // we want to avoid making a double move later on in the switchInt on _3.
            // So to avoid `switchInt(move _3) -> ['x': bb2, otherwise: bb1];`,
            // we convert the move in the comparison statement to a copy.

            // unwrap is safe as we know this statement is an assign
            let (_, rhs) = bb.statements[opt.bin_op_stmt_idx].kind.as_assign_mut().unwrap();

            use Operand::*;
            match rhs {
                Rvalue::BinaryOp(_, (left @ Move(_), Constant(_))) => {
                    *left = Copy(opt.to_switch_on);
                }
                Rvalue::BinaryOp(_, (Constant(_), right @ Move(_))) => {
                    *right = Copy(opt.to_switch_on);
                }
                _ => (),
            }

            let targets = SwitchTargets::static_if(opt.value, opt.on_match, opt.otherwise);
            let terminator = &mut bb.terminator;
            terminator.kind =
                TerminatorKind::SwitchInt { discr: Operand::Copy(opt.to_switch_on), targets };
        }
    }
}

struct OptimizationFinder<'a, 'tcx> {
    body: &'a Body<'tcx>,
}

impl<'tcx> OptimizationFinder<'_, 'tcx> {
    fn find_optimizations(&self, tcx: TyCtxt<'tcx>) -> Vec<OptimizationInfo<'tcx>> {
        // Only SSA status is needed, so skip use counts and copy classes.
        // Build this information at most once, after the local checks succeed.
        let mut ssa = None;
        self.body
            .basic_blocks
            .iter_enumerated()
            .filter_map(|(bb_idx, bb)| {
                // find switch
                let (discr, targets) = bb.terminator.kind.as_switch()?;
                let (case, first, fallback) = targets.as_static_if()?;
                // Both boolean outcomes would otherwise select the fallback.
                if case > 1 {
                    return None;
                }
                let place_switched_on = discr.place()?;
                if !place_switched_on.is_stable_offset() {
                    return None;
                }

                // find the statement that assigns the place being switched on
                bb.statements.iter().enumerate().rev().find_map(|(stmt_idx, stmt)| {
                    let (lhs, Rvalue::BinaryOp(op, operands)) = stmt.kind.as_assign()? else {
                        return None;
                    };
                    if *lhs != place_switched_on
                        || !matches!(
                            op,
                            BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge
                        )
                    {
                        return None;
                    }
                    let (op, value, to_switch_on) =
                        find_branch_value_info(*op, &operands.0, &operands.1)?;

                    // Both storage markers invalidate the value before its new use.
                    if bb.statements[stmt_idx + 1..].iter().any(|stmt| {
                        matches!(
                            stmt.kind,
                            StatementKind::StorageLive(local) | StatementKind::StorageDead(local)
                                if local == to_switch_on.local
                        )
                    }) {
                        return None;
                    }

                    let ssa = ssa.get_or_insert_with(|| {
                        SsaDefinitions::new(tcx, self.body, self.body.typing_env(tcx))
                    });
                    if !ssa.is_ssa(place_switched_on.local) || !ssa.is_ssa(to_switch_on.local) {
                        return None;
                    }

                    // Equality takes the true edge on a match, inequality the false edge.
                    let (on_match, otherwise) = if case == u128::from(op == BinOp::Eq) {
                        (first, fallback)
                    } else {
                        (fallback, first)
                    };
                    Some(OptimizationInfo {
                        bin_op_stmt_idx: stmt_idx,
                        bb_idx,
                        to_switch_on,
                        value,
                        on_match,
                        otherwise,
                    })
                })
            })
            .collect()
    }
}

// Only a singleton (or its complement) can use a switch with a single explicit
// target. Normalize the comparison so the constant is on the right.
fn unsigned_endpoint(op: BinOp, constant_left: bool, n: u128, max: u128) -> Option<(BinOp, u128)> {
    use BinOp::*;
    let op = match (op, constant_left) {
        (Lt, true) => Gt,
        (Le, true) => Ge,
        (Gt, true) => Lt,
        (Ge, true) => Le,
        _ => op,
    };
    match (op, n) {
        (Lt, 1) | (Le, 0) => Some((Eq, 0)),
        (Ge, 1) | (Gt, 0) => Some((Ne, 0)),
        (Ge, n) if n == max => Some((Eq, max)),
        (Gt, n) if n == max - 1 => Some((Eq, max)),
        (Lt, n) if n == max => Some((Ne, max)),
        (Le, n) if n == max - 1 => Some((Ne, max)),
        _ => None,
    }
}

fn find_branch_value_info<'tcx>(
    op: BinOp,
    left: &Operand<'tcx>,
    right: &Operand<'tcx>,
) -> Option<(BinOp, u128, Place<'tcx>)> {
    // check that either left or right is a constant.
    // if any are, we can use the other to switch on, and the constant as a value in a switch
    use Operand::*;
    match (left, right) {
        (Constant(branch_value), Copy(to_switch_on) | Move(to_switch_on))
        | (Copy(to_switch_on) | Move(to_switch_on), Constant(branch_value)) => {
            if !to_switch_on.is_stable_offset() {
                return None;
            }
            let branch_value_ty = branch_value.const_.ty();
            // we only want to apply this optimization if we are matching on integrals (and chars),
            // as it is not possible to switch on floats
            if !branch_value_ty.is_integral() && !branch_value_ty.is_char() {
                return None;
            };
            // ScalarInt already carries the target width, including for isize/usize.
            let value = branch_value.const_.try_to_scalar_int()?;
            let size = value.size();
            let bits = value.to_bits(size);
            if matches!(op, BinOp::Eq | BinOp::Ne) {
                return Some((op, bits, *to_switch_on));
            }
            // Flipping the sign bit maps signed order to unsigned order.
            // SwitchInt still needs the original target-width bit pattern.
            let (bias, max) = match branch_value_ty.kind() {
                ty::Uint(_) => (0, size.unsigned_int_max()),
                ty::Int(_) => (1_u128 << (size.bits() - 1), size.unsigned_int_max()),
                ty::Char => (0, char::MAX as u128),
                _ => return None,
            };
            let (op, key) = unsigned_endpoint(op, matches!(left, Constant(_)), bits ^ bias, max)?;
            Some((op, key ^ bias, *to_switch_on))
        }
        _ => None,
    }
}

#[derive(Debug)]
struct OptimizationInfo<'tcx> {
    /// Basic block to apply the optimization
    bb_idx: BasicBlock,
    /// Statement index of the original comparison
    bin_op_stmt_idx: usize,
    /// Place that needs to be switched on. This place is of type integral
    to_switch_on: Place<'tcx>,
    value: u128,
    on_match: BasicBlock,
    otherwise: BasicBlock,
}
