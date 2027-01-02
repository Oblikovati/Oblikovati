// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::{
    feature::{FeatureReadKey, surfacing_feature::LiveInputs},
    surfacing::NurbsCurve3D,
};

const AXIS: FeatureId = FeatureId(7);

fn revolve(axis_feature: Option<FeatureId>) -> SurfacingOperation {
    SurfacingOperation::Revolve {
        profile: NurbsCurve3D::line([2.0, 0.0, 0.0], [2.0, 0.0, 3.0]),
        axis_origin: [0.0; 3],
        axis_dir: [0.0, 0.0, 1.0],
        angle_rad: 1.0,
        axis_feature,
        turn: None,
    }
}

fn part_with_line(line: Option<WorkAxisLine>) -> DocumentSnapshot {
    let id = oblikovati_foundation::DocumentId::new(1).unwrap();
    let mut part = crate::PartDocument::new(id, "Axis").to_eval_snapshot();
    let mut live = LiveInputs::default();
    live.set_axis(AXIS, line);
    assert_eq!(live.is_empty(), line.is_none());
    part.live_inputs = live;
    part
}

#[test]
fn a_surface_reads_the_axis_that_it_follows() {
    let made = SurfacingFeatureDefinition::new(revolve(Some(AXIS))).unwrap();
    assert_eq!(made.followed_axis(), Some(AXIS));
    assert!(made.reads().keys().contains(&FeatureReadKey::Feature(AXIS)));
    assert!(made.needs_current_sources());
    let fixed = SurfacingFeatureDefinition::new(revolve(None)).unwrap();
    assert!(fixed.followed_axis().is_none() && !fixed.needs_current_sources());
}

#[test]
fn a_moved_axis_gives_its_line_and_a_lost_axis_is_a_failure() {
    let line = WorkAxisLine::new([0.0, 1.0, 0.0], [1.0, 0.0, 0.0]).unwrap();
    let mut made = revolve(Some(AXIS));
    refresh_axis(&mut made, &part_with_line(Some(line))).unwrap();
    let SurfacingOperation::Revolve {
        axis_origin,
        axis_dir,
        ..
    } = made
    else {
        panic!("{made:?}");
    };
    assert_eq!((axis_origin, axis_dir), ([0.0, 1.0, 0.0], [1.0, 0.0, 0.0]));
    let error = refresh_axis(&mut revolve(Some(AXIS)), &part_with_line(None)).unwrap_err();
    assert!(error.contains("work axis"), "{error}");
    refresh_axis(&mut revolve(None), &part_with_line(None)).unwrap();
}
