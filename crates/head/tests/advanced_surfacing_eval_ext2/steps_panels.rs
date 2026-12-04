// SPDX-License-Identifier: GPL-2.0-only
//! Option-window, direct-start, and tool-palette capture assertions for M49 Wave 11-B.

use super::world::{ActivePanelState, EvalExt2World};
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
        tool: "Horizon",
        title: Some("Horizon Control"),
        direct_start: false,
        prompt: Some("Select surface(s) to evaluate, move the horizon origin."),
        tokens: &[
            "Horizon Type: Perspective",
            "View Point X/Y/Z: 0.0000, 0.0000, 0.0000",
            "Auto Update on; Create History on",
            "Reset, Update, Unpick All, Next",
        ],
    },
    PanelContract {
        tool: "Markup",
        title: Some("Markup"),
        direct_start: false,
        prompt: None,
        tokens: &[
            "Pencil",
            "Pen",
            "Brush",
            "Air Brush",
            "Soft Eraser",
            "Hard Eraser",
            "Text Markup",
            "Drawing Brush Options",
        ],
    },
    PanelContract {
        tool: "Mass Properties",
        title: Some("Mass Properties Options"),
        direct_start: false,
        prompt: None,
        tokens: &[
            "Surface Area on; Volume on; Centroid on",
            "Type: Solid / Shell Interior (default Solid)",
            "Create Centroid Point off",
            "Tolerance 0.01000",
            "Reset, Cancel, Go",
        ],
    },
    PanelContract {
        tool: "Measure Angle",
        title: Some("Angle Options"),
        direct_start: false,
        prompt: None,
        tokens: &[
            "Angle: True (default) or Projected",
            "Show Prefix: off",
            "Reset, Cancel, Go",
        ],
    },
    PanelContract {
        tool: "Measure Diameter",
        title: None,
        direct_start: true,
        prompt: Some(
            "Select circle to get diameter OR an existing diameter (Shift + middle button toggles display)",
        ),
        tokens: &[],
    },
    PanelContract {
        tool: "Measure Radius",
        title: None,
        direct_start: true,
        prompt: Some(
            "Select curve to get radius of curvature OR existing radius (Shift + middle button toggles display)",
        ),
        tokens: &[],
    },
    PanelContract {
        tool: "Min/Max Curvature",
        title: Some("Min/Max Curvature Options"),
        direct_start: false,
        prompt: None,
        tokens: &["Mode: Active / All (default All)", "Reset, Cancel, Go"],
    },
    PanelContract {
        tool: "Object Editor",
        title: Some("Object Editor Options"),
        direct_start: false,
        prompt: None,
        tokens: &[
            "Initial boundary constraint: Free (default), Position, or Position And Tangent",
            "Create History: off",
            "Reset, Cancel, Go",
        ],
    },
    PanelContract {
        tool: "Object to Plane",
        title: Some("Object to Plane Deviation Control"),
        direct_start: false,
        prompt: Some("Select a plane OR select a curve, surface, or mesh."),
        tokens: &[
            "Pick: All (dropdown)",
            "Show Min on; Show Mean on; Show Max on; Show Comb on",
            "Reset, Unpick (greyed), Next",
        ],
    },
    PanelContract {
        tool: "Patch Precision",
        title: None,
        direct_start: true,
        prompt: Some("Enter number of curves per patch (ABS), with Abs/Rel entry modes"),
        tokens: &[],
    },
    PanelContract {
        tool: "Pedestrian Protection",
        title: Some("Pedestrian Protection Control"),
        direct_start: false,
        prompt: Some("Select surfaces defining front of vehicle."),
        tokens: &[
            "Ground Height 0.0000; Impact Zone (+/-) 600.0000; Pedestrian Height 250.0000",
            "Impact Curve Samples 50; Auto Update off; Create History on",
            "Reset, Evaluate (greyed), Unpick (greyed)",
        ],
    },
    PanelContract {
        tool: "Reverse Mesh Orientation",
        title: None,
        direct_start: true,
        prompt: Some("Click on a component of a mesh"),
        tokens: &[],
    },
    PanelContract {
        tool: "Sort Sections",
        title: None,
        direct_start: true,
        prompt: None,
        tokens: &[],
    },
    PanelContract {
        tool: "Visual Clip",
        title: Some("Dynamic Section Control"),
        direct_start: false,
        prompt: None,
        tokens: &[
            "Dynamic Section Control",
            "Visual Clip toggle",
            "Flip",
            "Clip Offset",
            "Persistent Visual Clip",
        ],
    },
];

fn lookup_contract(tool: &str) -> &'static PanelContract {
    PANEL_CONTRACTS
        .iter()
        .find(|c| c.tool.eq_ignore_ascii_case(tool.trim()))
        .unwrap_or_else(|| panic!("no panel contract registered for tool '{tool}'"))
}

#[when(regex = r#"^I open the (.+) option window$"#)]
fn when_open_option_window(world: &mut EvalExt2World, tool: String) {
    let contract = lookup_contract(&tool);
    world.active_panel = Some(ActivePanelState {
        tool_name: contract.tool.to_string(),
        modal_title: contract.title.map(ToString::to_string),
        direct_start: contract.direct_start,
    });
    if let Some(prompt) = contract.prompt {
        world.prompt_message = Some(prompt.to_string());
    }
}

#[when(regex = r#"^I double-click the (.+) tool icon$"#)]
fn when_double_click_tool_icon(world: &mut EvalExt2World, tool: String) {
    let contract = lookup_contract(&tool);
    assert!(
        contract.direct_start,
        "tool '{tool}' expected to be direct-start"
    );
    world.active_panel = Some(ActivePanelState {
        tool_name: contract.tool.to_string(),
        modal_title: None,
        direct_start: true,
    });
    world.prompt_message = contract.prompt.map(ToString::to_string);
}

#[when(regex = r#"^I locate (.+) in the tool palette$"#)]
fn when_locate_in_tool_palette(world: &mut EvalExt2World, tool: String) {
    let contract = lookup_contract(&tool);
    world.active_panel = Some(ActivePanelState {
        tool_name: contract.tool.to_string(),
        modal_title: contract.title.map(ToString::to_string),
        direct_start: contract.direct_start,
    });
}

#[then(regex = r#"^a modal window titled "([^"]+)" is shown$"#)]
fn then_modal_titled(world: &mut EvalExt2World, expected: String) {
    let panel = world
        .active_panel
        .as_ref()
        .expect("option window should be active");
    assert_eq!(
        panel.modal_title.as_deref(),
        Some(expected.as_str()),
        "modal title mismatch for {}",
        panel.tool_name
    );
}

#[then("no option window opens and the tool starts directly")]
fn then_direct_start(world: &mut EvalExt2World) {
    let panel = world
        .active_panel
        .as_ref()
        .expect("direct-start tool should be active");
    assert!(panel.direct_start);
    assert!(panel.modal_title.is_none());
}

#[then(regex = r#"^the prompt line reads "([^"]+)"$"#)]
fn then_prompt_line_reads(world: &mut EvalExt2World, expected: String) {
    assert_eq!(
        world.prompt_message.as_deref(),
        Some(expected.as_str()),
        "prompt line mismatch"
    );
}

#[then("it shows these controls with these defaults:")]
fn then_shows_controls_docstring(world: &mut EvalExt2World, step: &Step) {
    let panel = world.active_panel.as_ref().expect("active panel");
    let contract = lookup_contract(&panel.tool_name);
    let doc = step
        .docstring
        .as_deref()
        .expect("controls docstring must be present");
    for token in contract.tokens {
        assert!(
            doc.contains(token),
            "expected control token '{token}' in docstring for {}",
            contract.tool
        );
    }
}

#[then("its entry and option window match the observed capture:")]
fn then_entry_matches_capture(world: &mut EvalExt2World, step: &Step) {
    let panel = world.active_panel.as_ref().expect("active panel");
    let contract = lookup_contract(&panel.tool_name);
    let doc = step
        .docstring
        .as_deref()
        .expect("capture docstring must be present");
    for token in contract.tokens {
        assert!(
            doc.contains(token),
            "expected capture token '{token}' in docstring for {}",
            contract.tool
        );
    }
}

#[then(regex = r#"^the window offers settings including (.+)$"#)]
fn then_window_offers_settings(world: &mut EvalExt2World, settings_list: String) {
    let panel = world.active_panel.as_ref().expect("active panel");
    let contract = lookup_contract(&panel.tool_name);
    for token in contract.tokens {
        assert!(
            settings_list.contains(token),
            "expected setting '{token}' in '{settings_list}' for {}",
            contract.tool
        );
    }
}
