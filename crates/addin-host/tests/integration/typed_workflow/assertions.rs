// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use oblikovati_foundation::DocumentId;

pub(crate) type WorkflowWorkspace = oblikovati_workspace::Workspace<NativeDocumentFiles>;

pub(crate) fn assert_saved_workflow(
    workspace: &WorkflowWorkspace,
    path: &Path,
    report: &WorkflowReport,
) {
    assert!(path.is_file());
    let id = DocumentId::new(report.reopened).unwrap();
    let session = workspace.document(id).unwrap().as_part().unwrap();
    assert!(!session.is_dirty());
    let part = session.document();
    let placed = &part.sketches().sketches()[0];
    placed.require_fully_constrained(part.parameters()).unwrap();
    let circle = placed.geometry().circles()[0];
    assert_eq!(circle.radius.to_bits(), report.radius_bits);
    assert_ne!(report.created, report.reopened);
    assert!(part.parameters().find(&report.parameter).is_some());
}
