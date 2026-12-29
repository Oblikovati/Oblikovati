// SPDX-License-Identifier: GPL-2.0-only
//! Tests of the offset of a trimmed sheet (#4405).

use super::*;
use crate::surfacing::{
    primary_surfaces::{primitive_cylinder_with_options, primitive_plane},
    trim_extend::{TrimKeepRegion, UntrimStages, trim_surface_with_uv_loop, untrim_surface_stages},
};

const MIDDLE: [[f64; 2]; 4] = [[0.25, 0.25], [0.75, 0.25], [0.75, 0.75], [0.25, 0.75]];
const LEFT_HALF: [[f64; 2]; 4] = [[0.0, 0.0], [0.5, 0.0], [0.5, 1.0], [0.0, 1.0]];
const AROUND: [[f64; 2]; 4] = [[-1.0, -1.0], [2.0, -1.0], [2.0, 2.0], [-1.0, 2.0]];

fn plane() -> NurbsSurfacePatch {
    primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 6.0, 4.0).expect("plane")
}

fn trimmed(region: &[[f64; 2]], keep: TrimKeepRegion) -> BrepBodyModel {
    trim_surface_with_uv_loop(&plane(), region, keep).expect("trim")
}

fn offset_of(body: &BrepBodyModel, face: usize) -> BrepBodyModel {
    let sheet = trimmed_face_sheet(body, face).expect("face");
    offset_trimmed_sheet(&sheet.expect("a trim with an effect"), 0.5).expect("offset")
}

#[test]
fn an_offset_keeps_the_trim_and_its_stage() {
    for (region, keep) in [
        (MIDDLE, TrimKeepRegion::KeepInside),
        (MIDDLE, TrimKeepRegion::KeepOutside),
        (LEFT_HALF, TrimKeepRegion::KeepInside),
    ] {
        let source = trimmed(&region, keep);
        let offset = offset_of(&source, 0);
        assert_eq!(offset.faces.len(), 1);
        assert_eq!(offset.faces[0].loops, source.faces[0].loops);
        assert_eq!(offset.faces[0].trim_stages, source.faces[0].trim_stages);
        let moved = surface_of(&offset.faces[0]).expect("surface");
        assert!((moved.eval(0.5, 0.5)[2] - 0.5).abs() < 1e-11);
    }
}

#[test]
fn untrim_last_on_an_offset_gives_the_full_offset() {
    let offset = offset_of(&trimmed(&MIDDLE, TrimKeepRegion::KeepInside), 0);
    let full = untrim_surface_stages(&offset, 0, UntrimStages::Last).expect("untrim");
    assert!(full.faces[0].loops.is_empty() && full.faces[0].trim_stages.is_empty());
}

#[test]
fn a_loop_that_removes_nothing_is_not_a_trim() {
    let source = trimmed(&AROUND, TrimKeepRegion::KeepInside);
    assert!(!source.faces[0].loops.is_empty(), "the source has a loop");
    assert_eq!(trimmed_face_sheet(&source, 0), Ok(None));
    assert_eq!(
        trimmed_face_sheet(&plane().to_brep_body_model(), 0),
        Ok(None)
    );
}

#[test]
fn each_part_of_a_divided_surface_has_its_own_offset() {
    let parts = trimmed(&LEFT_HALF, TrimKeepRegion::Divide);
    assert_eq!(parts.faces.len(), 2);
    for index in 0..2 {
        assert_eq!(
            offset_of(&parts, index).faces[0].loops,
            parts.faces[index].loops
        );
    }
}

/// The kernel makes a body from the offset only when no loop refers to an edge of the source.
#[test]
fn the_offset_does_not_refer_to_the_edges_of_the_source() {
    let mut source = trimmed(&MIDDLE, TrimKeepRegion::KeepInside);
    source.faces[0].loops[0].uses[1].edge = 7;
    let offset = offset_of(&source, 0);
    assert!(
        offset.faces[0].loops[0]
            .uses
            .iter()
            .all(|side| side.edge == 0)
    );
}

#[test]
fn a_trimmed_cylinder_goes_to_a_different_radius_with_its_trim() {
    let axis = [0.0, 0.0, 1.0];
    let cylinder =
        primitive_cylinder_with_options([0.0; 3], axis, 2.0, 5.0, None, None, None, None);
    let cylinder = surface_of(&cylinder.expect("cylinder").faces[0]).expect("surface");
    let source = trim_surface_with_uv_loop(&cylinder, &MIDDLE, TrimKeepRegion::KeepInside);
    let source = source.expect("trim");
    let offset = offset_of(&source, 0);
    let moved = surface_of(&offset.faces[0]).expect("surface");
    let [x, y, _] = moved.eval(0.5, 0.5);
    assert!(((x.hypot(y) - 2.0).abs() - 0.5).abs() < 0.01, "{x} {y}");
    assert_eq!(offset.faces[0].loops, source.faces[0].loops);
}

#[test]
fn an_input_without_a_correct_offset_is_refused() {
    let mut source = trimmed(&MIDDLE, TrimKeepRegion::KeepInside);
    let refusal = |body: &BrepBodyModel, face| trimmed_face_sheet(body, face).expect_err("refusal");
    assert!(refusal(&source, 3).contains("face_index 3 out of range 0..1"));
    let parts = trimmed(&LEFT_HALF, TrimKeepRegion::Divide);
    let many = offset_trimmed_sheet(&parts, 0.5).expect_err("two faces");
    assert!(many.contains("2 faces: expected one face"));
    source.faces[0].loops[0].uses[0].pcurve = None;
    assert!(refusal(&source, 0).contains("no curve in U and V"));
    source.faces[0].surface.bspline = None;
    assert!(refusal(&source, 0).contains("expected \"bspline\""));
}
