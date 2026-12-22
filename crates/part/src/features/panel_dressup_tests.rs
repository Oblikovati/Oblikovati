// SPDX-License-Identifier: GPL-2.0-only
//! Each field of a dress-up panel changes the feature that the panel makes (#4308).
use super::{
    PartFeatureKind as Kind,
    args_fixture::{Fixture, OFF, ON, chosen, fixture, selected, typed},
};
use std::f64::consts::FRAC_PI_4;

fn box_part() -> Fixture {
    let mut part = fixture();
    part.add_box();
    part
}

/// The panel reference of one vertical edge; each has a length of 2 cm.
fn vertical(part: &mut Fixture) -> String {
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let body = evaluated.evaluation().ordered_bodies().next().unwrap();
    let (scope, guid) = (evaluated.scope(), evaluated.document_guid());
    let keys = body.edge_reference_keys(scope, guid).unwrap();
    let is_long = |key: &Vec<u8>| body.edge_length(scope, guid, key).unwrap() > 1.5;
    format!("body/0/edge/{}", keys.iter().position(is_long).unwrap())
}

#[test]
fn the_fillet_panel_uses_the_selected_edge_and_the_radius() {
    let mut part = box_part();
    let edge = vertical(&mut part);
    let values = [("edges", selected([&edge])), ("radius", typed("1 mm"))];
    part.panel(Kind::Fillet, &values);
    part.assert_volume(2.0 - 2.0 * (1.0 - FRAC_PI_4) * 0.01);
    part.assert_panel_refused(Kind::Fillet, &[], "edges");
    let absent = [("edges", selected(["body/0/edge/99"]))];
    part.assert_panel_refused(Kind::Fillet, &absent, "existing edge");
}

#[test]
fn the_chamfer_panel_uses_the_values_of_its_mode() {
    let edge = |part: &mut Fixture| ("edges", selected([&vertical(part)]));
    let cases = [
        (vec![], 0.04),
        (
            vec![
                ("mode", chosen("TwoDistances")),
                ("distance2", typed("1 mm")),
            ],
            0.02,
        ),
        (
            vec![
                ("mode", chosen("DistanceAndAngle")),
                ("angle", typed("30 deg")),
            ],
            0.04 * 30f64.to_radians().tan(),
        ),
    ];
    for (mut values, removed) in cases {
        let mut part = box_part();
        values.push(edge(&mut part));
        part.panel(Kind::Chamfer, &values);
        part.assert_volume(2.0 - removed);
    }
}

#[test]
fn the_shell_panel_uses_the_faces_the_thickness_and_the_side() {
    let mut part = box_part();
    let top = part.face([1.5, 0.5, 2.0], [0.0, 0.0, 1.0]);
    let faces = ("remove_faces", selected([&top]));
    part.panel(Kind::Shell, &[faces, ("thickness", typed("1 mm"))]);
    part.assert_volume(2.0 - 0.8 * 0.8 * 1.9);
    let mut part = box_part();
    let faces = ("remove_faces", selected([&top]));
    let outside = [
        faces,
        ("thickness", typed("1 mm")),
        ("direction", chosen("Outside")),
    ];
    part.panel(Kind::Shell, &outside);
    assert!(part.volume() > 1.0, "{}", part.volume());
}

#[test]
fn delete_face_and_replace_face_refuse_options_without_an_engine() {
    let mut part = box_part();
    let top = part.face([1.5, 0.5, 2.0], [0.0, 0.0, 1.0]);
    let lump = [("faces", selected([&top])), ("select_lump_or_void", ON)];
    part.assert_panel_refused(Kind::DeleteFace, &lump, "select_lump_or_void");
    part.panel(Kind::DeleteFace, &lump[..1]);
    let mut part = box_part();
    let chain = [("existing_faces", selected([&top])), ("auto_chain", OFF)];
    part.assert_panel_refused(Kind::ReplaceFace, &chain, "auto_chain");
    part.assert_panel_refused(Kind::ReplaceFace, &chain[..1], "new_faces");
}

#[test]
fn the_thicken_panel_uses_the_distance_and_the_side() {
    let mut part = box_part();
    let top = part.face([1.5, 0.5, 2.0], [0.0, 0.0, 1.0]);
    let faces = ("faces", selected([&top]));
    part.panel(Kind::ThickenOffset, &[faces, ("distance", typed("5 mm"))]);
    part.assert_volume(2.5);
}
