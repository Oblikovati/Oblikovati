// SPDX-License-Identifier: GPL-2.0-only
//! The list fields of the Fillet and Move Bodies panels, the driven dimension of a partial
//! chamfer, and the exchange of its distances (#4432).
use super::{
    PartFeatureKind as Kind,
    test_args_fixture::{Fixture, ON, chosen, fixture, selected, typed},
};
use crate::feature::part::PartFeatureDefinition;
use oblikovati_command_core::{
    CommandSlice, InteractiveTool, PanelControlSpec, PanelValue, ToolLaunchMode, ToolStepOutcome,
};
use serde_json::json;

fn box_part() -> Fixture {
    let mut part = fixture();
    part.add_box();
    part
}

/// An edge of the box that is 2 cm long.
fn long_edge(part: &mut Fixture) -> String {
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let body = evaluated.evaluation().ordered_bodies().next().unwrap();
    let (scope, guid) = (evaluated.scope(), evaluated.document_guid());
    let keys = body.edge_reference_keys(scope, guid).unwrap();
    let is_long = |key: &Vec<u8>| body.edge_length(scope, guid, key).unwrap() > 1.5;
    format!("body/0/edge/{}", keys.iter().position(is_long).unwrap())
}

fn rows(cells: &[[&str; 2]]) -> PanelValue {
    PanelValue::Text(json!(cells).to_string())
}

fn tool(kind: Kind) -> Box<dyn InteractiveTool> {
    let slice = super::PartFeatureSlice::new(kind);
    let tool = slice.start_tool(ToolLaunchMode::Create);
    tool.into_option().unwrap()
}

fn accept(tool: &mut dyn InteractiveTool, field: &str, value: PanelValue) {
    let outcome = tool.on_panel_edit(field, value);
    let is_accepted = matches!(outcome, ToolStepOutcome::Continue { .. });
    assert!(is_accepted, "{field}: {outcome:?}");
}

fn refusal(tool: &mut dyn InteractiveTool, field: &str, value: PanelValue) -> String {
    match tool.on_panel_edit(field, value) {
        ToolStepOutcome::Rejected { reason } => reason,
        other => panic!("{field}: {other:?}"),
    }
}

fn control_ids(tool: &dyn InteractiveTool) -> Vec<String> {
    let panel = tool.panel_spec();
    let controls = panel.sections.iter().flat_map(|section| &section.controls);
    controls.map(|control| control.id().to_owned()).collect()
}

fn committed(part: &mut Fixture, kind: Kind, tool: &dyn InteractiveTool) {
    let values = tool.commit_values();
    let values: Vec<_> = values
        .iter()
        .map(|(id, v)| (id.as_str(), v.clone()))
        .collect();
    part.panel(kind, &values);
}

#[test]
fn a_fillet_has_a_radius_at_each_position_in_the_sequence_of_the_edge() {
    let mut part = box_part();
    let edge = long_edge(&mut part);
    let radii = rows(&[["0", "1 mm"], ["1", "2 mm"], ["0.25", "3 mm"]]);
    let values = [
        ("edges", selected([&edge])),
        ("type", chosen("Variable")),
        ("positions", radii),
    ];
    part.panel(Kind::Fillet, &values);
    let PartFeatureDefinition::Fillet(made) = part.last() else {
        panic!("{:?}", part.last());
    };
    let points = made.recipe().options.variable_points;
    let positions: Vec<_> = points.iter().map(|point| point.position).collect();
    assert_eq!(positions, [0.0, 0.25, 1.0]);
    let shown = super::panel_edit::shown_values(&part.doc, last_id(&part))
        .unwrap()
        .1;
    let radii = rows(&[["0", "1 mm"], ["0.25", "3 mm"], ["1", "2 mm"]]);
    assert_eq!(
        shown.get("positions"),
        Some(&radii),
        "the unit is that of the part"
    );
}

fn last_id(part: &Fixture) -> crate::feature::FeatureId {
    part.doc.features().features().last().unwrap().id()
}

#[test]
fn a_fillet_needs_a_radius_at_both_ends_of_the_edge() {
    let mut part = box_part();
    let edge = long_edge(&mut part);
    let values = [
        ("edges", selected([&edge])),
        ("type", chosen("Variable")),
        ("positions", rows(&[["0", "1 mm"], ["0.5", "2 mm"]])),
    ];
    part.assert_panel_refused(Kind::Fillet, &values, "position 1");
}

#[test]
fn the_fillet_table_adds_changes_and_removes_a_position() {
    let mut tool = tool(Kind::Fillet);
    assert!(!control_ids(&*tool).contains(&"positions".to_owned()));
    accept(&mut *tool, "type", chosen("Variable"));
    let shown = control_ids(&*tool);
    assert!(shown.contains(&"positions".to_owned()), "{shown:?}");
    assert!(!shown.contains(&"radius".to_owned()), "{shown:?}");
    accept(&mut *tool, "positions/add", ON);
    accept(&mut *tool, "positions/2/1", PanelValue::Text("4 mm".into()));
    let made = rows(&[["0", "2 mm"], ["1", "2 mm"], ["0.5", "4 mm"]]);
    assert_eq!(tool.commit_values()["positions"], made);
    let panel = tool.panel_spec();
    let mut controls = panel.sections.iter().flat_map(|section| &section.controls);
    let is_range = |control: &&PanelControlSpec| control.id() == "positions/range";
    let PanelControlSpec::Note { text, .. } = controls.find(is_range).unwrap() else {
        panic!("the range is a note");
    };
    assert_eq!(text, "Radius from 2 mm to 4 mm");
    accept(&mut *tool, "positions/2", chosen("Remove"));
    let wrong = refusal(&mut *tool, "positions/0/1", PanelValue::Text("0 mm".into()));
    assert!(wrong.contains("positions/0/1"), "{wrong}");
    assert!(!tool.panel_spec().is_valid());
    refusal(&mut *tool, "positions/7", chosen("Remove"));
}

#[test]
fn the_edges_that_continue_smoothly_follow_the_toggle() {
    let mut part = box_part();
    let edge = long_edge(&mut part);
    part.panel(Kind::Fillet, &[("edges", selected([&edge]))]);
    // The arc of the fillet joins two straight edges of the top face.
    let arc = part.edges().into_iter().find(|(_, middle)| {
        let is_off_the_box = |x: f64| x.fract() != 0.0 && x.fract() != 0.5;
        middle[2] == 2.0 && is_off_the_box(middle[0]) && is_off_the_box(middle[1])
    });
    let (arc, _) = arc.expect("the fillet has an arc in the top face");
    for (chain, count) in [(true, 3), (false, 1)] {
        let args = json!({ "edgeRefs": [&arc], "distance": "0.1 mm", "tangentPropagation": chain });
        let mut copy = part.clone_of();
        let made = super::chamfer::wire_add(&mut copy.doc, &mut copy.eval, &args).unwrap();
        let PartFeatureDefinition::Chamfer(made) = made.1 else {
            panic!("{:?}", made.1);
        };
        let recipe = made.recipe();
        assert_eq!(recipe.edges.len(), count);
        assert_eq!(recipe.options.automatic_edge_chain, chain);
    }
}

#[test]
fn the_driven_dimension_of_a_partial_chamfer_is_the_rest_of_the_edge() {
    let cases = [
        (
            "To End",
            [("partial_start", "5 mm"), ("partial_length", "6 mm")],
        ),
        (
            "Chamfer",
            [("partial_start", "5 mm"), ("partial_end", "9 mm")],
        ),
        (
            "To Start",
            [("partial_length", "6 mm"), ("partial_end", "9 mm")],
        ),
    ];
    for (driven, sizes) in cases {
        let mut part = box_part();
        let mut values = vec![
            ("edges", selected([&long_edge(&mut part)])),
            ("partial", ON),
            ("partial_driven", chosen(driven)),
        ];
        values.extend(sizes.map(|(id, size)| (id, typed(size))));
        part.panel(Kind::Chamfer, &values);
        // An equal chamfer of 2 mm removes 0.02 cm2 along 0.6 cm.
        part.assert_volume(2.0 - 0.02 * 0.6);
    }
}

#[test]
fn a_partial_chamfer_can_go_to_the_end_of_the_edge() {
    let mut part = box_part();
    let values = [
        ("edges", selected([&long_edge(&mut part)])),
        ("partial", ON),
        ("partial_start", typed("7 mm")),
        ("partial_length", typed("13 mm")),
    ];
    part.panel(Kind::Chamfer, &values);
    part.assert_volume(2.0 - 0.02 * 1.3);
}

#[test]
fn the_swap_button_exchanges_the_two_distances() {
    let mut tool = tool(Kind::Chamfer);
    assert!(!control_ids(&*tool).contains(&"swap".to_owned()));
    accept(&mut *tool, "mode", chosen("TwoDistances"));
    assert!(control_ids(&*tool).contains(&"swap".to_owned()));
    accept(&mut *tool, "distance", typed("5 mm"));
    accept(&mut *tool, "swap", ON);
    let values = tool.commit_values();
    assert_eq!(values["distance"], typed("2 mm"));
    assert_eq!(values["distance2"], typed("5 mm"));
    assert!(!values.contains_key("swap"));
}

/// The removed volume of rounds with these radii in cm, on edges with a length of 2 cm.
fn rounds(radii: [f64; 2]) -> f64 {
    let squares: f64 = radii.iter().map(|radius| radius * radius).sum();
    2.0 * (1.0 - std::f64::consts::FRAC_PI_4) * squares
}

#[test]
fn a_fillet_with_one_edge_set_has_no_list() {
    let mut tool = tool(Kind::Fillet);
    let has_list = |tool: &dyn InteractiveTool| control_ids(tool).contains(&"sets".to_owned());
    assert!(!has_list(&*tool));
    accept(&mut *tool, "sets/add", ON);
    assert!(has_list(&*tool));
}

fn fillet_of_two_sets(part: &mut Fixture) {
    let [first, second] = [[1.0, 0.0, 1.0], [2.0, 1.0, 1.0]].map(|at| part.edge(at));
    let mut tool = tool(Kind::Fillet);
    accept(&mut *tool, "edges", selected([&format!("edge:{first}")]));
    accept(&mut *tool, "radius", typed("1 mm"));
    accept(&mut *tool, "sets/add", ON);
    accept(&mut *tool, "edges", selected([&format!("edge:{second}")]));
    accept(&mut *tool, "radius", typed("3 mm"));
    committed(part, Kind::Fillet, &*tool);
}

#[test]
fn each_edge_set_of_a_fillet_has_a_radius_in_the_panel() {
    let mut part = box_part();
    fillet_of_two_sets(&mut part);
    part.assert_volume(2.0 - rounds([0.1, 0.3]));
    assert_eq!(part.shown("radius"), typed("1 mm"));
    let PanelValue::Text(sets) = part.shown("sets") else {
        panic!("the panel has the edge sets");
    };
    assert!(sets.contains("1 mm") && sets.contains("3 mm"), "{sets}");
    // The fields show the first set, thus only its radius changes.
    let id = last_id(&part);
    let edited = [("radius".to_owned(), typed("2 mm"))].into();
    let (doc, eval) = (&mut part.doc, &mut part.eval);
    let changed = super::PartFeatureSlice::edit_from_panel(doc, eval, id, &edited);
    assert_eq!(changed, Ok(true));
    part.assert_volume(2.0 - rounds([0.2, 0.3]));
}

#[test]
fn an_edge_set_needs_edges_and_the_constant_type() {
    let mut part = box_part();
    let mut tool = tool(Kind::Fillet);
    accept(&mut *tool, "edges", selected([&long_edge(&mut part)]));
    accept(&mut *tool, "sets/add", ON);
    let mut values: Vec<_> = tool.commit_values().into_iter().collect();
    values.push(("type".into(), chosen("Variable")));
    let refused = |part: &mut Fixture, values: &[(String, PanelValue)], reason: &str| {
        let values: Vec<_> = values
            .iter()
            .map(|(id, v)| (id.as_str(), v.clone()))
            .collect();
        part.assert_panel_refused(Kind::Fillet, &values, reason);
    };
    refused(&mut part, &values, "Constant for more than one edge set");
    values.pop();
    refused(&mut part, &values, "edges");
}

/// The API reads and changes the radius of each set.
#[test]
fn the_scalars_of_a_fillet_have_each_edge_set() {
    let mut part = box_part();
    fillet_of_two_sets(&mut part);
    let second = json!({ "scalars": [{ "index": 1, "value": "0.2" }] });
    let detail = part.edit_last(second).unwrap();
    assert_eq!(detail["scalars"][1]["label"], "Radius 2", "{detail}");
    assert_eq!(detail["scalars"][1]["value"], 0.2, "{detail}");
    part.assert_volume(2.0 - rounds([0.1, 0.2]));
    let absent = json!({ "scalars": [{ "index": 2, "value": "0.2" }] });
    assert!(part.edit_last(absent).is_err());
}

#[test]
fn the_moves_of_a_body_occur_in_sequence() {
    let mut part = box_part();
    let mut tool = tool(Kind::MoveBody);
    accept(&mut *tool, "bodies", selected(["body/0"]));
    accept(&mut *tool, "dx", typed("20 mm"));
    accept(&mut *tool, "moves/add", ON);
    accept(&mut *tool, "mode", chosen("RotateAboutLine"));
    accept(&mut *tool, "axis", selected(["origin/axis/z"]));
    accept(&mut *tool, "reverse", ON);
    assert!(!control_ids(&*tool).contains(&"dx".to_owned()));
    committed(&mut part, Kind::MoveBody, &*tool);
    // The box is in x 3..4 and y 0..1 after the first move; the turn of -90 deg gives y -4..-3.
    part.face([0.5, -4.0, 1.0], [0.0, -1.0, 0.0]);
    let shown = super::panel_edit::shown_values(&part.doc, last_id(&part))
        .unwrap()
        .1;
    let Some(PanelValue::Text(moves)) = shown.get("moves") else {
        panic!("{shown:?}");
    };
    assert!(moves.contains("20 mm") && !moves.contains(" cm"), "{moves}");
}

#[test]
fn the_move_list_shows_a_step_and_removes_one() {
    let mut tool = tool(Kind::MoveBody);
    accept(&mut *tool, "dx", typed("20 mm"));
    accept(&mut *tool, "moves/add", ON);
    accept(&mut *tool, "dy", typed("7 mm"));
    accept(&mut *tool, "moves/0", chosen("Edit"));
    let values = tool.commit_values();
    assert_eq!(values.get("dx"), Some(&typed("20 mm")));
    assert_eq!(values.get("dy"), None);
    accept(&mut *tool, "moves/0", chosen("Remove"));
    assert_eq!(tool.commit_values().get("dy"), Some(&typed("7 mm")));
    let last = refusal(&mut *tool, "moves/0", chosen("Remove"));
    assert!(last.contains("one row must stay"), "{last}");
    let panel = tool.panel_spec();
    let mut controls = panel.sections.iter().flat_map(|section| &section.controls);
    let is_list = |control: &&PanelControlSpec| control.id() == "moves";
    let PanelControlSpec::Table { rows, .. } = controls.find(is_list).unwrap() else {
        panic!("the moves have a table");
    };
    assert_eq!(rows.len(), 1);
}

#[test]
fn partial_chamfer_driven_dimension_roundtrips_through_panel_edit() {
    let mut part = fixture();
    part.add_box();
    let edge = format!("edge:{}", part.edge([1.0, 0.0, 1.0]));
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
    let id = last_id(&part);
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
fn a_single_edge_chain_takes_only_the_selected_edges() {
    let mut part = box_part();
    let corner = long_edge(&mut part);
    part.panel(
        Kind::Fillet,
        &[("edges", selected([&corner])), ("radius", typed("2 mm"))],
    );
    let ends = part.edges();
    // The edge that the round makes shorter, thus the one that continues in its arc.
    let top =
        |at: &[f64; 3]| (at[2] - 2.0).abs() < 1e-9 && (0.05..0.2).contains(&(at[1] - 0.5).abs());
    let (straight, _) = ends.into_iter().find(|(_, at)| top(at)).unwrap();
    let before = part.clone_of();
    let edges_of = |chain: &str| {
        let mut part = before.clone_of();
        let values = [
            ("edges", selected([&straight])),
            ("distance", typed("1 mm")),
            ("edge_chain", chosen(chain)),
        ];
        part.panel(Kind::Chamfer, &values);
        let PartFeatureDefinition::Chamfer(chamfer) = part.last() else {
            panic!("{:?}", part.last());
        };
        chamfer.recipe().edges.len()
    };
    assert_eq!(edges_of("Single"), 1);
    assert_eq!(edges_of("Tangent"), 3);
}

/// Three chamfers of 1 mm at one corner of the box: the flat corner takes away more than the
/// point where the three planes meet.
#[test]
fn a_corner_of_three_chamfers_has_a_setback_and_refuses_to_be_without_it() {
    let mut part = box_part();
    let at = |middle: &[f64; 3]| {
        let own = |axis: usize, end: f64| (middle[axis] - end).abs() < 1e-9;
        [own(0, 2.0), own(1, 1.0), own(2, 2.0)]
            .iter()
            .filter(|it| **it)
            .count()
            == 2
    };
    let edges = part.edges();
    let edges: Vec<_> = edges.into_iter().filter(|(_, middle)| at(middle)).collect();
    let [first, second, third] = &edges[..] else {
        panic!("{edges:?}");
    };
    let mut values = vec![
        ("edges", selected([&first.0, &second.0, &third.0])),
        ("distance", typed("1 mm")),
        ("setback", chosen("No Setback")),
    ];
    part.assert_panel_refused(Kind::Chamfer, &values, "setbackSecond");
    values.pop();
    part.panel(Kind::Chamfer, &values);
    let distance = 0.1_f64;
    // The bevels alone, less the volume that they have in common.
    let sharp = distance.powi(2) / 2.0 * 4.0 - distance.powi(3) * (1.0 - 1.0 / 4.0);
    // The pyramid between the three planes and the flat corner.
    let setback = distance.powi(3) / 12.0;
    part.assert_volume(2.0 - sharp - setback);

    // A file from before the refusal can have the option. It opens and keeps its body.
    let feature = part.doc.features().features().last().unwrap();
    let (id, PartFeatureDefinition::Chamfer(made)) = (feature.id(), feature.definition()) else {
        panic!("{:?}", feature.definition());
    };
    let mut recipe = made.recipe();
    recipe.version = 2;
    recipe.options.setback_second = true;
    let text = serde_json::to_string(&recipe).unwrap();
    let recipe = serde_json::from_str(&text).unwrap();
    let old = crate::feature::chamfer::ChamferDefinition::from_recipe(&recipe).unwrap();
    let old = PartFeatureDefinition::Chamfer(Box::new(old));
    part.doc.replace_feature(id, old).unwrap();
    part.assert_volume(2.0 - sharp - setback);
}

#[test]
fn chamfer_panel_retains_edge_chain_and_setback_choices() {
    let mut part = box_part();
    let values = [
        ("edges", selected([&long_edge(&mut part)])),
        ("distance", typed("1 mm")),
        ("edge_chain", chosen("Single")),
        ("setback", chosen("No Setback")),
    ];
    part.panel(Kind::Chamfer, &values);
    let feature = part.doc.features().features().last().expect("Chamfer");
    let PartFeatureDefinition::Chamfer(chamfer) = feature.definition() else {
        panic!("expected Chamfer feature");
    };
    let recipe = chamfer.recipe();
    assert!(recipe.options.edge_chain_second);
    assert!(recipe.options.setback_second);
    let hydrated = super::PartFeatureSlice::edit_tool(
        &part.doc,
        oblikovati_foundation::FeatureId::new(feature.id().0).expect("feature id"),
    )
    .expect("hydrate Chamfer");
    let spec = hydrated.panel_spec();
    let controls: Vec<_> = spec.sections.iter().flat_map(|s| &s.controls).collect();
    assert!(controls.iter().any(|c| c.id() == "edge_chain"));
    assert!(controls.iter().any(|c| c.id() == "setback"));
}
