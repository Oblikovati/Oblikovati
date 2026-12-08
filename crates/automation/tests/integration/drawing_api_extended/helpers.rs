// SPDX-License-Identifier: GPL-2.0-only
use oblikovati_api::types::{BASE_VIEW_FRONT, DOCUMENT_DRAWING, DOCUMENT_PART, MODEL_PARAM};
use oblikovati_model::{
    drawing::{DrawingBaseViewDefinition, DrawingDocument},
    history::DocumentSnapshot,
    identity::{DocumentGuid, GuidSource, IdentityRegistration, IdentityTransitionError},
    quantity::Dimension,
};
use oblikovati_persistence::{file_access::MemoryDocumentFiles, package::DocumentPackage};
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};
use std::path::Path;

#[derive(Default)]
pub(crate) struct SilentObserver;
impl TransactionObserver for SilentObserver {
    fn before(
        &mut self,
        _: &oblikovati_api::wire::TransactionEventPayload,
        _: &DocumentSnapshot,
    ) -> Result<(), String> {
        Ok(())
    }
    fn after(&mut self, _: &oblikovati_api::wire::TransactionEventPayload, _: &DocumentSnapshot) {}
    fn changed(&mut self, _: u64, _: u64) {}
}
impl WorkspaceObserver for SilentObserver {
    fn interest_client_present(&self, _: &str) -> bool {
        false
    }
    fn unavailable_interest_clients(&mut self, _: u64, _: &str, _: &[String]) {}
    fn created(&mut self, _: u64, _: IdentityRegistration) {}
    fn opened(&mut self, _: u64, _: IdentityRegistration) {}
    fn activated(&mut self, _: u64) {}
    fn closed(&mut self, _: u64, _: Option<u64>) {}
    fn saved(&mut self, _: u64) {}
    fn path_changed(&mut self, _: u64, _: &Path, _: &Path) {}
    fn before_open(&mut self, _: &Path) -> Result<(), String> {
        Ok(())
    }
    fn before_save(&mut self, _: u64, _: &DocumentSnapshot) -> Result<(), String> {
        Ok(())
    }
    fn before_close(&mut self, _: u64, _: &DocumentSnapshot) -> Result<(), String> {
        Ok(())
    }
}

pub(crate) struct SequenceGuids(u64);
impl GuidSource for SequenceGuids {
    fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
        self.0 += 1;
        Ok(format!("00000000-0000-4000-8000-{:012x}", self.0)
            .parse()
            .expect("guid"))
    }
}

#[cfg(windows)]
const PART_FIXTURE_PATH: &str = r"C:\fixtures\Bracket.obk";
#[cfg(not(windows))]
const PART_FIXTURE_PATH: &str = "/fixtures/Bracket.obk";
#[cfg(windows)]
const DRAWING_FIXTURE_PATH: &str = r"C:\fixtures\Bracket.odw";
#[cfg(not(windows))]
const DRAWING_FIXTURE_PATH: &str = "/fixtures/Bracket.odw";

pub(crate) fn drawing_workspace() -> (
    FileWorkspace<SilentObserver, SilentObserver, MemoryDocumentFiles>,
    SequenceGuids,
) {
    let mut guids = SequenceGuids(0);
    let mut files = FileWorkspace::new(SilentObserver, MemoryDocumentFiles::default());
    let part = files
        .create(
            Path::new(PART_FIXTURE_PATH),
            DocumentPackage::empty(DOCUMENT_PART, "Bracket.obk"),
            SilentObserver,
            "test",
            &mut guids,
        )
        .expect("create part");
    files
        .commands(part.session_id)
        .expect("part commands")
        .run("Seed Params", |snapshot, ids| {
            let id1 = ids.allocate().map_err(|e| e.to_string())?;
            let id2 = ids.allocate().map_err(|e| e.to_string())?;
            snapshot
                .parameters
                .insert_authored_expression(id1, "d0", MODEL_PARAM, "5 cm", Dimension::Length)
                .map_err(|e| e.to_string())?;
            snapshot
                .parameters
                .insert_authored_expression(id2, "d1", MODEL_PARAM, "3 cm", Dimension::Length)
                .map_err(|e| e.to_string())?;
            Ok::<(), String>(())
        })
        .expect("seed params");

    let dwg = files
        .create(
            Path::new(DRAWING_FIXTURE_PATH),
            DocumentPackage::empty(DOCUMENT_DRAWING, "Bracket.odw"),
            SilentObserver,
            "test",
            &mut guids,
        )
        .expect("create drawing");
    files
        .commands(dwg.session_id)
        .expect("dwg commands")
        .run("Seed Drawing", |snapshot, _| {
            let mut drawing = DrawingDocument::new();
            drawing
                .set_model_reference(PART_FIXTURE_PATH)
                .map_err(|e| e.to_string())?;
            let base = DrawingBaseViewDefinition::new("FRONT", BASE_VIEW_FRONT, 2.0, [120., 100.])
                .map_err(|e| e.to_string())?;
            drawing
                .add_base_view_definition(0, base)
                .map_err(|e| e.to_string())?;
            snapshot.drawing = Some(drawing);
            Ok::<(), String>(())
        })
        .expect("seed drawing");
    files.activate(dwg.session_id).expect("activate drawing");
    (files, guids)
}
