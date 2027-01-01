//! We denote as "SSA" the set of locals that verify the following properties:
//! 1/ They are only assigned-to once, either as a function parameter, or in an assign statement;
//! 2/ This single assignment dominates all uses;
//!
//! As we do not track indirect assignments, a local that has its address taken (via a borrow or raw
//! borrow operator) is considered non-SSA. However, it is UB to modify through an immutable borrow
//! of a `Freeze` local. Those can still be considered to be SSA.

use rustc_data_structures::graph::dominators::Dominators;
use rustc_index::bit_set::DenseBitSet;
use rustc_index::{IndexSlice, IndexVec};
use rustc_middle::middle::resolve_bound_vars::Set1;
use rustc_middle::mir::visit::*;
use rustc_middle::mir::*;
use rustc_middle::ty::{self, TyCtxt};
use rustc_mir_dataflow::Analysis;
use rustc_span::bug;
use tracing::{debug, instrument, trace};

/// Materialize the set only when a local's address is observed. The three
/// SSA collectors use the same visitor, including when no borrow is found.
#[derive(Debug, Default)]
pub(super) struct BorrowedLocals(Option<DenseBitSet<Local>>);

impl BorrowedLocals {
    #[inline]
    fn insert(&mut self, local: Local, num_locals: usize) {
        self.0.get_or_insert_with(|| DenseBitSet::new_empty(num_locals)).insert(local);
    }

    fn iter(&self) -> impl Iterator<Item = Local> {
        self.0.iter().flat_map(|set| set.iter())
    }

    #[inline]
    pub(super) fn contains(&self, local: Local) -> bool {
        self.0.as_ref().is_some_and(|set| set.contains(local))
    }
}

pub(super) struct SsaLocals {
    /// Assignments to each local. This defines whether the local is SSA.
    assignments: IndexVec<Local, Set1<DefLocation>>,
    /// SSA assignment statements in reverse postorder. Arguments and call
    /// returns can be copy sources but have no rvalue to process.
    assignment_order: Vec<Local>,
    /// Copy equivalence classes between locals. See `copy_classes` for documentation.
    copy_classes: IndexVec<Local, Local>,
    /// Set of SSA locals that are immutably borrowed.
    borrowed_locals: BorrowedLocals,
}

/// SSA status and direct use counts before copy-class elision. Range
/// propagation rewrites operands in copy assignments too, so they count.
pub(super) struct SsaUses {
    assignments: IndexVec<Local, Set1<DefLocation>>,
    direct_uses: IndexVec<Local, u8>,
}

impl SsaUses {
    pub(super) fn new<'tcx>(
        tcx: TyCtxt<'tcx>,
        body: &Body<'tcx>,
        typing_env: ty::TypingEnv<'tcx>,
    ) -> Self {
        let mut direct_uses = IndexVec::from_elem(0, &body.local_decls);
        let assignments =
            SsaVisitor::collect(tcx, body, typing_env, None, &mut direct_uses).assignments;
        Self { assignments, direct_uses }
    }

    pub(super) fn is_ssa(&self, local: Local) -> bool {
        matches!(self.assignments[local], Set1::One(_))
    }

    pub(super) fn num_direct_uses(&self, local: Local) -> u8 {
        self.direct_uses[local]
    }
}

/// SSA definitions without direct use counts or copy classes.
pub(super) struct SsaDefinitions {
    assignments: IndexVec<Local, Set1<DefLocation>>,
}

impl SsaDefinitions {
    pub(super) fn new<'tcx>(
        tcx: TyCtxt<'tcx>,
        body: &Body<'tcx>,
        typing_env: ty::TypingEnv<'tcx>,
    ) -> Self {
        let assignments = SsaVisitor::collect(tcx, body, typing_env, None, None).assignments;
        Self { assignments }
    }

    pub(super) fn is_ssa(&self, local: Local) -> bool {
        matches!(self.assignments[local], Set1::One(_))
    }

    #[inline]
    pub(super) fn assignment_dominates(
        &self,
        dominators: &Dominators<BasicBlock>,
        local: Local,
        location: Location,
    ) -> bool {
        matches!(self.assignments[local], Set1::One(def) if def.dominates(location, dominators))
    }
}

trait CountUses: std::fmt::Debug {
    fn record(&mut self, local: Local);
}

// Range propagation only distinguishes no uses, one use and repeated uses.
impl CountUses for &mut IndexVec<Local, u8> {
    fn record(&mut self, local: Local) {
        self[local] = self[local].saturating_add(1);
    }
}

// Reference propagation subtracts copies later and needs the exact count.
impl CountUses for Option<&mut IndexSlice<Local, u32>> {
    fn record(&mut self, local: Local) {
        if let Some(uses) = self {
            uses[local] += 1;
        }
    }
}

impl<'a, 'tcx, C: CountUses> SsaVisitor<'a, 'tcx, C> {
    fn collect(
        tcx: TyCtxt<'tcx>,
        body: &'a Body<'tcx>,
        typing_env: ty::TypingEnv<'tcx>,
        assignment_order: Option<&'a mut Vec<Local>>,
        direct_uses: C,
    ) -> Self {
        let assignments = IndexVec::from_elem(Set1::Empty, &body.local_decls);
        let dominators = body.basic_blocks.dominators();

        let mut visitor = SsaVisitor {
            body,
            assignments,
            assignment_order,
            dominators,
            direct_uses,
            borrowed_locals: BorrowedLocals::default(),
        };

        for local in body.args_iter() {
            visitor.assignments[local] = Set1::One(DefLocation::Argument);
        }

        // For SSA assignments, a RPO visit will see the assignment before it sees any use.
        // We only visit reachable nodes: computing `dominates` on an unreachable node ICEs.
        for (bb, data) in traversal::reverse_postorder(body) {
            visitor.visit_basic_block_data(bb, data);
        }

        for var_debug_info in &body.var_debug_info {
            visitor.visit_var_debug_info(var_debug_info);
        }

        // The immutability of shared borrows only works on `Freeze` locals. If the visitor found
        // borrows, we need to check the types. For raw pointers and mutable borrows, the locals
        // have already been marked as non-SSA.
        debug!(?visitor.borrowed_locals);
        for local in visitor.borrowed_locals.iter() {
            // Raw and mutable borrows, for example, already rule out SSA.
            // Keep the address-observed bit for copy classes, but avoid a
            // type query that could only set the same state again.
            if !matches!(visitor.assignments[local], Set1::Many)
                && !body.local_decls[local].ty.is_freeze(tcx, typing_env)
            {
                visitor.assignments[local] = Set1::Many;
            }
        }

        debug!(?visitor.assignments);
        debug!(?visitor.direct_uses);

        visitor
    }
}

impl SsaLocals {
    /// Reference propagation also needs counts of direct uses outside
    /// copy statements. Copy propagation needs only the classes themselves.
    pub(super) fn new<'tcx>(
        tcx: TyCtxt<'tcx>,
        body: &Body<'tcx>,
        typing_env: ty::TypingEnv<'tcx>,
        mut direct_uses: Option<&mut IndexSlice<Local, u32>>,
    ) -> SsaLocals {
        let mut assignment_order = Vec::with_capacity(body.local_decls.len() - body.arg_count);
        let SsaVisitor { assignments, borrowed_locals, .. } = SsaVisitor::collect(
            tcx,
            body,
            typing_env,
            Some(&mut assignment_order),
            direct_uses.as_deref_mut(),
        );
        assignment_order.retain(|&local| matches!(assignments[local], Set1::One(_)));
        debug!(?assignment_order);

        let mut ssa = SsaLocals {
            assignments,
            assignment_order,
            borrowed_locals,
            // This is filled by `compute_copy_classes`.
            copy_classes: IndexVec::default(),
        };
        compute_copy_classes(&mut ssa, body, direct_uses);
        ssa
    }

    pub(super) fn is_ssa(&self, local: Local) -> bool {
        matches!(self.assignments[local], Set1::One(_))
    }

    pub(super) fn assignments<'a, 'tcx>(
        &'a self,
        body: &'a Body<'tcx>,
    ) -> impl Iterator<Item = (Local, &'a Rvalue<'tcx>, Location)> {
        self.assignment_order.iter().filter_map(|&local| {
            if let Set1::One(DefLocation::Assignment(loc)) = self.assignments[local] {
                let stmt = body.stmt_at(loc).left()?;
                // `loc` must point to a direct assignment to `local`.
                let Some((target, rvalue)) = stmt.kind.as_assign() else { bug!() };
                assert_eq!(target.as_local(), Some(local));
                Some((local, rvalue, loc))
            } else {
                None
            }
        })
    }

    /// Compute the equivalence classes for locals, based on copy statements.
    ///
    /// An empty slice represents the identity mapping. Only index the slice
    /// after finding a nontrivial class. Otherwise it maps each local to its
    /// representative. In the following case:
    ///   _a = &mut _0
    ///   _b = move? _a
    ///   _c = move? _a
    ///   _d = move? _c
    /// We return the mapping
    ///   _a => _a // not a copy so, represented by itself
    ///   _b => _a
    ///   _c => _a
    ///   _d => _a // transitively through _c
    ///
    /// Exception: we do not see through the return place, as it cannot be instantiated.
    #[inline]
    pub(super) fn copy_classes(&self) -> &IndexSlice<Local, Local> {
        &self.copy_classes
    }

    /// Set of SSA locals that are immutably borrowed.
    #[inline]
    pub(super) fn borrowed_locals(&self) -> &BorrowedLocals {
        &self.borrowed_locals
    }

    /// Make a property uniform on a copy equivalence class by removing elements.
    pub(super) fn meet_copy_equivalence(&self, property: &mut DenseBitSet<Local>) {
        // Consolidate to have a local iff all its copies are.
        //
        // `copy_classes` defines equivalence classes between locals. The `local`s that recursively
        // move/copy the same local all have the same `head`.
        for (local, &head) in self.copy_classes.iter_enumerated() {
            // If any copy does not have `property`, then the head is not.
            if !property.contains(local) {
                property.remove(head);
            }
        }
        for (local, &head) in self.copy_classes.iter_enumerated() {
            // If any copy does not have `property`, then the head doesn't either,
            // then no copy has `property`.
            if !property.contains(head) {
                property.remove(local);
            }
        }

        // Verify that we correctly computed equivalence classes.
        #[cfg(debug_assertions)]
        for (local, &head) in self.copy_classes.iter_enumerated() {
            assert_eq!(property.contains(local), property.contains(head));
        }
    }
}

struct SsaVisitor<'a, 'tcx, C> {
    body: &'a Body<'tcx>,
    dominators: &'a Dominators<BasicBlock>,
    assignments: IndexVec<Local, Set1<DefLocation>>,
    // Only SsaLocals needs the order of definitions to build copy classes.
    assignment_order: Option<&'a mut Vec<Local>>,
    direct_uses: C,
    // Track locals that are immutably borrowed, so we can check their type is `Freeze` later.
    borrowed_locals: BorrowedLocals,
}

impl<C> SsaVisitor<'_, '_, C> {
    fn check_dominates(&mut self, local: Local, loc: Location) {
        let set = &mut self.assignments[local];
        let assign_dominates = match *set {
            Set1::Empty | Set1::Many => false,
            Set1::One(def) => def.dominates(loc, self.dominators),
        };
        // We are visiting a use that is not dominated by an assignment.
        // Either there is a cycle involved, or we are reading for uninitialized local.
        // Bail out.
        if !assign_dominates {
            *set = Set1::Many;
        }
    }
}

impl<'tcx, C: CountUses> Visitor<'tcx> for SsaVisitor<'_, 'tcx, C> {
    fn visit_local(&mut self, local: Local, ctxt: PlaceContext, loc: Location) {
        if ctxt.may_observe_address() {
            self.borrowed_locals.insert(local, self.body.local_decls.len());
        }
        match ctxt {
            PlaceContext::MutatingUse(MutatingUseContext::Projection)
            | PlaceContext::NonMutatingUse(NonMutatingUseContext::Projection) => bug!(),
            // Anything can happen with raw pointers, so remove them.
            PlaceContext::NonMutatingUse(NonMutatingUseContext::RawBorrow)
            | PlaceContext::MutatingUse(_) => {
                self.assignments[local] = Set1::Many;
            }
            // Shared borrows are checked for Freeze after the traversal.
            PlaceContext::NonMutatingUse(_) => {
                self.check_dominates(local, loc);
                self.direct_uses.record(local);
            }
            PlaceContext::NonUse(_) => {}
        }
    }

    fn visit_place(&mut self, place: &Place<'tcx>, ctxt: PlaceContext, loc: Location) {
        let location = match ctxt {
            PlaceContext::MutatingUse(MutatingUseContext::Store) => {
                Some(DefLocation::Assignment(loc))
            }
            PlaceContext::MutatingUse(MutatingUseContext::Call) => {
                let call = loc.block;
                let TerminatorKind::Call { target, .. } =
                    self.body.basic_blocks[call].terminator.kind
                else {
                    bug!()
                };
                Some(DefLocation::CallReturn { call, target })
            }
            _ => None,
        };
        if let Some(location) = location
            && let Some(local) = place.as_local()
        {
            self.assignments[local].insert(location);
            if let Some(order) = &mut self.assignment_order
                && let Set1::One(DefLocation::Assignment(_)) = self.assignments[local]
            {
                // Only record if SSA-like, to avoid growing the vector needlessly.
                order.push(local);
            }
        } else if place.projection.first() == Some(&PlaceElem::Deref) {
            // Do not do anything for debuginfo.
            if ctxt.is_use() {
                // Only change the context if it is a real use, not a "use" in debuginfo.
                let new_ctxt = PlaceContext::NonMutatingUse(NonMutatingUseContext::Copy);

                self.visit_projection(place.as_ref(), new_ctxt, loc);
                self.check_dominates(place.local, loc);
            }
        } else {
            self.visit_projection(place.as_ref(), ctxt, loc);
            self.visit_local(place.local, ctxt, loc);
        }
    }
}

#[instrument(level = "trace", skip(ssa, body, direct_uses))]
fn compute_copy_classes(
    ssa: &mut SsaLocals,
    body: &Body<'_>,
    mut direct_uses: Option<&mut IndexSlice<Local, u32>>,
) {
    let mut copies = IndexVec::<Local, Local>::default();

    for (local, rvalue, _) in ssa.assignments(body) {
        let Rvalue::Use(Operand::Copy(place) | Operand::Move(place), _) = rvalue else {
            continue;
        };

        let Some(rhs) = place.as_local() else { continue };
        let local_ty = body.local_decls()[local].ty;
        let rhs_ty = body.local_decls()[rhs].ty;
        if local_ty != rhs_ty {
            // FIXME(#112651): This can be removed afterwards.
            trace!("skipped `{local:?} = {rhs:?}` due to subtyping: {local_ty} != {rhs_ty}");
            continue;
        }

        if !ssa.is_ssa(rhs) {
            continue;
        }

        // We visit in `assignment_order`, i.e. reverse post-order, so `rhs` has been
        // visited before `local`, and we just have to copy the representing local.
        let head = if copies.is_empty() { rhs } else { copies[rhs] };

        // When propagating from `head` to `local` we need to ensure that changes to the address
        // are not observable, so at most one the locals involved can be borrowed. Additionally, we
        // need to ensure that the definition of `head` dominates all uses of `local`. When `local`
        // is borrowed, there might exist an indirect use of `local` that isn't dominated by the
        // definition, so we have to reject copy propagation.
        if ssa.borrowed_locals().contains(local) {
            continue;
        }

        // Returning a temporary renames its entire class. Arguments cannot
        // be renamed, so reject those before constructing the mapping.
        if local == RETURN_PLACE && body.local_kind(head) != LocalKind::Temp {
            continue;
        }
        if copies.is_empty() {
            copies = IndexVec::from_fn_n(|l| l, body.local_decls.len());
        }
        if local == RETURN_PLACE {
            for h in copies.iter_mut() {
                if *h == head {
                    *h = RETURN_PLACE;
                }
            }
        } else {
            copies[local] = head;
        }
        if let Some(uses) = &mut direct_uses {
            uses[rhs] -= 1;
        }
    }

    debug!(?copies);
    debug!(?direct_uses);

    // Invariant: `copies` must point to the head of an equivalence class.
    #[cfg(debug_assertions)]
    for &head in copies.iter() {
        assert_eq!(copies[head], head);
    }
    debug_assert!(copies.is_empty() || copies[RETURN_PLACE] == RETURN_PLACE);

    ssa.copy_classes = copies;
}

#[derive(Debug)]
pub(crate) struct StorageLiveLocals {
    storage_live: IndexVec<Local, u8>,
}

impl StorageLiveLocals {
    pub(crate) fn new(body: &Body<'_>) -> StorageLiveLocals {
        // Only marked locals reach this check. Each statement is visited
        // once, so we can count distinct markers without storing locations.
        let mut storage_live = IndexVec::from_elem(0_u8, &body.local_decls);
        for bbdata in body.basic_blocks.iter() {
            for statement in &bbdata.statements {
                if let StatementKind::StorageLive(local) = statement.kind {
                    storage_live[local] = storage_live[local].saturating_add(1);
                }
            }
        }
        debug!(?storage_live);
        StorageLiveLocals { storage_live }
    }

    #[inline]
    pub(crate) fn has_single_storage(&self, local: Local) -> bool {
        self.storage_live[local] == 1
    }
}

/// A dataflow analysis that tracks locals that are maybe uninitialized.
///
/// This is a simpler analysis than `MaybeUninitializedPlaces`, because it does not track
/// individual fields.
pub(crate) struct MaybeUninitializedLocals;

impl<'tcx> Analysis<'tcx> for MaybeUninitializedLocals {
    type Domain = DenseBitSet<Local>;

    const NAME: &'static str = "maybe_uninit_locals";

    fn bottom_value(&self, body: &Body<'tcx>) -> Self::Domain {
        // bottom = all locals are initialized.
        DenseBitSet::new_empty(body.local_decls.len())
    }

    fn initialize_start_block(&self, body: &Body<'tcx>, state: &mut Self::Domain) {
        // All locals start as uninitialized...
        state.insert_all();
        // ...except for arguments, which are definitely initialized.
        for arg in body.args_iter() {
            state.remove(arg);
        }
    }

    fn apply_primary_statement_effect(
        &self,
        state: &mut Self::Domain,
        statement: &Statement<'tcx>,
        _location: Location,
    ) {
        match statement.kind {
            // An assignment makes a local initialized.
            StatementKind::Assign((place, _)) => {
                if let Some(local) = place.as_local() {
                    state.remove(local);
                }
            }
            // Storage{Live,Dead} makes a local uninitialized.
            StatementKind::StorageLive(local) | StatementKind::StorageDead(local) => {
                state.insert(local);
            }
            _ => {}
        }
    }

    fn apply_call_return_effect(
        &self,
        state: &mut Self::Domain,
        _block: BasicBlock,
        return_places: CallReturnPlaces<'_, 'tcx>,
    ) {
        // The return place of a call is initialized.
        return_places.for_each(|place| {
            if let Some(local) = place.as_local() {
                state.remove(local);
            }
        });
    }
}

#[test]
fn borrowed_locals_across_words() {
    let mut set = BorrowedLocals::default();
    let low = Local::from_usize(0);
    let high = Local::from_usize(128);

    assert!(!set.contains(high));
    assert_eq!(set.iter().count(), 0);
    assert!(set.0.is_none());

    set.insert(high, 129);
    set.insert(low, 129);
    set.insert(high, 129);
    assert!(set.contains(high));
    assert!(!set.contains(Local::from_usize(64)));
    assert_eq!(set.iter().collect::<Vec<_>>(), [low, high]);
}
