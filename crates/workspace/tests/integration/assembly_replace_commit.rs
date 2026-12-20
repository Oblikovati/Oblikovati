// SPDX-License-Identifier: GPL-2.0-only
//! Integration tests proving `Assembly.Replace` slice commit receives `"occurrence"` and
//! `Assembly.Place` relinks cross-document references.

use oblikovati_command_core::{PanelValue, ToolLaunchMode, ToolPick};
use oblikovati_foundation::{
    DocumentGuid, DocumentId, DocumentKind, GuidSource, IdentityTransitionError,
};
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::Workspace;
use std::collections::BTreeMap;

#[derive(Default)]
struct SeqGuids(u64);

impl GuidSource for SeqGuids {
    fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
        self.0 += 1;
        Ok(format!("00000000-0000-4000-8000-{:012x}", self.0)
            .parse()
            .unwrap())
    }
}

fn setup_two_parts_and_assembly() -> (
    Workspace<MemoryDocumentFiles>,
    DocumentId,
    DocumentId,
    DocumentId,
) {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let part1 = ws
        .create_document(DocumentKind::Part, "PartA", "0.170.0", &mut guids)
        .unwrap();
    let part2 = ws
        .create_document(DocumentKind::Part, "PartB", "0.170.0", &mut guids)
        .unwrap();
    let asm = ws
        .create_document(DocumentKind::Assembly, "TopAsm", "0.170.0", &mut guids)
        .unwrap();
    (ws, part1, part2, asm)
}

fn place_values(part: DocumentId, grounded: bool) -> BTreeMap<String, PanelValue> {
    BTreeMap::from([
        (
            "component_path".into(),
            PanelValue::Text(part.raw().to_string()),
        ),
        ("grounded".into(), PanelValue::Toggle(grounded)),
    ])
}

#[test]
fn assembly_replace_slice_commit_receives_occurrence_selector_and_succeeds() {
    let (mut ws, part1, part2, asm) = setup_two_parts_and_assembly();
    ws.commit_assembly_panel_values("Assembly.Place", &place_values(part1, true))
        .unwrap();
    let occ_id = first_occ_id(&ws, asm);
    ws.start_command_in_repl("Assembly.Replace", ToolLaunchMode::Create)
        .unwrap();
    let pick = ToolPick::Entity {
        id: occ_id.to_string(),
        role: "occ".into(),
    };
    ws.repl_mut()
        .active_tool_mut()
        .unwrap()
        .on_viewport_pick(pick);
    ws.edit_active_tool_field(
        "replacement_path",
        PanelValue::Text(part2.raw().to_string()),
    );
    let msg = ws.commit_active_tool(false).unwrap();
    assert!(msg.contains("Replaced"), "unexpected message: {msg}");
    let doc = ws.document(asm).unwrap().as_assembly().unwrap().document();
    assert_eq!(
        doc.occurrences()[0].component,
        format!("doc:{}", part2.raw())
    );
    assert!(
        ws.dependencies()
            .edges()
            .iter()
            .any(|e| e.source == part2 && e.consumer == asm)
    );
}

fn first_occ_id(ws: &Workspace<MemoryDocumentFiles>, asm: DocumentId) -> u64 {
    ws.document(asm)
        .unwrap()
        .as_assembly()
        .unwrap()
        .document()
        .occurrences()[0]
        .session_id
}

#[test]
fn assembly_place_panel_commit_relinks_document_references() {
    let (mut ws, part1, _, asm) = setup_two_parts_and_assembly();
    ws.commit_assembly_panel_values("Assembly.Place", &place_values(part1, true))
        .unwrap();
    assert!(
        ws.dependencies()
            .edges()
            .iter()
            .any(|e| e.source == part1 && e.consumer == asm),
        "expected dependency edge part1 -> asm after Assembly.Place"
    );
    let doc = ws.document(asm).unwrap().as_assembly().unwrap().document();
    assert!(doc.occurrences()[0].grounded);
}
