// SPDX-License-Identifier: GPL-2.0-only
//! A session of each 3D sketch command: points, values, keywords, and panel edits (#4308).

use super::sketch3d_slice::{Sketch3DCommandKind as Kind, Sketch3DCommandSlice};
use oblikovati_command_core::{
    CommandCoord, CommandToken, InteractiveTool, PanelValue, ToolLaunchMode, ToolPick,
    ToolStepOutcome,
};

fn tool(kind: Kind) -> Box<dyn InteractiveTool> {
    Sketch3DCommandSlice::new_tool(kind, ToolLaunchMode::Create)
}

fn coord([x, y, z]: [f64; 3], relative: bool) -> CommandToken {
    CommandToken::Coord(CommandCoord {
        x,
        y,
        z,
        has_z: true,
        relative,
    })
}

fn keyword(tool: &mut dyn InteractiveTool, word: &str) -> ToolStepOutcome {
    tool.on_command_token(&CommandToken::Keyword(word.into()))
}

fn committed(outcome: &ToolStepOutcome) -> bool {
    matches!(outcome, ToolStepOutcome::Committed { .. })
}

fn refusal(outcome: ToolStepOutcome) -> String {
    match outcome {
        ToolStepOutcome::Rejected { reason } => reason,
        other => panic!("{other:?}: expected a refusal"),
    }
}

fn message(outcome: ToolStepOutcome) -> Option<String> {
    match outcome {
        ToolStepOutcome::Continue { message, .. } => message,
        other => panic!("{other:?}: expected an active tool"),
    }
}

fn text(value: &str) -> PanelValue {
    PanelValue::Text(value.into())
}

#[test]
fn a_line_ends_at_its_second_point() {
    let mut line = tool(Kind::Line);
    assert_eq!(
        (line.command_id(), line.launch_mode()),
        ("Sketch3D.Line", ToolLaunchMode::Create)
    );
    let first = line.on_command_token(&coord([1., 2., 3.], false));
    assert_eq!(message(first).as_deref(), Some("Recorded point 1"));
    assert!(committed(
        &line.on_command_token(&coord([4., 0., -1.], true))
    ));
    assert_eq!(line.commit_values()["points"], text("1,2,3;5,2,2"));
}

#[test]
fn a_circle_needs_a_center_and_a_radius_in_either_order() {
    let mut circle = tool(Kind::Circle);
    assert!(refusal(circle.on_enter()).contains("expected >= 1 3D point(s), got 0"));
    message(circle.on_viewport_pick(ToolPick::Point2D([1., 2.])));
    assert!(refusal(circle.on_enter()).contains("missing radius"));
    for wrong in [0., -1., f64::NAN] {
        let reason = refusal(circle.on_command_token(&CommandToken::Value(wrong)));
        assert!(
            reason.contains("expected finite positive number"),
            "{reason}"
        );
    }
    assert!(committed(
        &circle.on_command_token(&CommandToken::Value(2.5))
    ));
    let values = circle.commit_values();
    assert_eq!(values["points"], text("1,2,0"));
    assert_eq!(values["radius"], PanelValue::Expression("2.5 cm".into()));

    let mut circle = tool(Kind::Circle);
    message(circle.on_command_token(&CommandToken::Value(2.)));
    message(circle.on_viewport_pick(ToolPick::Point3D([0.; 3])));
    assert!(committed(&circle.on_enter()));
}

#[test]
fn a_spline_ends_with_done_and_keeps_its_options() {
    let mut spline = tool(Kind::Spline);
    for at in [[0.; 3], [1., 0., 0.]] {
        message(spline.on_viewport_pick(ToolPick::Point3D(at)));
    }
    assert!(refusal(keyword(&mut *spline, "done")).contains(">= 3 3D point(s), got 2"));
    message(spline.on_viewport_pick(ToolPick::Point3D([1., 1., 1.])));
    let said = message(keyword(&mut *spline, "closed"));
    assert_eq!(said.as_deref(), Some("Closed = true"));
    let said = message(keyword(&mut *spline, "Construction"));
    assert_eq!(said.as_deref(), Some("Construction = true"));
    message(keyword(&mut *spline, "yz"));
    assert!(refusal(keyword(&mut *spline, "sideways")).contains("\"sideways\""));
    assert!(committed(&keyword(&mut *spline, "Done")));
    let values = spline.commit_values();
    assert_eq!(values["closed"], PanelValue::Toggle(true));
    assert_eq!(values["construction"], PanelValue::Toggle(true));
    assert_eq!(values["plane"], PanelValue::Choice("YZ".into()));
}

#[test]
fn panel_edits_go_to_the_committed_values() {
    let mut circle = tool(Kind::Circle);
    let edits = [
        ("points", text("0,0,1; 2,3,4 ;; 7,8; a,b,c")),
        ("radius", text(" d0 / 2 ")),
        ("plane", PanelValue::Choice("XZ".into())),
        ("construction", PanelValue::Toggle(true)),
        ("closed", PanelValue::Toggle(true)),
        ("triad_delta", text("1, 0, -2")),
    ];
    for (field, value) in edits {
        assert!(
            message(circle.on_panel_edit(field, value)).is_some(),
            "{field}"
        );
    }
    assert_eq!(message(circle.on_panel_edit("color", text("red"))), None);
    assert!(refusal(circle.on_panel_edit("radius", text(" "))).contains("empty radius"));
    let values = circle.commit_values();
    // An entry that is not three numbers is left out.
    assert_eq!(values["points"], text("0,0,1;2,3,4"));
    assert_eq!(values["radius"], PanelValue::Expression("d0 / 2".into()));
    assert_eq!(values["plane"], PanelValue::Choice("XZ".into()));
    assert_eq!(values["triad_delta"], text("1,0,-2"));
    message(circle.on_panel_edit("points", PanelValue::Selection(Vec::new())));
    message(circle.on_panel_edit("triad_delta", text("nothing")));
    let values = circle.commit_values();
    assert_eq!(values["points"], text(""));
    assert!(!values.contains_key("triad_delta"));
}

#[test]
fn a_command_that_picks_model_geometry_sends_the_user_to_its_panel() {
    for kind in [
        Kind::Bend,
        Kind::HelicalCurve,
        Kind::SilhouetteCurve,
        Kind::Transform,
        Kind::Mirror,
    ] {
        let mut tool = tool(kind);
        assert!(tool.options().is_empty());
        let pick = ToolPick::Entity {
            id: "7".into(),
            role: "curve".into(),
        };
        assert_eq!(message(tool.on_viewport_pick(pick)), None);
        let reason = refusal(tool.on_enter());
        assert!(reason.contains("panel for interactive picks"), "{reason}");
    }
}

#[test]
fn mirror_is_a_pattern_command_with_the_method_of_transform() {
    use oblikovati_command_core::{CommandCatalog, CommandSlice};
    let mut catalog = CommandCatalog::default();
    Sketch3DCommandSlice::register_slices(&mut catalog).expect("slices");
    let mirror = catalog.resolve_id_or_alias("MIRROR3D").expect("Mirror");
    assert_eq!(
        (mirror.id.as_str(), mirror.category.as_str()),
        ("Sketch3D.Mirror", "Pattern")
    );
    let method = |kind| {
        let endpoints = Sketch3DCommandSlice::of(kind).wire_handler().into_option();
        endpoints.expect("a method")[0].method
    };
    assert_eq!(method(Kind::Mirror), method(Kind::Transform));
}

#[test]
fn escape_cancels_and_each_drawing_command_offers_done() {
    for kind in [
        Kind::Point,
        Kind::Arc,
        Kind::Circle,
        Kind::ControlPointSpline,
    ] {
        let mut tool = tool(kind);
        assert_eq!(tool.options()[0], "Done");
        assert_eq!(tool.panel_spec().command_id, tool.command_id());
        assert!(!tool.prompt().is_empty());
        let end = tool.on_escape();
        assert!(
            matches!(end, ToolStepOutcome::Cancelled { message } if message.starts_with("Cancelled 3D"))
        );
    }
}

#[test]
fn register_bindings_binds_shift_x_to_sketch3d_trim() {
    let mut router = oblikovati_command_core::KeyboardRouter::default();
    crate::slices::sketch3d_slice::Sketch3DCommandSlice::register_bindings(&mut router)
        .expect("register 3D sketch bindings");
    assert_eq!(
        router.effective_chord("Sketch3D.Trim"),
        oblikovati_command_core::ShortcutChord::parse("Shift+X").ok()
    );
}

#[test]
fn the_guide_keys_belong_to_the_active_line_command() {
    use oblikovati_command_core::{BindingScope, KeyboardRouter, ShortcutChord};
    let mut router = KeyboardRouter::default();
    Sketch3DCommandSlice::register_bindings(&mut router).unwrap();
    for (id, chord) in [
        ("Sketch3D.SwitchPlane", "Shift+Space"),
        ("Sketch3D.OrthoMode", "Ctrl+R"),
    ] {
        assert_eq!(router.effective_chord(id), ShortcutChord::parse(chord).ok());
        let operations = router.search_operations("");
        let operation = operations.into_iter().find(|it| it.operation_id == id);
        let scope = operation.map(|it| &it.scope);
        assert_eq!(
            scope,
            Some(&BindingScope::ActiveTool("Sketch3D.Line".into()))
        );
    }
}
