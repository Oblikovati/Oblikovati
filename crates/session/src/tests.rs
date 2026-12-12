// SPDX-License-Identifier: GPL-2.0-only

use super::*;
use oblikovati_api::wire::TransactionEventPayload;
use oblikovati_model::{
    identity::RecipeIdAllocator, parameter::ParameterCollection, property::DocumentProperties,
    units::UnitsOfMeasure,
};

struct RejectUnexpectedObservation;
impl TransactionObserver for RejectUnexpectedObservation {
    fn before(&mut self, _: &TransactionEventPayload, _: &DocumentSnapshot) -> Result<(), String> {
        panic!("expected no transition during depth validation")
    }
    fn after(&mut self, _: &TransactionEventPayload, _: &DocumentSnapshot) {
        panic!("expected no observation during depth validation")
    }
    fn changed(&mut self, _: u64, _: u64) {
        panic!("expected no change during depth validation")
    }
}

pub(crate) fn empty_test_snapshot() -> DocumentSnapshot {
    DocumentSnapshot {
        work_geometry: Default::default(),
        sketches: Default::default(),
        attributes: Default::default(),
        attachments: Default::default(),
        interests: Default::default(),
        resources: Default::default(),
        assets: Default::default(),
        model_states: None,
        ipart_factory: None,
        assembly: None,
        drawing: None,
        body_names: Default::default(),
        origin_visibility: Default::default(),
        export_objects: Default::default(),
        design_views: Default::default(),
        part_design_views: None,
        sketch_settings: None,
        parameters: ParameterCollection::new(UnitsOfMeasure::default()),
        properties: DocumentProperties::default(),
    }
}

#[test]
fn nesting_overflow_preserves_group_and_is_visible() {
    let snapshot = empty_test_snapshot();
    let history = DocumentEditHistory::new(snapshot, RecipeIdAllocator::default()).unwrap();
    let mut session = DocumentSession::new(1, history, RejectUnexpectedObservation);
    session.begin("outer").unwrap();
    session.group.as_mut().unwrap().depth = u64::MAX;
    let error = session.begin("overflow").unwrap_err();
    assert_eq!(error, SessionError::DepthExhausted);
    assert!(error.to_string().contains("u64::MAX"));
    assert_eq!(session.group.as_ref().unwrap().depth, u64::MAX);
    assert_eq!(session.group.as_ref().unwrap().label, "outer");
    assert_eq!(session.generation(), 0);
}
