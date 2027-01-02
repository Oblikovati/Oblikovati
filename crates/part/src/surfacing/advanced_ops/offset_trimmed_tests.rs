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
    offset_trimmed_sheet(
        &sheet.expect("a trim with an effect"),
        0.5,
        &OffsetRecipe::default(),
    )
    .expect("offset")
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
    let many = offset_trimmed_sheet(&parts, 0.5, &OffsetRecipe::default()).expect_err("two faces");
    assert!(many.contains("2 faces: expected one face"));
    source.faces[0].loops[0].uses[0].pcurve = None;
    assert!(refusal(&source, 0).contains("no curve in U and V"));
    source.faces[0].surface.bspline = None;
    assert!(refusal(&source, 0).contains("expected \"bspline\""));
}

/// A body with a divided surface between two other surfaces.
#[test]
fn the_parts_of_one_surface_leave_the_other_surfaces_out() {
    let mut body = trimmed(&LEFT_HALF, TrimKeepRegion::Divide);
    let other = trimmed(&MIDDLE, TrimKeepRegion::KeepInside).faces.remove(0);
    let moved = |z: f64| {
        let mut face = other.clone();
        let poles = &mut face.surface.bspline.as_mut().unwrap().poles;
        poles.iter_mut().for_each(|pole| pole.z += z);
        face
    };
    body.faces.insert(0, moved(1.0));
    body.faces.push(moved(2.0));
    let (parts, place) = surface_parts(&body, 2).expect("parts");
    assert_eq!((parts.faces.len(), place), (2, 1));
    assert_eq!(parts.faces[0].loops, body.faces[1].loops);
    assert_eq!(parts.faces[1].loops, body.faces[2].loops);
    let (alone, place) = surface_parts(&body, 3).expect("parts");
    assert_eq!((alone.faces.len(), place), (1, 0));
    assert_eq!(alone.faces[0].surface, body.faces[3].surface);
    assert!(surface_parts(&body, 4).unwrap_err().contains("0..4"));
}

#[test]
fn a_changed_surface_takes_the_trims_only_with_the_same_ranges() {
    let parts = trimmed(&LEFT_HALF, TrimKeepRegion::Divide);
    let kept = with_trims_of(plane().to_brep_body_model(), &parts).expect("trims");
    assert_eq!(kept.faces.len(), 2);
    assert_eq!(kept.faces[1].loops, parts.faces[1].loops);
    let mut longer = plane();
    longer.u_knots.iter_mut().for_each(|knot| *knot *= 2.0);
    let longer = longer.to_brep_body_model();
    let cause = with_trims_of(longer.clone(), &parts).unwrap_err();
    assert!(
        cause.contains("Untrim or use a natural boundary"),
        "{cause}"
    );
    let full = trimmed(&AROUND, TrimKeepRegion::KeepInside);
    assert!(is_trimmed(&parts.faces[0]).unwrap() && !is_trimmed(&full.faces[0]).unwrap());
    assert_eq!(with_trims_of(longer.clone(), &full), Ok(longer));
}

#[test]
fn a_side_that_the_trims_removed_is_refused() {
    use SurfaceBoundaryEdge::{UMax, UMin, VMax, VMin};
    let sides = [UMin, UMax, VMin, VMax];
    for (region, keep, kept) in [
        (
            LEFT_HALF,
            TrimKeepRegion::KeepInside,
            vec![UMin, VMin, VMax],
        ),
        (MIDDLE, TrimKeepRegion::KeepInside, vec![]),
        (MIDDLE, TrimKeepRegion::KeepOutside, sides.to_vec()),
        (LEFT_HALF, TrimKeepRegion::Divide, sides.to_vec()),
        (AROUND, TrimKeepRegion::KeepInside, sides.to_vec()),
    ] {
        let parts = trimmed(&region, keep);
        let left = sides
            .into_iter()
            .filter(|side| refuse_trimmed_side(&parts, *side).is_ok());
        assert_eq!(left.collect::<Vec<_>>(), kept, "{region:?} {keep:?}");
    }
    let cause = refuse_trimmed_side(&trimmed(&MIDDLE, TrimKeepRegion::KeepInside), UMin);
    let cause = cause.unwrap_err();
    assert!(
        cause.contains("UMin") && cause.contains("Untrim or use a natural boundary"),
        "{cause}"
    );
}
