use rustc_attr_ir::lang_items::LangItem;
use rustc_attr_ir::{InlineAttr, find_attr};
use rustc_hir as hir;
use rustc_hir::def::DefKind;
use rustc_hir::def_id::LocalDefId;
use rustc_middle::mir::*;
use rustc_middle::query::Providers;
use rustc_middle::ty::{self, Ty, TyCtxt};
use rustc_session::config::{InliningThreshold, OptLevel};
use rustc_span::{bug, sym};

use crate::{inline, pass_manager as pm};

pub(super) fn provide(providers: &mut Providers) {
    providers.cross_crate_inlinable = cross_crate_inlinable;
}

fn cross_crate_inlinable(tcx: TyCtxt<'_>, def_id: LocalDefId) -> bool {
    let codegen_fn_attrs = tcx.codegen_fn_attrs(def_id);
    // If this has an extern indicator, then this function is globally shared and thus will not
    // generate cgu-internal copies which would make it cross-crate inlinable.
    if codegen_fn_attrs.contains_extern_indicator() {
        return false;
    }

    // Classify closures here so the signature and budget checks can reuse
    // the same def_kind query. Coroutines also have DefKind::Closure.
    let is_closure = match tcx.def_kind(def_id) {
        DefKind::Ctor(..) | DefKind::SyntheticCoroutineBody => return true,
        DefKind::Fn | DefKind::AssocFn => false,
        DefKind::Closure => true,
        _ => return false,
    };

    // From this point on, it is valid to return true or false.
    if tcx.sess.opts.unstable_opts.cross_crate_inline_threshold == InliningThreshold::Always {
        return true;
    }

    if find_attr!(tcx, def_id, RustcIntrinsic { .. }) {
        // Intrinsic fallback bodies are always cross-crate inlineable.
        // To ensure that the MIR inliner doesn't cluelessly try to inline fallback
        // bodies even when the backend would implement something better, we stop
        // the MIR inliner from ever inlining an intrinsic.
        return true;
    }

    if let hir::Constness::Const { always: true } = tcx.constness(def_id) {
        // Comptime functions only exist during const eval and can never be passed
        // to codegen. The const eval MIR pipeline also doesn't inline anything at all.
        return false;
    }

    // Obey source annotations first; this is important because it means we can use
    // #[inline(never)] to force code generation.
    match codegen_fn_attrs.inline {
        InlineAttr::Never => return false,
        InlineAttr::Hint | InlineAttr::Always | InlineAttr::Force { .. } => return true,
        _ => {}
    }

    // If the crate is likely to be mostly unused, use cross-crate inlining to defer codegen until
    // the function is referenced, in order to skip codegen for unused functions. This is
    // intentionally after the check for `inline(never)`, so that `inline(never)` wins.
    if tcx.sess.opts.unstable_opts.hint_mostly_unused {
        return true;
    }

    let reliable_f16 = tcx.sess.config.contains(&(sym::target_has_reliable_f16, None));
    let reliable_f128 = tcx.sess.config.contains(&(sym::target_has_reliable_f128, None));
    if !reliable_f16 || !reliable_f128 {
        // FIXME(f16,f128): inline on affected targets to avoid codegen for
        // unused functions when building `core`. Inspect the existing type
        // lists directly, including signatures longer than eight types.
        let unreliable =
            |ty| (!reliable_f16 && ty == tcx.types.f16) || (!reliable_f128 && ty == tcx.types.f128);
        let needs_inline = if is_closure {
            let closure_ty = tcx.type_of(def_id).instantiate_identity().skip_norm_wip();
            match closure_ty.kind() {
                ty::Closure(_, args) => {
                    let sig = args.as_closure().sig().skip_binder();
                    sig.inputs()[0].tuple_fields().iter().any(unreliable)
                        || unreliable(sig.output())
                }
                ty::Coroutine(_, args) => {
                    let sig = args.as_coroutine().sig();
                    [sig.resume_ty, sig.yield_ty, sig.return_ty].into_iter().any(unreliable)
                }
                ty::CoroutineClosure(_, args) => {
                    let sig = args.as_coroutine_closure().coroutine_closure_sig().skip_binder();
                    [sig.resume_ty, sig.yield_ty, sig.return_ty].into_iter().any(unreliable)
                        || sig.tupled_inputs_ty.tuple_fields().iter().any(unreliable)
                }
                _ => bug!("expected closure type, got {closure_ty:?}"),
            }
        } else {
            let sig = tcx.fn_sig(def_id).instantiate_identity().skip_norm_wip();
            sig.inputs_and_output().skip_binder().iter().any(unreliable)
        };
        if needs_inline {
            return true;
        }
    }

    // Don't do any inference when incremental compilation is enabled; the additional inlining that
    // inference permits also creates more work for small edits.
    // Skipping this check for closures, since they should change less than functions:
    // - Async closures are large, so they'll likely consistently be above the threshold and benefit
    // - Other closures are likely small, so they are also unlikely to create churn coming from
    // moving across the threshold.
    if tcx.sess.opts.incremental.is_some() && !is_closure {
        return false;
    }

    // Don't do any inference if codegen optimizations are disabled and also MIR inlining is not
    // enabled. This ensures that we do inference even if someone only passes -Zinline-mir,
    // which is less confusing than having to also enable -Copt-level=1.
    if matches!(tcx.sess.opts.optimize, OptLevel::No)
        && !pm::should_run_pass(&inline::Inline, &pm::PassCtx::for_body(tcx, def_id.to_def_id()))
        && !inline::ForceInline::should_run_pass_for_callee(tcx, def_id.to_def_id())
    {
        return false;
    }

    if !tcx.is_mir_available(def_id) {
        return false;
    }

    let threshold = match tcx.sess.opts.unstable_opts.cross_crate_inline_threshold {
        InliningThreshold::Always => return true,
        InliningThreshold::Sometimes(threshold) => threshold,
        InliningThreshold::Never => return false,
    };

    let mir = tcx.optimized_mir(def_id);
    // Keep the double budget for closures. Applying the leaf check or a
    // lower threshold here previously grew some binaries by 1-4%.
    let mut limit = if is_closure { 2 * threshold } else { threshold };
    // Charge the mandatory terminator of every block up front so a long
    // straight-line prefix can exhaust the budget before its first call.
    let mut statements = mir.basic_blocks.len();
    if statements > limit {
        return false;
    }

    // Storage markers and nops are free. If even the raw lengths fit, the
    // closure cannot overflow its budget and we never need to classify them.
    if is_closure
        && mir
            .basic_blocks
            .iter()
            .try_fold(limit - statements, |left, block| left.checked_sub(block.statements.len()))
            .is_some()
    {
        return true;
    }

    if statements == 1
        && mir[START_BLOCK].statements.len() < limit
        && matches!(mir[START_BLOCK].terminator.kind, TerminatorKind::Return)
    {
        return true;
    }
    const GUARDED_CAST_COST: usize = 5;
    let mut checker = CostChecker { tcx, callee_body: mir, calls: 0, landing_pads: 0, resumes: 0 };

    for data in mir.basic_blocks.iter() {
        // Closures only use the statement budget. Do not query types or
        // intrinsic attributes to classify their drop and call terminators.
        if !is_closure {
            checker.check_terminator(&data.terminator);
            if checker.resumes != 0 || checker.landing_pads != 0 {
                return false;
            }
            // Non-leaves have separate, tighter budgets.
            if checker.calls != 0 {
                if checker.calls > 1 {
                    return false;
                }
                if !matches!(tcx.sess.opts.optimize, OptLevel::Aggressive) {
                    // At -O2 only consider guarded folds that can use masked arithmetic.
                    return matches!(tcx.sess.opts.optimize, OptLevel::More)
                        && mir.basic_blocks.len() == 6
                        && tcx.sess.rust_target_features.contains(&sym::avx512f)
                        && small_array_fold(tcx, mir, limit);
                }
                // The array test charges the whole body, including this block.
                if mir.basic_blocks.len() != 3 {
                    return small_array_fold(tcx, mir, limit);
                }
                if limit < GUARDED_CAST_COST {
                    return false;
                }
            }
        }

        for statement in &data.statements {
            match statement.kind {
                StatementKind::StorageAlloc(_)
                | StatementKind::StorageLive(_)
                | StatementKind::StorageDead(_)
                | StatementKind::Nop => continue,
                _ => statements += 1,
            }
            if statements > limit {
                return false;
            }
        }

        if checker.calls != 0 {
            if statements > GUARDED_CAST_COST {
                return small_array_fold(tcx, mir, limit);
            }
            limit = GUARDED_CAST_COST;
        }
    }

    is_closure
        || checker.calls == 0
        || (statements == GUARDED_CAST_COST && guarded_cast_limit(tcx, mir).is_some())
}

// Allowing LLVM to see a short integer reduction can make a
// downstream loop vectorizable. Without masked arithmetic, allow decimal
// divisors only when the guarded sum narrows directly to the return byte.
fn small_array_fold<'tcx>(tcx: TyCtxt<'tcx>, body: &Body<'tcx>, limit: usize) -> bool {
    if body.arg_count != 1
        || !(3..=8).contains(&body.basic_blocks.len())
        || tcx.sess.opts.cg.no_vectorize_loops
    {
        return false;
    }
    let input = body.local_decls[body.args_iter().next().unwrap()].ty;
    let straight = body.basic_blocks.len() == 3;
    let guarded_avx2 = !straight && !tcx.sess.rust_target_features.contains(&sym::avx512f);
    // Keep the more conservative -O2 budget even with AVX-512. It admits
    // five decimal digits but only built-in operations on u32 lanes.
    let masked_o2 = matches!(tcx.sess.opts.optimize, OptLevel::More);
    let narrow = straight || guarded_avx2 || masked_o2;
    if straight {
        if input != tcx.types.u32 || body.return_ty() != tcx.types.u32 || tcx.sess.overflow_checks()
        {
            return false;
        }
    } else {
        let ty::Adt(result, args) = body.return_ty().kind() else { return false };
        if !matches!(input.kind(), ty::Uint(_))
            || !tcx.is_lang_item(result.did(), LangItem::Option)
            || !matches!(args.type_at(0).kind(), ty::Uint(_))
        {
            return false;
        }
        if narrow
            && (input != tcx.types.u32
                || args.type_at(0) != tcx.types.u8
                || tcx.sess.overflow_checks()
                || body.basic_blocks.len() != 6
                || !matches!(body[START_BLOCK].terminator.kind, TerminatorKind::SwitchInt { .. }))
        {
            return false;
        }
    }

    // The narrow forms all require AVX2. Check after the signature filter
    // but before scanning any array operands or inspecting the fold adapter.
    if narrow && !tcx.sess.rust_target_features.contains(&sym::avx2) {
        return false;
    }
    // For a guarded sum, another division after the fold can make the
    // downstream loop too expensive for AVX2 vectorization.
    let direct_sum = guarded_avx2 && returns_sum_byte(body);
    let powers_only = guarded_avx2 && !direct_sum;
    let max_lanes = if masked_o2 || direct_sum { 5 } else { 4 };
    let mut budget = limit.min(24).saturating_sub(body.basic_blocks.len());
    let mut lengths = [0; 2];
    let mut first_iter = None;
    let mut divisors = [false; 2];
    let mut second = None;
    let mut arrays = 0;
    let mut zip = None;
    let mut folded = false;
    for (bb, data) in body.basic_blocks.iter_enumerated() {
        for stmt in &data.statements {
            match &stmt.kind {
                StatementKind::StorageAlloc(_)
                | StatementKind::StorageLive(_)
                | StatementKind::StorageDead(_)
                | StatementKind::Nop => continue,
                StatementKind::Assign((
                    dest,
                    Rvalue::Aggregate(AggregateKind::Array(elem), items),
                )) => {
                    if arrays == 2
                        || !matches!(elem.kind(), ty::Uint(_))
                        || !(2..=8).contains(&items.len())
                        || (narrow && (*elem != tcx.types.u32 || items.len() > max_lanes))
                        || !items.iter().all(|v| matches!(v, Operand::Constant(_)))
                    {
                        return false;
                    }
                    if narrow {
                        divisors[arrays] = items.iter().all(|op| {
                            unsigned_bits(op).is_some_and(|x| cheap_divisor(x, powers_only))
                        });
                        if arrays == 0 {
                            first_iter = Some(*dest);
                        }
                    }
                    lengths[arrays] = items.len();
                    arrays += 1;
                    if arrays == 2 {
                        second = Some(*dest);
                    }
                }
                // Follow the first array through IntoIter's transmute and wrappers.
                StatementKind::Assign((dest, rhs)) if narrow && arrays == 1 && divisors[0] => {
                    let source = match rhs {
                        Rvalue::Cast(CastKind::Transmute, op, _) => op.place(),
                        Rvalue::Aggregate(AggregateKind::Adt(..), fields) => {
                            fields.iter().next_back().and_then(|op| op.place())
                        }
                        _ => None,
                    };
                    first_iter = (source.is_some() && source == first_iter).then_some(*dest);
                }
                StatementKind::Assign(..) if narrow && arrays == 2 && zip.is_none() => {
                    divisors = [false; 2];
                }
                StatementKind::Assign(..) => {}
                _ => return false,
            }
            let Some(rest) = budget.checked_sub(1) else { return false };
            budget = rest;
        }
        match &data.terminator.kind {
            TerminatorKind::Return
            | TerminatorKind::Goto { .. }
            | TerminatorKind::SwitchInt { .. } => {}
            TerminatorKind::Call {
                func,
                args,
                destination,
                target: Some(target),
                unwind: UnwindAction::Continue | UnwindAction::Unreachable,
                ..
            } => {
                let Some((did, _)) = func.const_fn_def() else { return false };
                if let Some((producer, local, next)) = zip {
                    let [iter, _, reducer] = &args[..] else { return false };
                    if folded
                        || did.krate != producer
                        || bb != next
                        || (straight
                            && (destination.as_local() != Some(RETURN_PLACE)
                                || !matches!(
                                    body[*target].terminator.kind,
                                    TerminatorKind::Return
                                )))
                        || iter.node.place() != Some(local)
                        || tcx.opt_item_name(did).is_none_or(|name| name.as_str() != "fold")
                    {
                        return false;
                    }
                    // A user fold can hide expensive loop-carried work behind a small MIR
                    // body. For map(...).sum() and map(...).product(), core's adapter
                    // captures the mapper and a reduction closure from core itself.
                    let ty::Closure(adapter, env) = reducer.node.ty(body, tcx).kind() else {
                        return false;
                    };
                    if adapter.krate != producer {
                        return false;
                    }
                    let captures = env.as_closure().upvar_tys();
                    if captures.len() != 2
                        || !captures.iter().any(
                            |ty| matches!(ty.kind(), ty::Closure(op, _) if op.krate == producer),
                        )
                    {
                        return false;
                    }
                    if narrow {
                        if !captures
                            .iter()
                            .any(|ty| simple_lane_mapper(tcx, ty, divisors, powers_only, !straight))
                        {
                            return false;
                        }
                    } else if captures.iter().any(|ty| forwards_to_noinline(tcx, ty)) {
                        return false;
                    }
                    folded = true;
                } else {
                    let [left, right] = &args[..] else { return false };
                    if arrays != 2
                        || lengths[0] != lengths[1]
                        || right.node.place() != second
                        || !tcx.is_diagnostic_item(sym::iter_zip, did)
                    {
                        return false;
                    }
                    if narrow {
                        divisors[0] &= first_iter.is_some() && left.node.place() == first_iter;
                    }
                    zip = Some((did.krate, *destination, *target));
                }
            }
            _ => return false,
        }
    }
    folded
}

// The zip/fold check below the signature filter admits exactly one
// three-argument call. Only a zero seed and a direct Some(sum as u8)
// on its return edge qualify for the larger budget.
fn returns_sum_byte(body: &Body<'_>) -> bool {
    body.basic_blocks.iter().any(|block| {
        let TerminatorKind::Call { args, destination, target: Some(next), .. } =
            &block.terminator.kind
        else {
            return false;
        };
        let [_, seed, _] = &args[..] else { return false };
        if unsigned_bits(&seed.node) != Some(0) {
            return false;
        }
        let mut assignments = body[*next].statements.iter().filter_map(|s| s.kind.as_assign());
        let Some((byte, Rvalue::Cast(CastKind::IntToInt, source, _))) = assignments.next() else {
            return false;
        };
        let Some((out, Rvalue::Aggregate(AggregateKind::Adt(..), fields))) = assignments.next()
        else {
            return false;
        };
        source.place() == Some(*destination)
            && out.as_local() == Some(RETURN_PLACE)
            && fields.len() == 1
            && fields.iter().next().and_then(|op| op.place()) == Some(*byte)
            && assignments.next().is_none()
    })
}

fn cheap_divisor(n: u128, powers_only: bool) -> bool {
    (1..=u128::from(u32::MAX)).contains(&n) && (!powers_only || n.is_power_of_two())
}

// Treat expression and explicitly typed closure bodies alike. Leave blocks
// with other statements intact, as the tail can hide calls in the prefix.
fn mapper_result<'hir>(mut expr: &'hir hir::Expr<'hir>) -> &'hir hir::Expr<'hir> {
    loop {
        expr = match expr.kind {
            hir::ExprKind::Ret(Some(value)) => value,
            hir::ExprKind::Block(block, _) if !block.targeted_by_break => {
                match (block.stmts, block.expr) {
                    ([], Some(tail)) => tail,
                    ([hir::Stmt { kind: hir::StmtKind::Semi(ret), .. }], None)
                        if matches!(ret.kind, hir::ExprKind::Ret(_)) =>
                    {
                        ret
                    }
                    _ => return expr,
                }
            }
            _ => return expr,
        };
    }
}

// Avoid duplicating calls or expensive loop bodies hidden inside the mapper.
fn simple_lane_mapper(
    tcx: TyCtxt<'_>,
    capture: Ty<'_>,
    divisors: [bool; 2],
    powers_only: bool,
    guarded: bool,
) -> bool {
    fn simple(
        expr: &hir::Expr<'_>,
        depth: u8,
        lanes: &[Option<hir::HirId>; 2],
        types: Option<&ty::TypeckResults<'_>>,
        powers_only: bool,
    ) -> bool {
        use hir::BinOpKind::*;
        match expr.kind {
            hir::ExprKind::Path(_) | hir::ExprKind::Lit(_) => true,
            hir::ExprKind::Binary(op, lhs, rhs) if depth > 0 => {
                if types.is_some_and(|types| types.is_method_call(expr)) {
                    return false;
                }
                let cheap = match op.node {
                    Add | Sub | Mul | BitXor | BitAnd | BitOr | Shl | Shr => true,
                    Div | Rem => match rhs.kind {
                        hir::ExprKind::Lit(lit) => {
                            matches!(
                                lit.node,
                                rustc_ast::LitKind::Int(n, _)
                                    if cheap_divisor(n.get(), powers_only)
                            )
                        }
                        hir::ExprKind::Path(hir::QPath::Resolved(_, path)) => {
                            matches!(
                                path.res,
                                hir::def::Res::Local(id) if lanes.contains(&Some(id))
                            )
                        }
                        _ => false,
                    },
                    _ => false,
                };
                cheap
                    && simple(lhs, depth - 1, lanes, types, powers_only)
                    && simple(rhs, depth - 1, lanes, types, powers_only)
            }
            _ => false,
        }
    }

    let ty::Closure(mapper, _) = capture.kind() else { return false };
    let Some(mapper) = mapper.as_local() else { return false };
    let Some(body) = tcx.hir_maybe_body_owned_by(mapper) else { return false };
    let mut lanes = [None; 2];
    if let [param] = body.params
        && let hir::PatKind::Tuple(fields, _) = param.pat.kind
        && fields.len() == 2
    {
        for (i, field) in fields.iter().enumerate() {
            if divisors[i]
                && let hir::PatKind::Binding(_, id, _, None) = field.kind
            {
                lanes[i] = Some(id);
            }
        }
    }
    // Guarded candidates need built-in arithmetic throughout the mapper.
    simple(mapper_result(body.value), 3, &lanes, guarded.then(|| tcx.typeck(mapper)), powers_only)
}

// Unrolling a mapper that only forwards its inputs to a noinline function
// duplicates calls at each use site. Check the local closure's source without
// recursively requesting optimized MIR. Keep arithmetic in arguments eligible.
fn forwards_to_noinline(tcx: TyCtxt<'_>, capture: Ty<'_>) -> bool {
    let ty::Closure(mapper, _) = capture.kind() else { return false };
    let Some(mapper) = mapper.as_local() else { return false };
    let Some(body) = tcx.hir_maybe_body_owned_by(mapper) else { return false };
    let expr = mapper_result(body.value);
    let paths =
        |args: &[hir::Expr<'_>]| args.iter().all(|arg| matches!(arg.kind, hir::ExprKind::Path(_)));
    let (types, did, args) = match expr.kind {
        hir::ExprKind::Call(callee, args) if paths(args) => {
            let hir::ExprKind::Path(path) = callee.kind else { return false };
            if let hir::QPath::Resolved(_, path) = path
                && let hir::def::Res::Def(DefKind::Fn, did) = path.res
            {
                return matches!(tcx.codegen_fn_attrs(did).inline, InlineAttr::Never);
            }
            let types = tcx.typeck(mapper);
            let hir::def::Res::Def(DefKind::AssocFn, did) = types.qpath_res(&path, callee.hir_id)
            else {
                return false;
            };
            (types, did, args)
        }
        hir::ExprKind::MethodCall(_, receiver, args, _)
            if matches!(receiver.kind, hir::ExprKind::Path(_)) && paths(args) =>
        {
            // Keeping the body visible can remove repeated borrows at the call site.
            let types = tcx.typeck(mapper);
            if !types.expr_adjustments(receiver).is_empty()
                || types.expr_ty_opt(receiver).is_none_or(|ty| ty.is_ref())
            {
                return false;
            }
            let Some(did) = types.type_dependent_def_id(expr.hir_id) else { return false };
            (types, did, args)
        }
        _ => return false,
    };
    matches!(tcx.codegen_fn_attrs(did).inline, InlineAttr::Never)
        && args.iter().all(|arg| types.expr_ty_adjusted_opt(arg).is_some_and(|ty| !ty.is_ref()))
}

// Only expose a three-block checked unsigned conversion. The sole call must be
// the diverging panic on the failing edge. This does not elide the assertion.
pub(super) fn guarded_cast_limit<'tcx>(tcx: TyCtxt<'tcx>, body: &Body<'tcx>) -> Option<u128> {
    if body.arg_count != 1 || body.basic_blocks.len() != 3 {
        return None;
    }
    let arg = body.args_iter().next()?;
    let ty::Uint(src) = body.local_decls[arg].ty.kind() else { return None };
    let ty::Uint(dst) = body.return_ty().kind() else { return None };
    let pointer_bits = tcx.data_layout.pointer_size().bits();
    let dst_bits = dst.bit_width().unwrap_or(pointer_bits);
    if src.bit_width().unwrap_or(pointer_bits) <= dst_bits {
        return None;
    }
    let entry = &body[START_BLOCK];
    let (discr, targets) = entry.terminator.kind.as_switch()?;
    let (0, failure, success) = targets.as_static_if()? else { return None };
    let (test, Rvalue::BinaryOp(op, operands)) = last_assignment(entry)? else {
        return None;
    };
    let (input, bound) = match op {
        BinOp::Le | BinOp::Lt => (&operands.0, &operands.1),
        BinOp::Ge | BinOp::Gt => (&operands.1, &operands.0),
        _ => return None,
    };
    if discr.place()? != *test || input.place()?.as_local()? != arg {
        return None;
    }
    let mut limit = unsigned_bits(bound)?;
    if matches!(op, BinOp::Lt | BinOp::Gt) {
        limit = limit.checked_sub(1)?;
    }
    if limit != u128::MAX >> (128 - dst_bits) {
        return None;
    }
    let ok = &body[success];
    let (dest, Rvalue::Cast(CastKind::IntToInt, value, _)) = last_assignment(ok)? else {
        return None;
    };
    if dest.as_local()? != RETURN_PLACE
        || value.place()?.as_local()? != arg
        || !matches!(ok.terminator.kind, TerminatorKind::Return)
    {
        return None;
    }
    let TerminatorKind::Call { func, target: None, .. } = &body[failure].terminator.kind else {
        return None;
    };
    if !tcx.is_lang_item(func.const_fn_def()?.0, LangItem::Panic) {
        return None;
    }
    Some(limit)
}

fn unsigned_bits(operand: &Operand<'_>) -> Option<u128> {
    let c = operand.constant()?.const_;
    if !matches!(c.ty().kind(), ty::Uint(_)) {
        return None;
    }
    let n = c.try_to_scalar_int()?;
    Some(n.to_bits(n.size()))
}

fn last_assignment<'a, 'tcx>(
    block: &'a BasicBlockData<'tcx>,
) -> Option<&'a (Place<'tcx>, Rvalue<'tcx>)> {
    for stmt in block.statements.iter().rev() {
        match stmt.kind {
            StatementKind::StorageDead(_) | StatementKind::Nop => continue,
            _ => return stmt.kind.as_assign(),
        }
    }
    None
}

// A cheap profitability test only. Keep the original MIR, including the
// panic path, for subsequent optimizations to prove or disprove independently.
pub(super) fn bounded_argument<'tcx>(
    tcx: TyCtxt<'tcx>,
    body: &Body<'tcx>,
    block: BasicBlock,
    arg: &Operand<'tcx>,
    limit: u128,
) -> bool {
    if let Some(value) = unsigned_bits(arg) {
        return value <= limit;
    }
    let Some((place, rhs)) = last_assignment(&body[block]) else {
        return false;
    };
    let Some(dest) = place.as_local() else { return false };
    if arg.place() != Some(*place) {
        return false;
    }
    let upper = match rhs {
        Rvalue::BinaryOp(BinOp::BitAnd, operands) => {
            unsigned_bits(&operands.1).or_else(|| unsigned_bits(&operands.0))
        }
        Rvalue::BinaryOp(BinOp::Rem, operands) => {
            unsigned_bits(&operands.1).and_then(|n| n.checked_sub(1))
        }
        Rvalue::BinaryOp(op @ (BinOp::Div | BinOp::Shr), operands) => {
            let ty::Uint(src) = body.local_decls[dest].ty.kind() else { return false };
            let width = src.bit_width().unwrap_or_else(|| tcx.data_layout.pointer_size().bits());
            let max = u128::MAX >> (128 - width);
            if matches!(op, BinOp::Div) {
                unsigned_bits(&operands.1).and_then(|d| max.checked_div(d))
            } else {
                // The shift count can have a different type. Negative counts
                // read as raw bits are at least 128 and fail the width check.
                operands.1.constant().and_then(|c| {
                    let n = c.const_.try_to_scalar_int()?;
                    let shift = n.to_bits(n.size());
                    (shift < u128::from(width)).then(|| max >> shift)
                })
            }
        }
        Rvalue::Cast(CastKind::IntToInt, value, _) => {
            let Some(local) = value.place().and_then(|p| p.as_local()) else { return false };
            let ty::Uint(src) = body.local_decls[local].ty.kind() else { return false };
            let width = src.bit_width().unwrap_or_else(|| tcx.data_layout.pointer_size().bits());
            Some(u128::MAX >> (128 - width))
        }
        _ => None,
    };
    upper.is_some_and(|n| n <= limit)
}

// The threshold that CostChecker computes is balancing the desire to make more things
// inlinable cross crates against the growth in incremental CGU size that happens when too many
// things in the sysroot are made inlinable.
// Permitting calls causes the size of some incremental CGUs to grow, because more functions are
// made inlinable out of the sysroot or dependencies.
// Assert terminators are similar to calls, but do not have the same impact on compile time, so
// those are just treated as statements.
// A threshold exists at all because we don't want to blindly mark a huge function as inlinable.

struct CostChecker<'b, 'tcx> {
    tcx: TyCtxt<'tcx>,
    callee_body: &'b Body<'tcx>,
    calls: usize,
    landing_pads: usize,
    resumes: usize,
}

impl<'tcx> CostChecker<'_, 'tcx> {
    fn check_terminator(&mut self, terminator: &Terminator<'tcx>) {
        let tcx = self.tcx;
        match &terminator.kind {
            TerminatorKind::Drop { place, unwind, .. } => {
                let ty = place.ty(self.callee_body, tcx).ty;
                if !ty.is_trivially_pure_clone_copy() {
                    self.calls += 1;
                    if let UnwindAction::Cleanup(_) = unwind {
                        self.landing_pads += 1;
                    }
                }
            }
            TerminatorKind::Call { func, unwind, .. } => {
                // We track calls because they make our function not a leaf (and in theory, the
                // number of calls indicates how likely this function is to perturb other CGUs).
                // But there are a handful of intrinsics such as raw_eq that should not block
                // cross-crate-inlining. Adding a broad exception for all intrinsics benchmarks well
                // and seems more sustainable than an ever-growing list of intrinsics to ignore.
                if let Some((fn_def_id, _)) = func.const_fn_def()
                    && find_attr!(tcx, fn_def_id, RustcIntrinsic { .. })
                {
                    return;
                }
                self.calls += 1;
                if let UnwindAction::Cleanup(_) = unwind {
                    self.landing_pads += 1;
                }
            }
            TerminatorKind::TailCall { .. } => {
                self.calls += 1;
            }
            TerminatorKind::Assert { unwind, .. } => {
                if let UnwindAction::Cleanup(_) = unwind {
                    self.landing_pads += 1;
                }
            }
            TerminatorKind::UnwindResume => self.resumes += 1,
            TerminatorKind::InlineAsm { unwind, .. } => {
                if let UnwindAction::Cleanup(_) = unwind {
                    self.landing_pads += 1;
                }
            }
            TerminatorKind::Return
            | TerminatorKind::Goto { .. }
            | TerminatorKind::SwitchInt { .. }
            | TerminatorKind::Unreachable
            | TerminatorKind::UnwindTerminate(_) => {}
            kind @ (TerminatorKind::FalseUnwind { .. }
            | TerminatorKind::FalseEdge { .. }
            | TerminatorKind::Yield { .. }
            | TerminatorKind::CoroutineDrop) => {
                bug!("{kind:?} should not be in runtime MIR");
            }
        }
    }
}
