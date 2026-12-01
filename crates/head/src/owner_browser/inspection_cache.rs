// SPDX-License-Identifier: GPL-2.0-only
//! Retain canonical planar-row inspection during a committed spatial edit.
use super::*;
use oblikovati_api::wire::SketchInfo;
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    history::{DocumentEditHistory, EvaluationScope},
};
use oblikovati_session::{DocumentSession, workspace::WorkspaceFocusIdentity};
use std::collections::BTreeMap;

pub(in crate::owner) type PlanarInspectionSlot = std::cell::RefCell<Option<PlanarInspectionCache>>;

pub(in crate::owner) struct PlanarInspectionCache {
    document: u64,
    owner: EvaluationScope,
    focus: WorkspaceFocusIdentity,
    rank_tolerance: u64,
    has_part_replay: bool,
    by_sketch: BTreeMap<u64, SketchInfo>,
    sketch_cut_positive: Vec<DocumentSketchId>,
}

impl PlanarInspectionCache {
    fn scoped<O: TransactionObserver>(
        document: u64,
        focus: WorkspaceFocusIdentity,
        session: &DocumentSession<O>,
        has_part_replay: bool,
    ) -> Self {
        Self {
            document,
            owner: session.history().evaluation_scope(),
            focus,
            rank_tolerance: session.sketch_solve_options().rank_tolerance.to_bits(),
            has_part_replay,
            by_sketch: BTreeMap::new(),
            sketch_cut_positive: Vec::new(),
        }
    }

    fn matches(
        &self,
        document: u64,
        history: &DocumentEditHistory,
        rank_tolerance: u64,
        has_part_replay: bool,
    ) -> bool {
        self.document == document
            && self.owner.is_current(history)
            && self.rank_tolerance == rank_tolerance
            && self.has_part_replay == has_part_replay
    }

    fn retain_rows(mut self, browser: &GuiModelBrowser) -> Self {
        self.by_sketch = browser
            .sketches
            .iter()
            .filter_map(|row| {
                let info = row.inspection.as_ref().ok()?;
                (info.plane != "3D").then(|| (row.id.0, info.clone()))
            })
            .collect();
        self.sketch_cut_positive = browser.sketch_cut_positive.clone();
        self
    }

    pub(super) fn inspection(&self, sketch: DocumentSketchId) -> Option<SketchInfo> {
        self.by_sketch.get(&sketch.0).cloned()
    }

    pub(super) fn sketch_cut_positive(&self) -> Vec<DocumentSketchId> {
        self.sketch_cut_positive.clone()
    }

    #[cfg(test)]
    pub(in crate::owner) fn focus(&self) -> &WorkspaceFocusIdentity {
        &self.focus
    }
}

pub(super) fn sketch_inspection<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    client: &Client<oblikovati_automation::FileQueryHost<'_, O, W, F>>,
    index: usize,
) -> Result<SketchInfo, String> {
    let sketch_index = i64::try_from(index)
        .map_err(|_| format!("browser sketch index {index}: expected an i64 index"))?;
    client
        .sketch()
        .get(&SketchArgs { sketch_index })
        .map_err(|cause| cause.to_string())
}

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(in crate::owner) fn gui_frame_browser(
        &self,
        document: u64,
    ) -> Result<GuiModelBrowser, String> {
        let committed = self.planar_inspection_session(document);
        let has_part_replay =
            committed.is_some_and(|session| self.part_scenes.current(session).is_ok());
        let retained = self
            .create_features
            .spatial_sketch
            .planar_inspection_cache
            .borrow();
        if let Some((session, cached)) = committed.zip(retained.as_ref())
            && self.files.workspace().retains_focus(&cached.focus)
            && cached.matches(
                document,
                session.history(),
                session.sketch_solve_options().rank_tolerance.to_bits(),
                has_part_replay,
            )
        {
            return self.browser_snapshot(document, Some(cached));
        }
        let pending = committed.map(|session| {
            PlanarInspectionCache::scoped(
                document,
                self.files.workspace().focus_identity(),
                session,
                has_part_replay,
            )
        });
        drop(retained);
        *self
            .create_features
            .spatial_sketch
            .planar_inspection_cache
            .borrow_mut() = None;
        let browser = self.gui_browser_snapshot(document)?;
        *self
            .create_features
            .spatial_sketch
            .planar_inspection_cache
            .borrow_mut() = pending.map(|pending| pending.retain_rows(&browser));
        Ok(browser)
    }

    fn planar_inspection_session(&self, document: u64) -> Option<&DocumentSession<O>> {
        let workspace = self.files.workspace();
        if workspace.active_document() != Some(document) || self.sketch_edit.is_some() {
            return None;
        }
        let session = workspace.session(document).ok()?;
        if session.in_transaction() || session.pending_sketch_navigation().is_some() {
            return None;
        }
        Some(session)
    }
}

pub(super) fn exclusive_sketch_consumer(
    snapshot: &oblikovati_model::history::DocumentSnapshot,
    sketch: oblikovati_model::document_sketch::DocumentSketchId,
) -> Option<oblikovati_model::feature::FeatureId> {
    let mut consumers = snapshot.work_geometry.sketch_consumers(sketch);
    let first = consumers.next()?;
    // Go app/browser.go keeps a sketch at top level when several features share it.
    consumers.next().is_none().then(|| first.id())
}
