// SPDX-License-Identifier: GPL-2.0-only
//! The record of trims that an untrim uses (#4405).

use super::{
    TrimKeepRegion, UntrimStages, trim_body_by_plane, trim_body_with_uv_loop,
    trim_surface_with_uv_loop, untrim_surface_stages,
};
use crate::{
    feature::non_parametric_base::BrepBodyModel, surfacing::primary_surfaces::primitive_plane,
};

const HOLE: [[f64; 2]; 4] = [[0.4, 0.4], [0.6, 0.4], [0.6, 0.6], [0.4, 0.6]];

fn plate() -> BrepBodyModel {
    let plane = primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 10.0, 10.0);
    plane.expect("plate").to_brep_body_model()
}

/// Keep the part of `body` below `x` cm.
fn cut_at(body: &BrepBodyModel, x: f64, keep: TrimKeepRegion) -> BrepBodyModel {
    trim_body_by_plane(body, [x, 0.0, 0.0], [1.0, 0.0, 0.0], keep).expect("plane cut")
}

fn untrim_last(body: &BrepBodyModel) -> BrepBodyModel {
    untrim_surface_stages(body, 0, UntrimStages::Last).expect("untrim")
}

#[test]
fn last_removes_one_trim_at_a_time() {
    let first = cut_at(&plate(), 8.0, TrimKeepRegion::KeepInside);
    let second = cut_at(&first, 2.0, TrimKeepRegion::KeepOutside);
    let third = trim_body_with_uv_loop(&second, &HOLE, TrimKeepRegion::KeepOutside).unwrap();
    assert_eq!(third.faces.len(), 1, "a hole does not divide the plate");
    assert_eq!(third.faces[0].trim_stages.len(), 3);
    assert_eq!(untrim_last(&third), second);
    assert_eq!(untrim_last(&second), first);
    assert_eq!(untrim_last(&first), plate());
}

#[test]
fn all_removes_each_trim_and_its_record() {
    let first = cut_at(&plate(), 8.0, TrimKeepRegion::KeepInside);
    let second = cut_at(&first, 2.0, TrimKeepRegion::KeepOutside);
    let restored = untrim_surface_stages(&second, 0, UntrimStages::All).unwrap();
    assert_eq!(restored, plate());
}

#[test]
fn a_trim_of_a_patch_records_one_stage() {
    let plane = primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 10.0, 10.0).unwrap();
    let holed = trim_surface_with_uv_loop(&plane, &HOLE, TrimKeepRegion::KeepOutside).unwrap();
    assert_eq!(untrim_last(&holed), plate());
}

/// The second cut changes only the part that it goes through.
#[test]
fn a_part_that_a_trim_does_not_change_gets_no_stage() {
    let parts = cut_at(&plate(), 8.0, TrimKeepRegion::Divide);
    let cut = cut_at(&parts, 4.0, TrimKeepRegion::Divide);
    let stages: Vec<usize> = cut.faces.iter().map(|f| f.trim_stages.len()).collect();
    assert_eq!(stages, [2, 2, 1]);
}

#[test]
fn last_is_refused_for_a_trimmed_face_without_a_record() {
    let mut imported = cut_at(&plate(), 8.0, TrimKeepRegion::KeepInside);
    imported.faces[0].trim_stages.clear();
    let refusal = untrim_surface_stages(&imported, 0, UntrimStages::Last).unwrap_err();
    assert!(
        refusal.to_string().contains("no record of its trims"),
        "{refusal}"
    );
    let all = untrim_surface_stages(&imported, 0, UntrimStages::All).unwrap();
    assert_eq!(all, plate());
}
