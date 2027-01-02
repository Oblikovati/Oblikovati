// SPDX-License-Identifier: GPL-2.0-only

use super::*;

fn switch(name: &str, is_on: bool) -> Captured {
    Captured::Switch {
        name: name.into(),
        is_on,
    }
}

fn field(name: &str, value: f64) -> Captured {
    Captured::Number {
        name: name.into(),
        value,
    }
}

fn button(name: &str, is_enabled: bool) -> Captured {
    Captured::Control {
        name: name.into(),
        is_enabled,
    }
}

fn list(name: &str, options: &[&str], default: Option<&str>) -> Captured {
    Captured::Choice {
        name: name.into(),
        options: options.iter().map(|text| (*text).into()).collect(),
        default: default.map(Into::into),
        is_enabled: true,
    }
}

#[test]
fn the_captured_mesh_hole_fill_panel_is_read() {
    let text = "Title: Mesh Hole Fill Control.\n- Quality: Faired\n- Maximum Hole Size 150\n- Buttons: Reset, Fill All\n- Prompt: Pick a mesh.";
    let expected = [
        Captured::Text("Mesh Hole Fill Control".into()),
        list("Quality", &["Faired"], Some("Faired")),
        field("Maximum Hole Size", 150.0),
        button("Reset", true),
        Captured::Accept("Fill All".into()),
        Captured::Text("Pick a mesh".into()),
    ];
    assert_eq!(read_panel(text), expected);
}

#[test]
fn a_group_gives_its_controls() {
    let read = read_line("- Preserve Features: on; Radius 5.0000; Fix Boundaries: on");
    let expected = [
        switch("Preserve Features", true),
        field("Radius", 5.0),
        switch("Fix Boundaries", true),
    ];
    assert_eq!(read, expected);
    let read = read_line("- Flow Control: Modify Range off");
    assert_eq!(read, [switch("Modify Range", false)]);
    let read = read_line("- Short Edges on, 0.1000 mm; Tiny Spans off");
    let expected = [
        switch("Short Edges", true),
        field("Short Edges", 0.1),
        switch("Tiny Spans", false),
    ];
    assert_eq!(read, expected);
}

#[test]
fn each_form_of_a_list_gives_its_default() {
    let wanted = |default| [list("Type", &["Solid", "Shell"], Some(default))];
    assert_eq!(
        read_line("- Type: Solid / Shell (default Shell)"),
        wanted("Shell")
    );
    assert_eq!(
        read_line("- Type: Solid (default) or Shell"),
        wanted("Solid")
    );
    assert_eq!(
        read_line("- Type: Solid or Shell (default)"),
        wanted("Shell")
    );
}

#[test]
fn a_greyed_button_is_not_enabled() {
    let read = read_line("- Buttons: Reset, Unpick (greyed), Next");
    let expected = [
        button("Reset", true),
        button("Unpick", false),
        button("Next", true),
    ];
    assert_eq!(read, expected);
}

#[test]
fn a_vector_has_one_field_for_each_axis() {
    let read =
        read_line("- Eye x/y/z and Up x/y/z (mm), showing the current camera (default 1, 2)");
    let names = ["Eye X", "Eye Y", "Eye Z", "Up X", "Up Y", "Up Z"];
    assert_eq!(read, names.map(|name| button(name, true)));
}

#[test]
fn a_sentence_without_a_control_is_not_lost() {
    let text = "- A view-point manipulator appears at the cursor";
    assert!(matches!(read_line(text)[..], [Captured::Unread(_)]));
    let text = "- A view-point manipulator appears at the origin";
    assert_eq!(read_line(text), [Captured::OriginHandle]);
    assert_eq!(read_line("- Note: the panel can move."), []);
}

fn node(name: &str, value: &str, checked: bool) -> A11yNode {
    let role = if value.is_empty() {
        "check box"
    } else {
        "text"
    };
    let json = serde_json::json!({
        "name": name, "role": role, "value": value, "checked": checked
    });
    serde_json::from_value(json).expect("a node")
}

#[test]
fn undo_of_a_panel_is_not_the_one_of_the_toolbar() {
    let toolbar = [node("Undo", "", false)];
    assert!(named(&toolbar, "Undo").is_none());
    let both = [node("Undo", "", false), node("Undo", "", true)];
    assert!(named(&both, "Undo").unwrap().checked);
}

#[test]
fn a_name_can_have_parentheses_before_its_state() {
    let read = read_panel("- Set Local Axis of From (object) on; Trim (Surface) off");
    let named = |name| switch(name, name == "Set Local Axis of From (object)");
    assert_eq!(
        read,
        [
            named("Set Local Axis of From (object)"),
            named("Trim (Surface)")
        ]
    );
}

#[test]
fn a_wrong_or_absent_control_is_a_difference() {
    let shown = [node("Radius", "5 mm", false), node("Trim", "", true)];
    let is_same = |item: &Captured| fixed_difference(&shown, item).is_none();
    assert!(is_same(&field("Radius", 5.0)) && is_same(&switch("Trim", true)));
    assert!(!is_same(&field("Radius", 6.0)));
    assert!(!is_same(&switch("Trim", false)));
    assert!(!is_same(&switch("Absent", false)));
}

#[test]
fn the_caption_of_a_field_is_not_the_field() {
    let shown = [
        node("Distance", "", false),
        node("Distance", "10 mm", false),
    ];
    assert_eq!(fixed_difference(&shown, &field("Distance", 10.0)), None);
}

/// The check tried to open a list that the scenario tells to be disabled (#4405).
#[test]
fn an_option_with_a_number_belongs_to_its_list() {
    let read = read_line("- Approximation: Degree 2 (dropdown)");
    assert_eq!(
        read,
        [list("Approximation", &["Degree 2"], Some("Degree 2"))]
    );
    assert_ne!(
        read_line("- Approximation: Degree 2"),
        read,
        "a field Degree"
    );
}

#[test]
fn a_disabled_list_must_be_disabled_in_the_window() {
    let read = read_line("- Principal Plane: XY, YZ or XZ (disabled unless Axis is chosen)");
    let expected = Captured::Choice {
        name: "Principal Plane".into(),
        options: ["XY", "YZ", "XZ"].map(Into::into).into(),
        default: None,
        is_enabled: false,
    };
    assert_eq!(read, std::slice::from_ref(&expected));
    let mut shown = [node("Principal Plane", "XY", false)];
    assert!(fixed_difference(&shown, &expected).is_some());
    shown[0].enabled = false;
    assert_eq!(fixed_difference(&shown, &expected), None);
}

#[test]
fn a_length_in_another_unit_is_the_same_length() {
    let shown = [node("Distance", "1 cm", false)];
    assert_eq!(fixed_difference(&shown, &field("Distance", 10.0)), None);
    assert!(fixed_difference(&shown, &field("Distance", 1.0)).is_some());
}

#[test]
fn a_pair_of_controls_and_a_list_of_buttons_are_read_one_by_one() {
    let read = read_line("- Positive Distance and Negative Distance (disabled)");
    let expected = [
        button("Positive Distance", false),
        button("Negative Distance", false),
    ];
    assert_eq!(read, expected);
    let read = read_line("- Vector Options: X or Y (default); buttons Refresh, Retain");
    let expected = [
        list("Vector Options", &["X", "Y"], Some("Y")),
        button("Refresh", true),
        button("Retain", true),
    ];
    assert_eq!(read, expected);
}

/// "create new" is not a button, but the list was read as if it was one (#4405).
#[test]
fn the_words_of_the_apply_button_are_one_button() {
    let read = read_line("- Actions: OK, Apply and create new, Unpick (greyed) and Reset");
    let expected = [
        Captured::Accept("OK".into()),
        Captured::Accept("Apply".into()),
        button("Unpick", false),
        button("Reset", true),
    ];
    assert_eq!(read, expected);
}

/// The check demanded an enabled OK while the panel had no selection (#4405).
#[test]
fn ok_follows_the_required_selection() {
    let ok = control("OK");
    let mut shown = [node("OK", "", false), node("Curves", "0 (min 1)", false)];
    assert!(fixed_difference(&shown, &ok).is_some());
    shown[0].enabled = false;
    assert_eq!(fixed_difference(&shown, &ok), None);
    shown[1].value = "1 (min 1)".into();
    assert!(fixed_difference(&shown, &ok).is_some());
    shown[0].enabled = true;
    assert_eq!(fixed_difference(&shown, &ok), None);
    assert_eq!(control("OK (greyed)"), button("OK", false));
}

/// The state of a value was not read, thus an enabled field passed (#4405).
#[test]
fn a_disabled_value_has_its_value_and_its_state() {
    let read = read_line("- Modify Range: on; Start 0.0000 and End 1.0000 (disabled until edited)");
    let expected = [
        switch("Modify Range", true),
        field("Start", 0.0),
        field("End", 1.0),
        button("Start", false),
        button("End", false),
    ];
    assert_eq!(read, expected);
    let read = read_line(
        "- Control Options: Chain Select off; Connect off (disabled); G0/G1/G2 choices (disabled)",
    );
    let expected = [
        switch("Chain Select", false),
        switch("Connect", false),
        button("Connect", false),
        button("G0", false),
        button("G1", false),
        button("G2", false),
    ];
    assert_eq!(read, expected);
}

#[test]
fn a_slider_belongs_to_the_number_before_it() {
    let slider = |name: &str, value: f64| Captured::Slider {
        name: name.into(),
        value,
    };
    let read = read_panel("- Sphere Radius 100.0000\n- Radius 1.0000\n- Each value has a slider");
    let expected = [
        field("Sphere Radius", 100.0),
        field("Radius", 1.0),
        slider("Sphere Radius", 100.0),
        slider("Radius", 1.0),
    ];
    assert_eq!(read, expected);
    let read = read_panel("- Tolerance 0.01, with a slider and a second greyed Tolerance field");
    let second = Captured::Second("Tolerance".into());
    let expected = [slider("Tolerance", 0.01), second, field("Tolerance", 0.01)];
    assert_eq!(read, expected);
}

/// The end of this window was not visible in an earlier capture, and the line that tells it is stale.
#[test]
fn the_captured_subdiv_check_panel_is_read() {
    let text = "- Edges: Short Edges off; Short Edges Tolerance 10.0000 mm (greyed)\n\
        - Button: Reset\n\
        - The form continues below the visible area and could not be scrolled in this capture.\n";
    let expected = [
        switch("Short Edges", false),
        field("Short Edges Tolerance", 10.0),
        button("Short Edges Tolerance", false),
        button("Reset", true),
    ];
    assert_eq!(read_panel(text), expected);
}

/// The name of "Curve or Surface Boundary" has a remark, and one line has two sentences.
#[test]
fn the_captured_check_model_panel_is_read() {
    let text = "- Curve or Surface Boundary (check) off; Indistinct Knots off, 1.0E-6\n\
        - The note 'Wait' greys out Visual and Geometric\n\
        - Duplicate Geometry: Within / Copies / Off (default Copies)\n\
        - Use Custom Tolerances off. Tolerances: Max. Gap Distance G0 0.0100 mm; Curvature G2 0.1000";
    let expected = [
        switch("Curve or Surface Boundary", false),
        switch("Indistinct Knots", false),
        field("Indistinct Knots", 1.0e-6),
        Captured::Text("Wait".into()),
        button("Visual", false),
        button("Geometric", false),
        list(
            "Duplicate Geometry",
            &["Within", "Copies", "Off"],
            Some("Copies"),
        ),
        switch("Use Custom Tolerances", false),
        field("Max. Gap Distance G0", 0.01),
        field("Curvature G2", 0.1),
    ];
    assert_eq!(read_panel(text), expected);
}
