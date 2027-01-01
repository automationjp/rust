use rustc_middle::mir::visit::*;
use rustc_middle::mir::*;
use rustc_middle::ty::{self, Ty, TyCtxt};
use rustc_span::bug;

const INSTR_COST: usize = 5;
const CALL_PENALTY: usize = 25;
const LANDINGPAD_PENALTY: usize = 50;
const RESUME_PENALTY: usize = 45;
const LARGE_SWITCH_PENALTY: usize = 20;
const CONST_SWITCH_BONUS: usize = 10;

// Defer the extra pass over all terminators until the bonus can change
// the decision. Subtract only after the threshold check to avoid overflow.
fn within_threshold(cost: usize, threshold: usize, single_call: impl FnOnce() -> bool) -> bool {
    cost <= threshold || (cost - threshold <= CALL_PENALTY && single_call())
}

#[cfg(test)]
mod tests;

/// Verify that the callee body is compatible with the caller.
#[derive(Clone)]
pub(super) struct CostChecker<'b, 'tcx> {
    tcx: TyCtxt<'tcx>,
    typing_env: ty::TypingEnv<'tcx>,
    penalty: usize,
    bonus: usize,
    discount_ub_checks: bool,
    drop_cleanup: Option<BasicBlock>,
    callee_body: &'b Body<'tcx>,
    instance: Option<ty::Instance<'tcx>>,
}

impl<'b, 'tcx> CostChecker<'b, 'tcx> {
    pub(super) fn new(
        tcx: TyCtxt<'tcx>,
        typing_env: ty::TypingEnv<'tcx>,
        instance: Option<ty::Instance<'tcx>>,
        callee_body: &'b Body<'tcx>,
    ) -> CostChecker<'b, 'tcx> {
        CostChecker {
            tcx,
            typing_env,
            callee_body,
            instance,
            penalty: 0,
            bonus: 0,
            discount_ub_checks: !tcx
                .sess
                .opts
                .unstable_opts
                .inline_mir_preserve_debug
                .unwrap_or(tcx.sess.ub_checks()),
            drop_cleanup: None,
        }
    }

    /// Only the inliner applies the single-call bonus. Check the whole
    /// callee, including any cleanup blocks omitted by the inline traversal.
    pub(super) fn fits_inline_threshold(&self, threshold: usize) -> bool {
        within_threshold(self.cost(), threshold, || {
            let mut calls =
                self.callee_body.basic_blocks.iter().filter(|bbd| is_call_like(&bbd.terminator));
            calls.next().is_some() && calls.next().is_none()
        })
    }

    // Reuse the instantiated drop decision for CFG traversal. A cleanup
    // edge on a drop that simplifies to a goto must not contribute any cost.
    pub(super) fn visit_inline_block(
        &mut self,
        bb: BasicBlock,
        data: &BasicBlockData<'tcx>,
    ) -> Option<BasicBlock> {
        self.drop_cleanup = None;
        self.visit_basic_block_data(bb, data);
        self.drop_cleanup
    }

    pub(super) fn cost(&self) -> usize {
        usize::saturating_sub(self.penalty, self.bonus)
    }

    fn instantiate_ty(&self, v: Ty<'tcx>) -> Ty<'tcx> {
        if let Some(instance) = self.instance {
            instance.instantiate_mir(self.tcx, ty::EarlyBinder::bind(self.tcx, v))
        } else {
            v
        }
    }
}

impl<'tcx> Visitor<'tcx> for CostChecker<'_, 'tcx> {
    fn visit_operand(&mut self, operand: &Operand<'tcx>, _: Location) {
        // Only scan operands when UB checks can be discounted. The bonus
        // offsets the cost of the call that uses the runtime check later.
        if matches!(operand, Operand::RuntimeChecks(RuntimeChecks::UbChecks)) {
            self.bonus += CALL_PENALTY;
        }
    }

    fn visit_statement(&mut self, statement: &Statement<'tcx>, loc: Location) {
        // Most costs are in rvalues and terminators, not in statements.
        match statement.kind {
            StatementKind::Intrinsic(ref ndi) => {
                self.penalty += match **ndi {
                    NonDivergingIntrinsic::Assume(..) => INSTR_COST,
                    NonDivergingIntrinsic::CopyNonOverlapping(..) => CALL_PENALTY,
                };
                if self.discount_ub_checks {
                    self.super_statement(statement, loc);
                }
            }
            StatementKind::Assign((_, Rvalue::Use(Operand::Constant(ref constant), _)))
                if matches!(constant.const_, Const::Val(ConstValue::ZeroSized, _)) =>
            {
                // Assigning a ZST constant emits no code.
            }
            StatementKind::Assign((_, ref rvalue)) => {
                self.penalty += INSTR_COST;
                if self.discount_ub_checks {
                    self.visit_rvalue(rvalue, loc);
                }
            }
            _ => {}
        }
    }

    fn visit_terminator(&mut self, terminator: &Terminator<'tcx>, loc: Location) {
        match &terminator.kind {
            TerminatorKind::Drop { place, unwind, .. } => {
                // If the place doesn't actually need dropping, treat it like a regular goto.
                let ty = self.instantiate_ty(place.ty(self.callee_body, self.tcx).ty);
                if ty.needs_drop(self.tcx, self.typing_env) {
                    self.penalty += CALL_PENALTY;
                    if let UnwindAction::Cleanup(target) = unwind {
                        self.drop_cleanup = Some(*target);
                        self.penalty += LANDINGPAD_PENALTY;
                    }
                }
            }
            TerminatorKind::Call { func, unwind, .. } => {
                self.penalty += if let Some((def_id, ..)) = func.const_fn_def()
                    && self.tcx.intrinsic(def_id).is_some()
                {
                    // Don't give intrinsics the extra penalty for calls
                    INSTR_COST
                } else {
                    CALL_PENALTY
                };
                if let UnwindAction::Cleanup(_) = unwind {
                    self.penalty += LANDINGPAD_PENALTY;
                }
            }
            TerminatorKind::TailCall { .. } => {
                self.penalty += CALL_PENALTY;
            }
            TerminatorKind::SwitchInt { discr, targets } => {
                if matches!(discr, Operand::Constant(_) | Operand::RuntimeChecks(_)) {
                    // Not only will this become a `Goto`, but likely other
                    // things will be removable as unreachable.
                    self.bonus += CONST_SWITCH_BONUS;
                } else if targets.all_targets().len() > 3 {
                    // More than false/true/unreachable gets extra cost.
                    self.penalty += LARGE_SWITCH_PENALTY;
                } else {
                    self.penalty += INSTR_COST;
                }
            }
            TerminatorKind::Assert { unwind, msg, .. } => {
                self.penalty += if msg.is_optional_overflow_check()
                    && !self
                        .tcx
                        .sess
                        .opts
                        .unstable_opts
                        .inline_mir_preserve_debug
                        .unwrap_or(self.tcx.sess.overflow_checks())
                {
                    INSTR_COST
                } else {
                    CALL_PENALTY
                };
                if let UnwindAction::Cleanup(_) = unwind {
                    self.penalty += LANDINGPAD_PENALTY;
                }
            }
            TerminatorKind::UnwindResume => self.penalty += RESUME_PENALTY,
            TerminatorKind::InlineAsm { unwind, .. } => {
                self.penalty += INSTR_COST;
                if let UnwindAction::Cleanup(_) = unwind {
                    self.penalty += LANDINGPAD_PENALTY;
                }
            }
            TerminatorKind::Unreachable => {
                self.bonus += INSTR_COST;
            }
            TerminatorKind::Goto { .. } | TerminatorKind::Return => {}
            TerminatorKind::UnwindTerminate(..) => {}
            kind @ (TerminatorKind::FalseUnwind { .. }
            | TerminatorKind::FalseEdge { .. }
            | TerminatorKind::Yield { .. }
            | TerminatorKind::CoroutineDrop) => {
                bug!("{kind:?} should not be in runtime MIR");
            }
        }
        if self.discount_ub_checks {
            self.super_terminator(terminator, loc);
        }
    }
}

/// A terminator that's more call-like (might do a bunch of work, might panic, etc)
/// than it is goto-/return-like (no side effects, etc).
///
/// Used to treat multi-call functions (which could inline exponentially)
/// different from those that only do one or none of these "complex" things.
pub(super) fn is_call_like(terminator: &Terminator<'_>) -> bool {
    use TerminatorKind::*;
    match terminator.kind {
        Call { .. } | TailCall { .. } | Drop { .. } | Assert { .. } | InlineAsm { .. } => true,

        Goto { .. }
        | SwitchInt { .. }
        | UnwindResume
        | UnwindTerminate(_)
        | Return
        | Unreachable => false,

        Yield { .. } | CoroutineDrop | FalseEdge { .. } | FalseUnwind { .. } => {
            unreachable!()
        }
    }
}
