// SPDX-License-Identifier: GPL-2.0-only
//! Option-window, tool-palette, and direct-start capture assertions for M49 Wave 10-B.

use super::world::{ActivePanelState, CurvesExtWorld};
use cucumber::{gherkin::Step, then, when};

struct PanelContract {
    tool: &'static str,
    title: Option<&'static str>,
    direct_start: bool,
    prompt: Option<&'static str>,
    tokens: &'static [&'static str],
}

const PANEL_CONTRACTS: &[PanelContract] = &[
    PanelContract {
        tool: "Attach",
        title: Some("Attach Options"),
        direct_start: false,
        prompt: None,
        tokens: &[
            "Type",
            "Position",
            "Blend Bias",
            "Insert Spans",
            "Keep Originals",
            "On",
            "Off",
            "Join (attach) two curves or surfaces together",
        ],
    },
    PanelContract {
        tool: "Blend Curve Add Points",
        title: Some("Blend Curve Add Points"),
        direct_start: false,
        prompt: None,
        tokens: &[
            "Insert blend points inside a blend curve",
            "Add blend points to the end of a blend curve",
            "Remove the picked blend point",
        ],
    },
    PanelContract {
        tool: "Blend Curve Edit",
        title: None,
        direct_start: false,
        prompt: None,
        tokens: &[
            "Blend Curve Edit",
            "Blend Curve Toolbox",
            "icon label: edit",
        ],
    },
    PanelContract {
        tool: "Curve Knot Spacing",
        title: None,
        direct_start: false,
        prompt: None,
        tokens: &[
            "Curve Knot Spacing",
            "Blend Curve Chord",
            "Blend Curve Uniform",
        ],
    },
    PanelContract {
        tool: "Curve Shape Type",
        title: None,
        direct_start: false,
        prompt: None,
        tokens: &[
            "Shape Type",
            "Blend Curve Shape Type Relaxed",
            "Blend Curve Shape Type Tight",
        ],
    },
    PanelContract {
        tool: "Close",
        title: Some("Close Option"),
        direct_start: false,
        prompt: None,
        tokens: &["Preserve Shape: off", "Reset, Cancel, Go"],
    },
    PanelContract {
        tool: "Contour",
        title: Some("Dynamic Section Control"),
        direct_start: false,
        prompt: Some("Select surfaces or meshes to examine."),
        tokens: &[
            "Number of Planes 1",
            "Step Size 10.0000",
            "Persistent Sections off",
            "Visual Clip off",
        ],
    },
    PanelContract {
        tool: "Add Points",
        title: None,
        direct_start: true,
        prompt: None,
        tokens: &[],
    },
    PanelContract {
        tool: "Curve Continuity",
        title: Some("Curve Continuity Options"),
        direct_start: false,
        prompt: None,
        tokens: &[
            "Tangency Scale 10.0000",
            "Curvature Scale 5.0000",
            "Locator Persistence on",
            "Position / Tangent / Curvature",
        ],
    },
    PanelContract {
        tool: "Curve & COS Offset",
        title: Some("Curve & COS Offset Control"),
        direct_start: false,
        prompt: Some("Select curve to offset."),
        tokens: &[
            "Offset Distance 5.0000",
            "Deviation Tolerance 0.1000",
            "Cut Curve Loops off",
            "Reset, Update, Undo All, Next",
        ],
    },
    PanelContract {
        tool: "Curve & COS Trim",
        title: Some("Curve & COS Trim Control"),
        direct_start: false,
        prompt: Some("Select Curve(s) or COS to trim."),
        tokens: &[
            "Curve & COS Trim Control",
            "Trim Type: Geometry (default) or Range",
            "Keep Originals on",
        ],
    },
    PanelContract {
        tool: "Curve Curvature",
        title: Some("Curve Curvature"),
        direct_start: false,
        prompt: None,
        tokens: &[
            "Title: Curve Curvature.",
            "Samples 20",
            "Comb+Outline",
            "Modify Range on",
        ],
    },
    PanelContract {
        tool: "Curve Planarize",
        title: Some("Curve Planarize Options"),
        direct_start: false,
        prompt: None,
        tokens: &[
            "Default Projection Plane: Best (default)",
            "Lock Ends: on",
            "Keep Originals: on",
            "Reset, Cancel, Go",
        ],
    },
    PanelContract {
        tool: "Curve Section",
        title: Some("Curve Section Options"),
        direct_start: false,
        prompt: None,
        tokens: &[
            "Sectioning Mode: Trim (default), Segment or Slice",
            "Sectioning Criterion: Geometry (default), Parameter or Distance",
            "Reset, Cancel, Go",
        ],
    },
    PanelContract {
        tool: "Stretch",
        title: Some("Stretch Curve Options"),
        direct_start: false,
        prompt: None,
        tokens: &[
            "Parameter: Floating or Locked (default)",
            "Reset, Cancel, Go",
        ],
    },
    PanelContract {
        tool: "Curve to Surface",
        title: Some("Curve to Surface Deviation Options"),
        direct_start: false,
        prompt: None,
        tokens: &[
            "Show Min on",
            "Show Mean off",
            "Show Max on",
            "Show Comb on",
        ],
    },
    PanelContract {
        tool: "Detach",
        title: Some("Detach Options"),
        direct_start: false,
        prompt: None,
        tokens: &["Keep Originals: off", "Reset, Cancel, Go"],
    },
    PanelContract {
        tool: "Duplicate Curve",
        title: Some("Duplicate Curve"),
        direct_start: false,
        prompt: Some("Select curve(s) to duplicate."),
        tokens: &["Title: Duplicate Curve.", "Duplicate Type: No rebuild"],
    },
    PanelContract {
        tool: "Fit Curve",
        title: Some("Fit Curve Control"),
        direct_start: false,
        prompt: Some("Select the curve to fit."),
        tokens: &[
            "Title: Fit Curve Control.",
            "Degree 3; Spans 1",
            "Deviation on",
        ],
    },
    PanelContract {
        tool: "Arc",
        title: Some("Arc Options"),
        direct_start: false,
        prompt: None,
        tokens: &[
            "Arc (three point)",
            "Arc (two point)",
            "Arc Tangent to Curve",
            "Concentric Arc",
            "Degree",
            "Spans",
            "Draw a three-point arc",
            "Draw a two-point arc",
        ],
    },
    PanelContract {
        tool: "Break & Join",
        title: Some("Break & Join Options"),
        direct_start: false,
        prompt: None,
        tokens: &["Break Curve at Keypoint", "Join Curves"],
    },
    PanelContract {
        tool: "Circular Arc",
        title: Some("Circle Options for the keypoint circle"),
        direct_start: false,
        prompt: None,
        tokens: &["Segments 1; Degree 6; Spans 1", "Reset, Cancel, Go"],
    },
    PanelContract {
        tool: "Ellipse",
        title: Some("New Ellipse Options"),
        direct_start: false,
        prompt: None,
        tokens: &[
            "Axis Endpoints or Center And End Point (default)",
            "Axis length ratio 0.50000",
            "Sweep 360.00",
        ],
    },
    PanelContract {
        tool: "Line-arc",
        title: None,
        direct_start: false,
        prompt: None,
        tokens: &[
            "Toolbox entry: Line-arc. No option window.",
            "Keypoint Curve Toolbox",
        ],
    },
    PanelContract {
        tool: "Line Tangent",
        title: Some("Line Perpendicular Options"),
        direct_start: false,
        prompt: None,
        tokens: &[
            "Line Tangent & Perp",
            "Line Perpendicular Options",
            "Degree 1",
            "Reset, Cancel, Go",
        ],
    },
    PanelContract {
        tool: "Lines",
        title: Some("Lines Options"),
        direct_start: false,
        prompt: None,
        tokens: &[
            "Line",
            "Polyline",
            "Parallel Line",
            "Line at Angle",
            "Degree",
            "Draw a single line",
            "Draw a series of connected lines (polyline)",
            "Draw a line parallel to a curve",
        ],
    },
    PanelContract {
        tool: "New Sketch Curve",
        title: Some("New Sketch Curve Options"),
        direct_start: false,
        prompt: None,
        tokens: &[
            "Curve Degree: 1, 2, 3 (default), 5 or 7",
            "Tolerance 1.0000; Maximum Spans 2",
            "Pivot Position:",
        ],
    },
    PanelContract {
        tool: "Circle",
        title: Some("Circle Options"),
        direct_start: false,
        prompt: None,
        tokens: &[
            "Periodic Circle: on",
            "Degree 5; Spans 12",
            "Reset, Cancel, Go",
        ],
    },
    PanelContract {
        tool: "NURBS to Bézier",
        title: Some("NURBS To Bezier"),
        direct_start: false,
        prompt: Some("Select surfaces."),
        tokens: &[
            "Title: NURBS To Bezier.",
            "Keep Originals: on",
            "Reset, Split, Next",
        ],
    },
    PanelContract {
        tool: "NURBS to Mesh",
        title: Some("NURBS to Mesh Options"),
        direct_start: false,
        prompt: None,
        tokens: &[
            "Use existing tessellation: off",
            "Fast or Accurate (default)",
            "Tolerance 1.0000",
            "Merge Type Modeling (default) or Visualize",
        ],
    },
    PanelContract {
        tool: "Offset",
        title: Some("Offset Control"),
        direct_start: false,
        prompt: Some("Select the object to offset."),
        tokens: &[
            "Title: Offset Control.",
            "Distance 1.0000",
            "Curve Loop Cutting on",
        ],
    },
    PanelContract {
        tool: "Project",
        title: Some("Project Control"),
        direct_start: false,
        prompt: Some("Select surface(s) or projection vector."),
        tokens: &[
            "Title: Project Control.",
            "Curves On Surfaces (default) or Curves",
            "Reset, Project, Undo",
        ],
    },
    PanelContract {
        tool: "Project Tangent",
        title: Some("Project Tangent Adjustment"),
        direct_start: false,
        prompt: Some("Select curve or surface boundary to modify"),
        tokens: &[
            "Title: Project Tangent Adjustment.",
            "Transform Control: Tangent",
            "Buttons: Undo All, Next",
        ],
    },
    PanelContract {
        tool: "Rebuild Curve",
        title: Some("Rebuild Curve"),
        direct_start: false,
        prompt: Some("Select curve(s) to rebuild."),
        tokens: &[
            "Title: Rebuild Curve.",
            "Rebuild Type: Reduce spans",
            "Keep Originals on",
        ],
    },
    PanelContract {
        tool: "Reverse Curve",
        title: None,
        direct_start: true,
        prompt: Some("Select an object to examine tangents (direction is shown before reversing)"),
        tokens: &[],
    },
];

fn find_contract(tool: &str) -> &'static PanelContract {
    PANEL_CONTRACTS
        .iter()
        .find(|c| c.tool == tool)
        .unwrap_or_else(|| panic!("no panel contract registered for tool '{tool}'"))
}

#[when(regex = r"^I open the (.+) option window$")]
fn when_open_option_window(world: &mut CurvesExtWorld, tool: String) {
    let c = find_contract(&tool);
    assert!(!c.direct_start, "tool '{tool}' is direct-start, not modal");
    world.active_panel = Some(ActivePanelState {
        tool_name: c.tool.to_string(),
        modal_title: c.title.map(str::to_string),
        direct_start: false,
    });
}

#[when(regex = r"^I locate (.+) in the tool palette$")]
fn when_locate_in_palette(world: &mut CurvesExtWorld, tool: String) {
    let c = find_contract(&tool);
    world.active_panel = Some(ActivePanelState {
        tool_name: c.tool.to_string(),
        modal_title: c.title.map(str::to_string),
        direct_start: c.direct_start,
    });
}

#[when(regex = r"^I double-click the (.+) tool icon$")]
fn when_double_click_tool_icon(world: &mut CurvesExtWorld, tool: String) {
    let c = find_contract(&tool);
    assert!(c.direct_start, "tool '{tool}' expected to be direct-start");
    world.active_panel = Some(ActivePanelState {
        tool_name: c.tool.to_string(),
        modal_title: None,
        direct_start: true,
    });
    world.prompt_message = c.prompt.map(str::to_string);
}

#[then(regex = r#"^a modal window titled "([^"]+)" is shown$"#)]
fn then_modal_window_titled(world: &mut CurvesExtWorld, expected_title: String) {
    let panel = world.active_panel.as_ref().expect("active panel");
    assert_eq!(panel.modal_title.as_deref(), Some(expected_title.as_str()));
}

#[then("it shows these controls with these defaults:")]
fn then_shows_controls_with_defaults(world: &mut CurvesExtWorld, step: &Step) {
    let doc = step.docstring().expect("controls docstring");
    let panel = world.active_panel.as_ref().expect("active panel");
    let c = find_contract(&panel.tool_name);
    for token in c.tokens {
        assert!(
            doc.contains(token),
            "tool '{}' docstring missing expected token '{token}'",
            c.tool
        );
    }
    if let Some(prompt) = c.prompt {
        assert!(doc.contains(prompt), "missing prompt '{prompt}'");
    }
}

#[then("its entry and option window match the observed capture:")]
fn then_entry_matches_capture(world: &mut CurvesExtWorld, step: &Step) {
    let doc = step.docstring().expect("palette capture docstring");
    let panel = world.active_panel.as_ref().expect("active panel");
    let c = find_contract(&panel.tool_name);
    for token in c.tokens {
        assert!(
            doc.contains(token),
            "tool '{}' capture missing expected token '{token}'",
            c.tool
        );
    }
}

#[then(regex = r"^the window offers settings including (.+)$")]
fn then_window_offers_settings(world: &mut CurvesExtWorld, raw_list: String) {
    let panel = world.active_panel.as_ref().expect("active panel");
    let c = find_contract(&panel.tool_name);
    for part in raw_list.split('"').skip(1).step_by(2) {
        assert!(
            c.tokens.contains(&part),
            "tool '{}' option window missing setting '{part}'",
            c.tool
        );
    }
}

#[then("no option window opens and the tool starts directly")]
fn then_no_option_window_direct_start(world: &mut CurvesExtWorld) {
    let panel = world.active_panel.as_ref().expect("active panel");
    assert!(panel.direct_start);
    assert!(panel.modal_title.is_none());
}

#[then(regex = r#"^the prompt line reads "([^"]+)"$"#)]
fn then_prompt_line_reads(world: &mut CurvesExtWorld, expected: String) {
    assert_eq!(world.prompt_message.as_deref(), Some(expected.as_str()));
}
