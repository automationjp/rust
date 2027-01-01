//! A pass that propagates the known ranges of SSA locals.
//! We can know the ranges of SSA locals in certain locations for the following code:
//! ```
//! fn foo(a: u32) {
//!   let b = a < 9; // the integer representation of b is within the full range [0, 2).
//!   if b {
//!     let c = b; // c is true since b is within the range [1, 2).
//!     let d = a < 8; // d is true since a is within the range [0, 9).
//!   }
//! }
//! ```
use rustc_abi::WrappingRange;
use rustc_const_eval::interpret::Scalar;
use rustc_data_structures::fx::FxHashMap;
use rustc_data_structures::graph::dominators::Dominators;
use rustc_middle::mir::basic_blocks::Predecessors;
use rustc_middle::mir::visit::MutVisitor;
use rustc_middle::mir::{BasicBlock, Body, Location, Operand, Place, TerminatorKind, *};
use rustc_middle::ty::{self, TyCtxt, TypingEnv};
use rustc_span::DUMMY_SP;
use smallvec::SmallVec;

use crate::PassPolicy;
use crate::ssa::SsaUses;

pub(super) struct SsaRangePropagation;

// Check terminators first so that bodies with branches need no statement scan.
// An Assume can introduce a fact even in a single straight-line block.
fn has_range_source(body: &Body<'_>) -> bool {
    body.basic_blocks.iter().any(|bb| {
        matches!(
            bb.terminator.kind,
            TerminatorKind::SwitchInt { .. } | TerminatorKind::Assert { .. }
        )
    }) || body.basic_blocks.iter().any(|bb| {
        bb.statements.iter().any(|stmt| {
            matches!(&stmt.kind, StatementKind::Intrinsic(NonDivergingIntrinsic::Assume(_)))
        })
    })
}

impl<'tcx> crate::MirPass<'tcx> for SsaRangePropagation {
    fn policy(&self, ctx: &crate::PassCtx<'_>) -> PassPolicy {
        PassPolicy::optional(ctx.mir_opt_level() >= 2)
    }

    fn run_pass(&self, tcx: TyCtxt<'tcx>, body: &mut Body<'tcx>) {
        if !has_range_source(body) {
            return;
        }
        let typing_env = body.typing_env(tcx);
        let ssa = SsaUses::new(tcx, body, typing_env);
        let cfg_cache = body.basic_blocks.cfg_cache();
        let dominators = cfg_cache.dominators(&body.basic_blocks);
        let predecessors = cfg_cache.predecessors(&body.basic_blocks);
        let mut range_set =
            RangeSet::new(tcx, typing_env, &ssa, &body.local_decls, dominators, predecessors);

        for &bb in cfg_cache.reverse_postorder(&body.basic_blocks) {
            let data = &mut body.basic_blocks.as_mut_preserves_cfg()[bb];
            range_set.visit_basic_block_data(bb, data);
            range_set.record_comparison(bb, data);
        }
    }
}

struct RangeSet<'tcx, 'body, 'a> {
    tcx: TyCtxt<'tcx>,
    typing_env: TypingEnv<'tcx>,
    ssa: &'a SsaUses,
    local_decls: &'body LocalDecls<'tcx>,
    dominators: &'a Dominators<BasicBlock>,
    /// Most places have only one range. Keep it in the map entry to avoid
    /// allocating a separate buffer for each of those places.
    ranges: FxHashMap<Place<'tcx>, SmallVec<[(Location, WrappingRange); 1]>>,
    /// Only singleton ranges can replace individual operands with constants.
    has_singleton: bool,
    predecessors: &'a Predecessors,
}

impl<'tcx, 'body, 'a> RangeSet<'tcx, 'body, 'a> {
    fn new(
        tcx: TyCtxt<'tcx>,
        typing_env: TypingEnv<'tcx>,
        ssa: &'a SsaUses,
        local_decls: &'body LocalDecls<'tcx>,
        dominators: &'a Dominators<BasicBlock>,
        predecessors: &'a Predecessors,
    ) -> Self {
        RangeSet {
            tcx,
            typing_env,
            ssa,
            local_decls,
            dominators,
            ranges: FxHashMap::default(),
            has_singleton: false,
            predecessors,
        }
    }

    fn has_unique_predecessor(&self, bb: BasicBlock) -> bool {
        self.predecessors[bb].len() == 1
    }

    /// Create a new known range at the location.
    fn insert_range(&mut self, place: Place<'tcx>, location: Location, range: WrappingRange) {
        assert!(self.is_ssa(place));
        self.has_singleton |= range.start == range.end;
        self.ranges.entry(place).or_default().push((location, range));
    }

    // Normalize a comparison to "local op constant". Only equality is valid
    // for signed inputs here: the ranges below are ordered by unsigned bits.
    fn comparison(
        &self,
        rhs: &Rvalue<'tcx>,
        for_branch: bool,
    ) -> Option<(Place<'tcx>, BinOp, u128, u128)> {
        let Rvalue::BinaryOp(op, operands) = rhs else { return None };
        if !matches!(op, BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge) {
            return None;
        }
        let (input, constant, op) = match operands.as_ref() {
            (input, Operand::Constant(c)) => (input, c.const_, *op),
            (Operand::Constant(c), input) => {
                let swapped = match op {
                    BinOp::Lt => BinOp::Gt,
                    BinOp::Le => BinOp::Ge,
                    BinOp::Gt => BinOp::Lt,
                    BinOp::Ge => BinOp::Le,
                    _ => *op,
                };
                (input, c.const_, swapped)
            }
            _ => return None,
        };
        // A final use can consume a known range, but recording new facts for
        // that use would be pointless. Never carry facts past a move.
        let input = match input {
            Operand::Copy(place) => *place,
            Operand::Move(place) if !for_branch => *place,
            _ => return None,
        };
        let local = input.as_local()?;
        let ty = self.local_decls[local].ty;
        if !(matches!(ty.kind(), ty::Uint(_))
            || (ty.is_integral() && matches!(op, BinOp::Eq | BinOp::Ne)))
            || constant.ty() != ty
            || (for_branch && (!self.is_ssa(input) || self.ssa.num_direct_uses(local) < 2))
        {
            return None;
        }
        let value = constant.try_to_scalar_int()?;
        Some((input, op, value.to_bits(value.size()), value.size().unsigned_int_max()))
    }

    fn record_comparison(&mut self, bb: BasicBlock, data: &BasicBlockData<'tcx>) {
        let (discr, expected, hit, miss) = match &data.terminator.kind {
            TerminatorKind::SwitchInt { discr, targets } => {
                let Some((case, hit, miss)) = targets.as_static_if() else { return };
                // A case outside the boolean domain sends both outcomes to the fallback.
                if case > 1 {
                    return;
                }
                (discr, case != 0, hit, Some(miss))
            }
            // An index check establishes a lower bound on the slice length
            // on success. Never propagate that bound into the unwind path.
            TerminatorKind::Assert { cond, expected, target, msg, .. }
                if !msg.is_optional_overflow_check() =>
            {
                (cond, *expected, *target, None)
            }
            _ => return,
        };
        let Some((test, rhs)) = data.statements.last().and_then(|stmt| stmt.kind.as_assign())
        else {
            return;
        };
        if test.as_local().is_none() || discr.place() != Some(*test) || !self.is_ssa(*test) {
            return;
        }
        let Some((input, op, bits, max)) = self.comparison(rhs, true) else { return };

        // Carry the other endpoint through nested guards, e.g. x >= 8 && x < 16.
        let source = Location { block: bb, statement_index: data.statements.len() };
        let prior = self.get_range(&input, source);
        // Only record facts for an edge that is the sole entry to its target.
        let unsigned = matches!(self.local_decls[input.local].ty.kind(), ty::Uint(_));
        let mut record = |outcome: bool, start, end| {
            let Some(target) = (if outcome == expected { Some(hit) } else { miss }) else {
                return;
            };
            if target != bb
                && target != START_BLOCK
                && self.has_unique_predecessor(target)
                && let Some(range) = narrow_range(prior, WrappingRange { start, end })
            {
                self.insert_range(input, target.start_location(), range);
            }
        };
        if matches!(op, BinOp::Eq | BinOp::Ne) {
            record(op == BinOp::Eq, bits, bits);
            // Excluding an endpoint keeps the interval contiguous. For an
            // interior value the unequal edge would need two disjoint ranges.
            if unsigned {
                let WrappingRange { start, end } =
                    prior.unwrap_or(WrappingRange { start: 0, end: max });
                if start < end {
                    if bits == start {
                        record(op == BinOp::Ne, start + 1, end);
                    } else if bits == end {
                        record(op == BinOp::Ne, start, end - 1);
                    }
                }
            }
        } else if let Some((lower, last)) = split_unsigned(op, bits, max) {
            record(lower, 0, last);
            record(!lower, last + 1, max);
        }
    }

    fn simplify_comparison(&self, rhs: &Rvalue<'tcx>, location: Location) -> Option<bool> {
        if let Rvalue::BinaryOp(op, operands) = rhs
            && matches!(op, BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge)
            && let (Some(left), Some(right)) = (operands.0.place(), operands.1.place())
        {
            // Separate guards on the index and length can imply index < length.
            let ty = self.local_decls[left.as_local()?].ty;
            if !matches!(ty.kind(), ty::Uint(_)) || ty != self.local_decls[right.as_local()?].ty {
                return None;
            }
            // Only SSA places are entered into the range map.
            let a = self.get_range(&left, location)?;
            let b = self.get_range(&right, location)?;
            return test_ranges(*op, a, b);
        }
        let (input, op, bits, _) = self.comparison(rhs, false)?;
        let range = self.get_range(&input, location)?;
        test_ranges(op, range, WrappingRange { start: bits, end: bits })
    }

    // A branch bounding the length and an operation bounding the index can
    // jointly prove a bounds check, even when neither operand is constant.
    fn bounded_index(
        &self,
        rhs: &Rvalue<'tcx>,
        location: Location,
    ) -> Option<(Place<'tcx>, WrappingRange, bool)> {
        if let Rvalue::Cast(CastKind::IntToInt, operand, to) = rhs {
            let input = operand.place()?;
            let from = self.local_decls[input.as_local()?].ty;
            let ty::Uint(src) = from.kind() else { return None };
            let ty::Uint(dst) = to.kind() else { return None };
            if !self.is_ssa(input) {
                return None;
            }
            let pointer_bits = self.tcx.data_layout.pointer_size().bits();
            let src_width = src.bit_width().unwrap_or(pointer_bits);
            let dst_width = dst.bit_width().unwrap_or(pointer_bits);
            let range = match self.get_range(&input, location) {
                Some(range) => range,
                // Only widening can give a useful bound without a prior range.
                None if src_width < dst_width => {
                    WrappingRange::full(rustc_abi::Size::from_bits(src_width))
                }
                None => return None,
            };
            // Truncation translates the whole interval by the same amount
            // if all discarded bits agree. Two fitting endpoints alone do
            // not rule out a wrap between them.
            let max = rustc_abi::Size::from_bits(dst_width).unsigned_int_max();
            if range.start > range.end || (range.start ^ range.end) > max {
                return None;
            }
            let range = WrappingRange { start: range.start & max, end: range.end & max };
            return Some((input, range, false));
        }
        if let Rvalue::UnaryOp(UnOp::Not, operand) = rhs {
            let input = operand.place()?;
            let range = self.get_range(&input, location)?;
            let ty::Uint(uint) = self.local_decls[input.as_local()?].ty.kind() else {
                return None;
            };
            if range.start > range.end {
                return None;
            }
            // Unsigned complement reverses order within the operand width.
            let width =
                uint.bit_width().unwrap_or_else(|| self.tcx.data_layout.pointer_size().bits());
            let max = rustc_abi::Size::from_bits(width).unsigned_int_max();
            let range = WrappingRange { start: max ^ range.end, end: max ^ range.start };
            return Some((input, range, false));
        }
        let Rvalue::BinaryOp(op, args) = rhs else { return None };
        if matches!(op, BinOp::Shr | BinOp::Shl)
            && let (Some(left), Some(right)) = (args.0.place(), args.1.place())
        {
            let count = self.get_range(&right, location)?;
            if !matches!(self.local_decls[right.as_local()?].ty.kind(), ty::Uint(_)) {
                return None;
            }
            let ty::Uint(uint) = self.local_decls[left.as_local()?].ty.kind() else {
                return None;
            };
            let width =
                uint.bit_width().unwrap_or_else(|| self.tcx.data_layout.pointer_size().bits());
            let size = rustc_abi::Size::from_bits(width);
            let input =
                self.get_range(&left, location).unwrap_or_else(|| WrappingRange::full(size));
            return Some((left, shift_range(*op, input, count, width)?, false));
        }
        if !self.ranges.is_empty()
            && matches!(
                op,
                BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::BitOr | BinOp::BitXor | BinOp::BitAnd
            )
            && let (Some(left), Some(right)) = (args.0.place(), args.1.place())
        {
            let ty = self.local_decls[left.as_local()?].ty;
            let ty::Uint(uint) = ty.kind() else { return None };
            if ty != self.local_decls[right.as_local()?].ty {
                return None;
            }
            let left_range = self.get_range(&left, location);
            // A mask bounds AND from above and a tag bounds OR from
            // below, even if the other input is completely unknown.
            if left_range.is_none() && !matches!(op, BinOp::BitAnd | BinOp::BitOr) {
                return None;
            }
            let right_range = self.get_range(&right, location);
            let width =
                uint.bit_width().unwrap_or_else(|| self.tcx.data_layout.pointer_size().bits());
            let max = rustc_abi::Size::from_bits(width).unsigned_int_max();
            let range = match (left_range, right_range) {
                (Some(a), Some(b)) => pair_range(*op, a, b, max)?,
                (Some(r), None) | (None, Some(r)) if r.start <= r.end => match op {
                    BinOp::BitAnd if r.end < max => WrappingRange { start: 0, end: r.end },
                    BinOp::BitOr if r.start > 0 => WrappingRange { start: r.start, end: max },
                    _ => return None,
                },
                _ => return None,
            };
            return Some((left, range, false));
        }
        if matches!(
            op,
            BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Shl | BinOp::BitOr | BinOp::BitXor
        ) {
            if self.ranges.is_empty() {
                return None;
            }
            let (operand, constant, constant_left) = match args.as_ref() {
                (x, Operand::Constant(c)) => (x, c.const_, false),
                (Operand::Constant(c), x) => (x, c.const_, true),
                _ => return None,
            };
            // Only SSA places are in the range map. A temporary such as
            // `sum % 11` may be moved into `11 - tmp`; keep that move intact.
            let input = operand.place()?;
            let prior = self.get_range(&input, location)?;
            let ty = self.local_decls[input.as_local()?].ty;
            let ty::Uint(src) = ty.kind() else { return None };
            let n = constant.try_to_scalar_int()?;
            let bits = n.to_bits(n.size());
            let range = if *op == BinOp::Shl {
                let width =
                    src.bit_width().unwrap_or_else(|| self.tcx.data_layout.pointer_size().bits());
                if constant_left || bits >= u128::from(width) {
                    return None;
                }
                let max = rustc_abi::Size::from_bits(width).unsigned_int_max();
                offset_range(BinOp::Mul, prior, 1_u128 << bits, false, max)?
            } else {
                if constant.ty() != ty {
                    return None;
                }
                offset_range(*op, prior, bits, constant_left, n.size().unsigned_int_max())?
            };
            return Some((input, range, false));
        }
        if matches!(op, BinOp::Div | BinOp::Rem)
            && let (Some(left), Some(right)) = (args.0.place(), args.1.place())
        {
            // A bounded divisor is enough to bound a remainder even when
            // nothing is known about the dividend. Keep both operands and
            // the division-by-zero check intact.
            let divisor = self.get_range(&right, location)?;
            let ty = self.local_decls[right.as_local()?].ty;
            let ty::Uint(uint) = ty.kind() else { return None };
            if ty != self.local_decls[left.as_local()?].ty {
                return None;
            }
            let dividend = self.get_range(&left, location).unwrap_or_else(|| {
                let width =
                    uint.bit_width().unwrap_or_else(|| self.tcx.data_layout.pointer_size().bits());
                WrappingRange::full(rustc_abi::Size::from_bits(width))
            });
            return Some((left, division_range(*op, dividend, divisor)?, false));
        }
        if !matches!(op, BinOp::Rem | BinOp::Div | BinOp::BitAnd | BinOp::Shr) {
            return None;
        }
        let (operand, constant) = match args.as_ref() {
            (x, Operand::Constant(c)) => (x, c.const_),
            (Operand::Constant(c), x) if *op == BinOp::BitAnd => (x, c.const_),
            _ => return None,
        };
        let input = operand.place()?;
        let ty = self.local_decls[input.as_local()?].ty;
        let ty::Uint(src) = ty.kind() else { return None };
        if !self.is_ssa(input) {
            return None;
        }
        let n = constant.try_to_scalar_int()?;
        let size = if *op == BinOp::Shr {
            // A shift count can have a different integer type than the shifted value.
            let width =
                src.bit_width().unwrap_or_else(|| self.tcx.data_layout.pointer_size().bits());
            rustc_abi::Size::from_bits(width)
        } else if constant.ty() == ty {
            n.size()
        } else {
            return None;
        };
        let prior = self.get_range(&input, location).unwrap_or_else(|| WrappingRange::full(size));
        let (result, unchanged) = index_range(*op, n.to_bits(n.size()), prior, size.bits())?;
        // A moved temporary carries the same range, but the identity rewrite
        // below emits a Copy. Keep the original operation for a Move.
        Some((input, result, unchanged && matches!(operand, Operand::Copy(_))))
    }

    /// Get the known range at the location.
    fn get_range(&self, place: &Place<'tcx>, location: Location) -> Option<WrappingRange> {
        let Some(ranges) = self.ranges.get(place) else {
            return None;
        };
        // FIXME: This should use the intersection of all valid ranges.
        let (_, range) = ranges
            .iter()
            .rev()
            .find(|(range_loc, _)| range_loc.dominates(location, &self.dominators))?;
        Some(*range)
    }

    fn try_as_constant(
        &mut self,
        place: Place<'tcx>,
        location: Location,
    ) -> Option<ConstOperand<'tcx>> {
        if let Some(range) = self.get_range(&place, location)
            && range.start == range.end
        {
            let ty = place.ty(self.local_decls, self.tcx).ty;
            let layout = self.tcx.layout_of(self.typing_env.as_query_input(ty)).ok()?;
            let value = ConstValue::Scalar(Scalar::from_uint(range.start, layout.size));
            let const_ = Const::Val(value, ty);
            return Some(ConstOperand { span: DUMMY_SP, user_ty: None, const_ });
        }
        None
    }

    // A range learned from the only use of a scalar cannot be consumed.
    // Projected places are conservative: their local can have indirect uses.
    fn can_reuse(&self, place: Place<'tcx>) -> bool {
        self.is_ssa(place)
            && place.as_local().is_none_or(|local| self.ssa.num_direct_uses(local) > 1)
    }

    fn is_ssa(&self, place: Place<'tcx>) -> bool {
        self.ssa.is_ssa(place.local) && place.is_stable_offset()
    }
}

// Return the outcome on the lower interval and its inclusive endpoint.
// Omit degenerate splits instead of forming an empty or wrapping interval.
fn split_unsigned(op: BinOp, bits: u128, max: u128) -> Option<(bool, u128)> {
    let last = match op {
        BinOp::Lt | BinOp::Ge => bits.checked_sub(1)?,
        BinOp::Le | BinOp::Gt if bits < max => bits,
        _ => return None,
    };
    Some((matches!(op, BinOp::Lt | BinOp::Le), last))
}

// Each explicit case excludes a value on the fallback edge. Only consecutive
// exclusions at either end tighten a nonwrapping interval. With fewer than 16
// targets, two small masks suffice even if the cases are out of order.
fn otherwise_range(
    input: WrappingRange,
    values: impl Iterator<Item = u128>,
) -> Option<WrappingRange> {
    let WrappingRange { start, end } = input;
    if start > end {
        return None;
    }
    let mut low = 0_u16;
    let mut high = 0_u16;
    for value in values {
        if value < start || value > end {
            continue;
        }
        if value - start < 16 {
            low |= 1 << (value - start);
        }
        if end - value < 16 {
            high |= 1 << (end - value);
        }
    }
    if (low | high) & 1 == 0 {
        return None;
    }
    let start = start.checked_add(u128::from(low.trailing_ones()))?;
    let end = end.checked_sub(u128::from(high.trailing_ones()))?;
    (start <= end).then_some(WrappingRange { start, end })
}

fn narrow_range(prior: Option<WrappingRange>, next: WrappingRange) -> Option<WrappingRange> {
    let Some(old) = prior else { return Some(next) };
    if old.start > old.end {
        return Some(next);
    }
    let start = old.start.max(next.start);
    let end = old.end.min(next.end);
    (start <= end).then_some(WrappingRange { start, end })
}

// The count can have a different width. Reject any shift requiring
// masking, and any left shift that could discard a significant bit.
fn shift_range(
    op: BinOp,
    input: WrappingRange,
    count: WrappingRange,
    width: u64,
) -> Option<WrappingRange> {
    if input.start > input.end || count.start > count.end || count.end >= u128::from(width) {
        return None;
    }
    match op {
        BinOp::Shr => {
            Some(WrappingRange { start: input.start >> count.end, end: input.end >> count.start })
        }
        BinOp::Shl => {
            let max = rustc_abi::Size::from_bits(width).unsigned_int_max();
            if input.end > max >> count.end {
                return None;
            }
            Some(WrappingRange { start: input.start << count.start, end: input.end << count.end })
        }
        _ => None,
    }
}

// Unsigned division increases with the dividend and decreases with the
// divisor. Remainders can wrap at any multiple, so do not divide endpoints.
fn division_range(op: BinOp, a: WrappingRange, b: WrappingRange) -> Option<WrappingRange> {
    if b.start == 0 || b.start > b.end || a.start > a.end {
        return None;
    }
    match op {
        BinOp::Div => Some(WrappingRange { start: a.start / b.end, end: a.end / b.start }),
        BinOp::Rem if a.end < b.start => Some(a),
        BinOp::Rem => {
            // If even the extreme quotients agree, every remainder has
            // the form x - q*y with the same q. In particular q*b.end
            // is at most a.start, so neither product can overflow.
            if a.start >= b.end {
                let q = a.start / b.end;
                if q == a.end / b.start {
                    return Some(WrappingRange {
                        start: a.start - q * b.end,
                        end: a.end - q * b.start,
                    });
                }
            }
            Some(WrappingRange { start: 0, end: a.end.min(b.end - 1) })
        }
        _ => None,
    }
}

// Two independently bounded indices, such as a row offset and a column.
// Keep the operation and its moves. Reject any possible wrap, including
// arithmetic overflowing u128 while computing the bound itself.
fn pair_range(op: BinOp, a: WrappingRange, b: WrappingRange, max: u128) -> Option<WrappingRange> {
    if a.start > a.end || b.start > b.end {
        return None;
    }
    let (start, end) = match op {
        BinOp::Add => (a.start.checked_add(b.start)?, a.end.checked_add(b.end)?),
        BinOp::Sub => (a.start.checked_sub(b.end)?, a.end.checked_sub(b.start)?),
        BinOp::Mul => (a.start.checked_mul(b.start)?, a.end.checked_mul(b.end)?),
        BinOp::BitAnd | BinOp::BitOr | BinOp::BitXor => {
            // Only the common prefixes are fixed. Applying a bitwise
            // operator just to the endpoints can miss interior extrema.
            let va = variable_bits(a.start, a.end);
            let vb = variable_bits(b.start, b.end);
            let fixed_a = a.start & !va;
            let fixed_b = b.start & !vb;
            let high_a = a.start | va;
            let high_b = b.start | vb;
            match op {
                BinOp::BitAnd => (fixed_a & fixed_b, (high_a & high_b).min(a.end).min(b.end)),
                BinOp::BitOr => ((fixed_a | fixed_b).max(a.start).max(b.start), high_a | high_b),
                _ => {
                    let variable = va | vb;
                    let bits = a.start ^ b.start;
                    (bits & !variable, bits | variable)
                }
            }
        }
        _ => return None,
    };
    (end <= max).then_some(WrappingRange { start, end })
}

// Reject the entire interval if any result would wrap at the target width.
// Subtracting from a constant reverses the order of the endpoints.
fn offset_range(
    op: BinOp,
    input: WrappingRange,
    n: u128,
    constant_left: bool,
    max: u128,
) -> Option<WrappingRange> {
    let WrappingRange { start, end } = input;
    if start > end || end > max || n > max {
        return None;
    }
    match op {
        // Changing only the common high bits translates the entire interval.
        // Checking the endpoints alone would miss a carry through a variable bit.
        BinOp::BitOr | BinOp::BitXor
            if n.trailing_zeros() >= u128::BITS - (start ^ end).leading_zeros() =>
        {
            let tag = |v| if op == BinOp::BitOr { v | n } else { v ^ n };
            Some(WrappingRange { start: tag(start), end: tag(end) })
        }
        BinOp::BitOr | BinOp::BitXor => {
            // The operand changes a variable bit, so the endpoints are not
            // necessarily extrema. Bound all possible suffixes instead.
            let variable = variable_bits(start, end);
            let prefix = start & !variable;
            let first = if op == BinOp::BitOr {
                // OR cannot decrease the input and sets every bit of n.
                (prefix | n).max(start)
            } else {
                (prefix ^ n) & !variable
            };
            let last = first | variable;
            (first != 0 || last != max).then_some(WrappingRange { start: first, end: last })
        }
        // A fixed stride preserves order only if no input can wrap.
        BinOp::Mul => {
            let last = end.checked_mul(n)?;
            (last <= max).then_some(WrappingRange { start: start * n, end: last })
        }
        BinOp::Add if end <= max - n => Some(WrappingRange { start: start + n, end: end + n }),
        BinOp::Sub if constant_left && end <= n => {
            Some(WrappingRange { start: n - end, end: n - start })
        }
        BinOp::Sub if !constant_left && start >= n => {
            Some(WrappingRange { start: start - n, end: end - n })
        }
        _ => None,
    }
}

// For a nonwrapping interval only the suffix starting at the highest
// differing bit can vary. Equal endpoints have an empty suffix.
fn variable_bits(start: u128, end: u128) -> u128 {
    u128::MAX.checked_shr((start ^ end).leading_zeros()).unwrap_or(0)
}

fn index_range(
    op: BinOp,
    n: u128,
    input: WrappingRange,
    width: u64,
) -> Option<(WrappingRange, bool)> {
    let WrappingRange { start, end } = input;
    if start > end {
        return None;
    }
    match op {
        BinOp::Rem if end < n => Some((input, true)),
        BinOp::Rem => {
            let max = n.checked_sub(1)?;
            let span = end - start;
            // Skip the remainder calculation for a full period or a range straddling n.
            if start >= n && span < max {
                let last = end % n;
                // Stepping back by the span stays in the same quotient exactly
                // when it does not cross the preceding multiple of n.
                if let Some(first) = last.checked_sub(span) {
                    return Some((WrappingRange { start: first, end: last }, false));
                }
            }
            Some((WrappingRange { start: 0, end: max }, false))
        }
        BinOp::Div if n != 0 => Some((WrappingRange { start: start / n, end: end / n }, n == 1)),
        // Never mask an invalid count. Negative signed counts read as unsigned
        // bits are at least 128, outside every supported left operand width.
        BinOp::Shr if n < u128::from(width) => {
            Some((WrappingRange { start: start >> n, end: end >> n }, n == 0))
        }
        BinOp::BitAnd if n.trailing_ones() >= u128::BITS - end.leading_zeros() => {
            Some((input, true))
        }
        BinOp::BitAnd => {
            let variable = variable_bits(start, end);
            if variable & !n == 0 {
                // Only fixed high bits are cleared. Every input loses the same offset.
                let range = WrappingRange { start: start & n, end: end & n };
                return Some((range, range.start == start));
            }
            // Masking variable bits can reorder the endpoints. Retain all
            // common ones and bound the result by both the mask and the input.
            let first = start & n & !variable;
            let last = ((start | variable) & n).min(end);
            Some((WrappingRange { start: first, end: last }, false))
        }
        _ => None,
    }
}

fn test_ranges(op: BinOp, a: WrappingRange, b: WrappingRange) -> Option<bool> {
    if a.start > a.end || b.start > b.end {
        return None;
    }
    match op {
        BinOp::Eq | BinOp::Ne if a.end < b.start || b.end < a.start => Some(op == BinOp::Ne),
        BinOp::Eq | BinOp::Ne if a.start == a.end && b.start == b.end => Some(op == BinOp::Eq),
        BinOp::Lt | BinOp::Ge if a.end < b.start => Some(op == BinOp::Lt),
        BinOp::Lt | BinOp::Ge if a.start >= b.end => Some(op == BinOp::Ge),
        BinOp::Le | BinOp::Gt if a.end <= b.start => Some(op == BinOp::Le),
        BinOp::Le | BinOp::Gt if a.start > b.end => Some(op == BinOp::Gt),
        _ => None,
    }
}

impl<'tcx> MutVisitor<'tcx> for RangeSet<'tcx, '_, '_> {
    fn tcx(&self) -> TyCtxt<'tcx> {
        self.tcx
    }

    fn visit_operand(&mut self, operand: &mut Operand<'tcx>, location: Location) {
        // Attempts to simplify an operand to a constant value.
        if let Some(place) = operand.place()
            && let Some(const_) = self.try_as_constant(place, location)
        {
            *operand = Operand::Constant(Box::new(const_));
        };
    }

    fn visit_statement(&mut self, statement: &mut Statement<'tcx>, location: Location) {
        if let Some((dest, rhs)) = statement.kind.as_assign_mut()
            && let Some((input, range, unchanged)) = self.bounded_index(rhs, location)
        {
            if unchanged {
                *rhs = Rvalue::Use(Operand::Copy(input), WithRetag::Yes);
            }
            if let Some(local) = dest.as_local()
                && self.is_ssa(*dest)
                && self.ssa.num_direct_uses(local) != 0
            {
                self.insert_range(*dest, location.successor_within_block(), range);
            }
        }
        if !self.ranges.is_empty() {
            // Check the relation before operand rewriting loses the SSA local.
            if let Some((_, rhs)) = statement.kind.as_assign_mut()
                && let Some(result) = self.simplify_comparison(rhs, location)
            {
                let constant = ConstOperand {
                    span: DUMMY_SP,
                    user_ty: None,
                    const_: Const::from_bool(self.tcx, result),
                };
                *rhs = Rvalue::Use(Operand::Constant(Box::new(constant)), WithRetag::Yes);
                return;
            }
        }
        if self.has_singleton {
            self.super_statement(statement, location);
        }
        match &statement.kind {
            StatementKind::Intrinsic(NonDivergingIntrinsic::Assume(operand))
                if let Some(place) = operand.place()
                    && self.can_reuse(place) =>
            {
                let successor = location.successor_within_block();
                let range = WrappingRange { start: 1, end: 1 };
                self.insert_range(place, successor, range);
            }
            _ => {}
        }
    }

    fn visit_terminator(&mut self, terminator: &mut Terminator<'tcx>, location: Location) {
        if self.has_singleton {
            self.super_terminator(terminator, location);
        }
        match &terminator.kind {
            TerminatorKind::Assert { cond, expected, target, msg, .. }
                if let Some(place) = cond.place()
                    && self.can_reuse(place) =>
            {
                let successor = target.start_location();
                if location.strictly_dominates(successor, &self.dominators)
                    // Don't propagate range information from built-in overflow checks,
                    // this MIR might be lowered without them!
                    && !msg.is_optional_overflow_check()
                {
                    let val = *expected as u128;
                    let range = WrappingRange { start: val, end: val };
                    self.insert_range(place, successor, range);
                }
            }
            TerminatorKind::SwitchInt { discr, targets }
                if let Some(place) = discr.place()
                    && self.can_reuse(place)
                    // Reduce the potential compile-time overhead.
                    && targets.all_targets().len() < 16 =>
            {
                let ty = place.ty(self.local_decls, self.tcx).ty;
                let is_bool = ty.is_bool();
                if is_bool && targets.all_values().iter().any(|val| val.get() > 1) {
                    return;
                }
                let mut cases = targets.iter().peekable();
                while let Some((val, target)) = cases.next() {
                    let mut range = WrappingRange { start: val, end: val };
                    if !self.has_unique_predecessor(target) {
                        if target == START_BLOCK
                            || target == location.block
                            || !matches!(ty.kind(), ty::Uint(_))
                            || !matches!(discr, Operand::Copy(_))
                            || place.as_local().is_none()
                        {
                            continue;
                        }
                        // A shared arm such as `1 | 4 | 7` gives an inclusive bound.
                        let mut count = 1;
                        while let Some((value, _)) = cases.next_if(|&(_, bb)| bb == target) {
                            range.start = range.start.min(value);
                            range.end = range.end.max(value);
                            count += 1;
                        }
                        // CfgCache counts edges, including the fallback. Reject
                        // any other entry, even a non-adjacent case of this switch.
                        if count != self.predecessors[target].len() {
                            continue;
                        }
                        let Some(narrowed) = narrow_range(self.get_range(&place, location), range)
                        else {
                            continue;
                        };
                        range = narrowed;
                    }
                    assert_ne!(location.block, target);
                    self.insert_range(place, target.start_location(), range);
                }

                let otherwise = targets.otherwise().start_location();
                if is_bool
                    && let [val] = targets.all_values()
                    && self.has_unique_predecessor(otherwise.block)
                {
                    assert_ne!(location.block, otherwise.block);
                    let range = if val.get() == 0 {
                        WrappingRange { start: 1, end: 1 }
                    } else {
                        WrappingRange { start: 0, end: 0 }
                    };
                    self.insert_range(place, otherwise, range);
                } else if let ty::Uint(uint) = ty.kind()
                    && matches!(discr, Operand::Copy(_))
                    && place.as_local().is_some()
                    && otherwise.block != START_BLOCK
                    && otherwise.block != location.block
                    && self.has_unique_predecessor(otherwise.block)
                {
                    let prior = self.get_range(&place, location).unwrap_or_else(|| {
                        let width = uint
                            .bit_width()
                            .unwrap_or_else(|| self.tcx.data_layout.pointer_size().bits());
                        WrappingRange::full(rustc_abi::Size::from_bits(width))
                    });
                    let values = targets.all_values().iter().map(|val| val.get());
                    if let Some(range) = otherwise_range(prior, values) {
                        self.insert_range(place, otherwise, range);
                    }
                }
            }
            _ => {}
        }
    }
}
