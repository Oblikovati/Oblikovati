// SPDX-License-Identifier: GPL-2.0-only
//! Each field of a dress-up panel changes the feature that the panel makes (#4308).
use super::{
    PartFeatureKind as Kind,
    test_args_fixture::{Fixture, OFF, ON, chosen, fixture, selected, typed},
};
use crate::feature::{
    part::PartFeatureDefinition,
    work_plane::{WorkPlaneDistance, WorkPlaneReference},
};
use oblikovati_command_core::{CommandSlice, PanelValue, ToolLaunchMode, ToolStepOutcome};
use oblikovati_sketch::WorkPlaneOrigin;
use serde_json::json;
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
fn the_fillet_panel_changes_the_radius_along_one_edge() {
    let mut part = box_part();
    let edge = vertical(&mut part);
    let values = [
        ("edges", selected([&edge])),
        ("radius", typed("1 mm")),
        ("type", chosen("Variable")),
        (
            "positions",
            PanelValue::Text(json!([["0", "1 mm"], ["1", "2 mm"]]).to_string()),
        ),
    ];
    part.panel(Kind::Fillet, &values);
    let PartFeatureDefinition::Fillet(made) = part.last() else {
        panic!("{:?}", part.last());
    };
    assert_eq!(made.recipe().options.variable_points.len(), 2);
    // Between the volumes for a constant radius of 1 mm and of 2 mm.
    let removed = 2.0 - part.volume();
    let constant = |radius: f64| 2.0 * (1.0 - FRAC_PI_4) * radius * radius;
    assert!(
        (constant(0.1)..constant(0.2)).contains(&removed),
        "{removed}"
    );
}

#[test]
fn the_fillet_panel_builds_conic_and_g2_sections() {
    let mut part = box_part();
    let edge = vertical(&mut part);
    let conic = [
        ("edges", selected([&edge])),
        ("radius", typed("2 mm")),
        ("section", chosen("Conic")),
        ("rho", typed("0.3")),
    ];
    part.panel(Kind::Fillet, &conic);
    let conic_vol = part.volume();
    let mut part = box_part();
    let edge = vertical(&mut part);
    let g2 = [
        ("edges", selected([&edge])),
        ("radius", typed("2 mm")),
        ("section", chosen("G2")),
    ];
    part.panel(Kind::Fillet, &g2);
    assert!(conic_vol < 2.0 && part.volume() < 2.0);
    assert!((conic_vol - part.volume()).abs() > 1e-4);
    let id = part.doc.features().features().last().unwrap().id();
    let edited = [
        ("section".to_owned(), chosen("Conic")),
        ("rho".to_owned(), typed("0.3")),
    ]
    .into();
    assert_eq!(
        super::PartFeatureSlice::edit_from_panel(&mut part.doc, &mut part.eval, id, &edited),
        Ok(true)
    );
    assert!((part.volume() - conic_vol).abs() < 1e-5);
}

#[test]
fn the_fillet_panel_builds_and_edits_corner_setback() {
    let mut part = box_part();
    let eval = part.eval.evaluate(&mut part.doc).unwrap();
    let body = eval.evaluation().ordered_bodies().next().unwrap();
    let (scope, guid) = (eval.scope(), eval.document_guid());
    let corner = body
        .subentity_reference_keys(scope, guid)
        .unwrap()
        .into_iter()
        .find(|k| {
            body.resolve_topology_point(scope, guid, k).is_ok_and(|p| {
                (p[0] - 1.0).abs() < 1e-4 && p[1].abs() < 1e-4 && (p[2] - 2.0).abs() < 1e-4
            })
        })
        .expect("corner vertex at (1, 0, 2)");
    let vertex = format!("vertex:{}", crate::kernel::body_queries::hex_key(&corner));
    let edges: Vec<String> = [[1.0, 0.0, 1.0], [1.5, 0.0, 2.0], [1.0, 0.5, 2.0]]
        .into_iter()
        .map(|pt| format!("edge:{}", part.edge(pt)))
        .collect();
    let values = [
        (
            "edges",
            selected([edges[0].as_str(), edges[1].as_str(), edges[2].as_str()]),
        ),
        ("radius", typed("1 mm")),
        ("type", chosen("Corner Setback")),
        ("setback_vertex", selected([&vertex])),
        ("setback_minimal", OFF),
        ("setback_distance", typed("2.5 mm")),
        ("chain", OFF),
    ];
    part.panel(Kind::Fillet, &values);
    let vol_explicit = part.volume();
    assert!(vol_explicit < 2.0 && vol_explicit > 1.9);
    let id = part.doc.features().features().last().unwrap().id();
    let edited = [("setback_distance".to_owned(), typed("2 mm"))].into();
    assert_eq!(
        super::PartFeatureSlice::edit_from_panel(&mut part.doc, &mut part.eval, id, &edited),
        Ok(true)
    );
    assert!(part.volume() < 2.0 && part.volume() > 1.9);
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

/// The face selects which side has the first distance (#4425).
#[test]
fn the_chamfer_panel_measures_the_distance_on_the_reference_face() {
    let left = ([1.0, 0.5, 1.0], [-1.0, 0.0, 0.0], 1.3);
    let front = ([1.5, 0.0, 1.0], [0.0, -1.0, 0.0], 1.1);
    for (center, normal, bevel_end) in [left, front] {
        let mut part = box_part();
        let edge = format!("edge:{}", part.edge([1.0, 0.0, 1.0]));
        let values = [
            ("edges", selected([&edge])),
            ("reference_face", selected([&part.face(center, normal)])),
            ("mode", chosen("TwoDistances")),
            ("distance", typed("1 mm")),
            ("distance2", typed("3 mm")),
        ];
        part.panel(Kind::Chamfer, &values);
        part.assert_volume(2.0 - 0.03);
        part.edge([bevel_end, 0.0, 1.0]);
    }
}

#[test]
fn the_chamfer_panel_bevels_a_part_of_the_edge() {
    let mut part = box_part();
    let mut values = vec![
        ("edges", selected([&vertical(&mut part)])),
        ("distance", typed("1 mm")),
        ("partial", ON),
        ("partial_start", typed("5 mm")),
        ("partial_length", typed("16 mm")),
    ];
    part.assert_panel_refused(Kind::Chamfer, &values, "a span of the 2 cm edge");
    values[4] = ("partial_length", typed("10 mm"));
    part.panel(Kind::Chamfer, &values);
    part.assert_volume(2.0 - 0.005);

    // Driven dimension ("Chamfer" and "To Start") roundtrips through panel edit.
    let mut part = box_part();
    let edge = vertical(&mut part);
    let driven_chamfer = [
        ("edges", selected([&edge])),
        ("distance", typed("1 mm")),
        ("partial", ON),
        ("partial_driven", chosen("Chamfer")),
        ("partial_start", typed("4 mm")),
        ("partial_end", typed("6 mm")),
    ];
    part.panel(Kind::Chamfer, &driven_chamfer);
    part.assert_volume(2.0 - 0.005);
    let id = part.doc.features().features().last().unwrap().id();
    let edited = [
        ("partial_driven".to_owned(), chosen("To Start")),
        ("partial_length".to_owned(), typed("8 mm")),
        ("partial_end".to_owned(), typed("2 mm")),
    ]
    .into();
    assert_eq!(
        super::PartFeatureSlice::edit_from_panel(&mut part.doc, &mut part.eval, id, &edited),
        Ok(true)
    );
    part.assert_volume(2.0 - 0.004);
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

/// The walls are on both sides of the faces, but the wall of one face has its own thickness.
#[test]
fn the_shell_panel_gives_one_face_its_own_wall_on_both_sides() {
    let mut part = box_part();
    let top = part.face([1.5, 0.5, 2.0], [0.0, 0.0, 1.0]);
    let side = part.face([1.5, 0.0, 1.0], [0.0, -1.0, 0.0]);
    let values = [
        ("remove_faces", selected([&top])),
        ("thickness", typed("2 mm")),
        ("direction", chosen("Both")),
        ("override_faces", selected([&side])),
        ("override_thickness", typed("1 mm")),
    ];
    part.panel(Kind::Shell, &values);
    let outside = 1.2 * 1.15 * 2.1;
    let hollow = 0.8 * 0.85 * 1.9;
    part.assert_volume(outside - hollow);
}

#[test]
fn the_shell_panel_rounds_the_outer_corners() {
    let volume = |form: &str| {
        let mut part = box_part();
        let top = part.face([1.5, 0.5, 2.0], [0.0, 0.0, 1.0]);
        let values = [
            ("remove_faces", selected([&top])),
            ("thickness", typed("1 mm")),
            ("direction", chosen("Outside")),
            ("shell_type", chosen(form)),
        ];
        part.panel(Kind::Shell, &values);
        part.volume()
    };
    assert!(volume("Rounded") < volume("Sharp"));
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

/// The change of the volume of the box when its side at x = 2 gets a draft of 5 deg.
const DRAFTED: f64 = 2.0 * 0.087_488_663_525_924;

#[test]
fn the_draft_panel_uses_the_fixed_side_the_angle_and_the_flip() {
    let bottom = |part: &mut Fixture| part.face([1.5, 0.5, 0.0], [0.0, 0.0, -1.0]);
    let mut changes = Vec::new();
    for (plane, flip) in [(true, OFF), (true, ON), (false, OFF), (false, ON)] {
        let mut part = box_part();
        let side = part.face([2.0, 0.5, 1.0], [1.0, 0.0, 0.0]);
        let fixed = match plane {
            true => "origin/plane/xy".to_owned(),
            false => bottom(&mut part),
        };
        let values = [
            ("faces", selected([&side])),
            ("neutral_plane", selected([&fixed])),
            ("flip", flip),
        ];
        part.panel(Kind::Draft, &values);
        changes.push(part.volume() - 2.0);
    }
    for change in &changes {
        assert!((change.abs() - DRAFTED).abs() < 1e-4, "{changes:?}");
    }
    // The flip changes the side to which the face leans.
    assert!(changes[0] * changes[1] < 0.0, "{changes:?}");
    assert!(changes[2] * changes[3] < 0.0, "{changes:?}");
    let mut part = box_part();
    let side = part.face([2.0, 0.5, 1.0], [1.0, 0.0, 0.0]);
    let incomplete = [("faces", selected([&side]))];
    part.assert_panel_refused(Kind::Draft, &incomplete, "neutral_plane");
}

#[test]
fn the_draft_panel_turns_a_side_about_the_parting_plane() {
    let wedge = 0.087_488_663_525_924;
    let side_at = |part: &mut Fixture| part.face([2.0, 0.5, 1.0], [1.0, 0.0, 0.0]);
    let mut changes = Vec::new();
    for flip in [OFF, ON] {
        let (mut part, plane) = box_with_plane();
        let side = side_at(&mut part);
        let top = part.face([1.5, 0.5, 2.0], [0.0, 0.0, 1.0]);
        let values = [
            ("faces", selected([&side])),
            ("neutral_plane", selected([&top])),
            ("parting_plane", selected([&plane])),
            ("flip", flip),
        ];
        part.panel(Kind::Draft, &values);
        changes.push(part.volume() - 2.0);
    }
    // The plane at 0.5 cm divides the height into 0.5 and 1.5 cm: (1.5^2 - 0.5^2) / 2 = 1.
    for change in &changes {
        assert!((change.abs() - wedge).abs() < 1e-4, "{changes:?}");
    }
    assert!(changes[0] * changes[1] < 0.0, "{changes:?}");
}

/// The box, and a work plane at z = 0.5 cm.
fn box_with_plane() -> (Fixture, String) {
    let mut part = box_part();
    let plane = PartFeatureDefinition::Offset {
        base: WorkPlaneReference::Origin(WorkPlaneOrigin::XY),
        distance: WorkPlaneDistance::Constant(0.5),
    };
    let id = part.doc.append_feature("Plane1", plane).unwrap();
    (part, format!("plane/{}", id.0))
}

#[test]
fn the_split_panel_keeps_the_selected_side_of_the_plane() {
    for (keep, bodies, volume) in [("Both", 2, 2.0), ("SideA", 1, 1.5), ("SideB", 1, 0.5)] {
        let (mut part, plane) = box_with_plane();
        let values = [
            ("target", selected(["body/0"])),
            ("tool", selected([&plane])),
            ("keep_side", chosen(keep)),
        ];
        let reply = part.panel(Kind::Split, &values);
        assert_eq!(reply["bodies"], bodies, "{keep}");
        part.assert_volume(volume);
    }
}

#[test]
fn the_split_panel_cuts_faces_without_a_change_of_the_volume() {
    for (whole_body, faces) in [(true, 10), (false, 7)] {
        let (mut part, plane) = box_with_plane();
        let side = part.face([2.0, 0.5, 1.0], [1.0, 0.0, 0.0]);
        let target = if whole_body { "body/0" } else { side.as_str() };
        let values = [
            ("target", selected([target])),
            ("tool", selected([&plane])),
            ("mode", chosen("SplitFace")),
        ];
        part.panel(Kind::Split, &values);
        part.assert_volume(2.0);
        let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
        let body = evaluated.evaluation().ordered_bodies().next().unwrap();
        let keys = body.face_reference_keys(evaluated.scope(), evaluated.document_guid());
        assert_eq!(keys.unwrap().len(), faces, "whole body: {whole_body}");
    }
}

#[test]
fn a_split_without_a_tool_or_with_a_side_that_has_no_effect_is_refused() {
    let (mut part, plane) = box_with_plane();
    let side = part.face([2.0, 0.5, 1.0], [1.0, 0.0, 0.0]);
    let body = ("target", selected(["body/0"]));
    part.assert_panel_refused(Kind::Split, std::slice::from_ref(&body), "tool");
    let tool = ("tool", selected([&plane]));
    let faces = ("mode", chosen("SplitFace"));
    let kept = [body, tool.clone(), faces, ("keep_side", chosen("SideA"))];
    part.assert_panel_refused(Kind::Split, &kept, "keep_side");
    let solid = [("target", selected([&side])), tool];
    part.assert_panel_refused(Kind::Split, &solid, "a body for SplitSolid");
    let key = side.trim_start_matches("face:");
    let error = part
        .try_add("split", json!({ "faceRefs": [key] }))
        .unwrap_err();
    assert!(error.contains("split tool"), "{error}");
}

/// The panel could only join the new material to the body (#4432).
#[test]
fn the_thicken_panel_makes_each_kind_of_output() {
    for (output, volume, bodies) in [("Join", 2.5, 1), ("Cut", 1.5, 1), ("New Solid", 2.5, 2)] {
        let mut part = box_part();
        let side = part.face([1.0, 0.5, 2.0], [0.0, 0.0, 1.0]);
        let direction = if output == "Cut" {
            "Negative"
        } else {
            "Positive"
        };
        let values = [
            ("faces", selected([&side])),
            ("distance", typed("5 mm")),
            ("direction", chosen(direction)),
            ("output", chosen(output)),
        ];
        part.panel(Kind::ThickenOffset, &values);
        assert_eq!(part.body_count(), bodies, "{output}");
        part.assert_volume(volume);
        let id = part.doc.features().features().last().unwrap().id();
        let (_, shown) = super::panel_edit::shown_values(&part.doc, id).unwrap();
        assert_eq!(shown["output"], chosen(output));
    }
}

/// A surface can lie on its source face, but a wall needs a thickness (#4432).
#[test]
fn only_a_surface_offset_can_have_a_distance_of_zero() {
    let tool = |output: &str, distance: &str| {
        let slice = super::PartFeatureSlice::new(Kind::ThickenOffset);
        let tool = slice.start_tool(ToolLaunchMode::Create).into_option();
        let mut tool = tool.unwrap();
        let _ = tool.on_panel_edit("output", chosen(output));
        tool.on_panel_edit("distance", typed(distance))
    };
    let refused = |outcome| matches!(outcome, ToolStepOutcome::Rejected { .. });
    assert!(!refused(tool("Surface", "0 mm")));
    assert!(refused(tool("Surface", "-1 mm")));
    assert!(refused(tool("Join", "0 mm")));
}

/// Only the solid knows which side of a face is outside: the two ends of a sweep and the sides of
/// a profile have different directions of their surfaces (#4432).
#[test]
fn the_positive_direction_of_each_face_is_away_from_the_solid() {
    let faces = [
        ([1.0, 0.5, 1.0], [-1.0, 0.0, 0.0], 2.0),
        ([2.0, 0.5, 1.0], [1.0, 0.0, 0.0], 2.0),
        ([1.5, 0.0, 1.0], [0.0, -1.0, 0.0], 2.0),
        ([1.5, 1.0, 1.0], [0.0, 1.0, 0.0], 2.0),
        ([1.5, 0.5, 0.0], [0.0, 0.0, -1.0], 1.0),
        ([1.5, 0.5, 2.0], [0.0, 0.0, 1.0], 1.0),
    ];
    for (center, normal, area) in faces {
        let mut part = box_part();
        let side = part.face(center, normal);
        let values = [
            ("faces", selected([&side])),
            ("distance", typed("5 mm")),
            ("output", chosen("Join")),
        ];
        part.panel(Kind::ThickenOffset, &values);
        part.assert_volume(2.0 + 0.5 * area);
    }
}
