// SPDX-License-Identifier: GPL-2.0-only
use super::*;

fn with(vector: ProjectionVector) -> CurveProjection {
    CurveProjection {
        on_surface: true,
        vector,
        picked: Some(WorkAxisReference::OriginY),
        limits: None,
    }
}

#[test]
fn only_the_picked_choice_reads_the_selected_axis() {
    let refuse = |_| Err("read".to_owned());
    assert!(with(ProjectionVector::X).rule(refuse).is_ok());
    assert_eq!(
        with(ProjectionVector::Normal).rule(refuse),
        Ok(ProjectionRule::Normal)
    );
    assert!(with(ProjectionVector::Picked).rule(refuse).is_err());
}

#[test]
fn a_view_direction_without_length_is_refused() {
    let made = with(ProjectionVector::View([0.0; 3])).rule(|_| Ok([0.0; 3]));
    assert!(made.unwrap_err().contains("above zero"));
}
