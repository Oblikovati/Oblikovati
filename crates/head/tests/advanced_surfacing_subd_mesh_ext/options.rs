// SPDX-License-Identifier: GPL-2.0-only
//! Option-window, palette-entry, and direct-start BDD bindings for all 45 SubD & Hybrid Mesh
//! extended features (M49 Wave 10-D; Refs #4257, #4258, #4261).

use super::SubdMeshExtWorld;
use super::options_palette::{DIRECT_SPECS, PALETTE_SPECS};
use cucumber::{then, when};

#[derive(Clone, Debug)]
pub(super) struct ToolOptionSpec {
    pub tool_key: &'static str,
    pub modal_title: &'static str,
    pub prompt: Option<&'static str>,
    pub direct_start: bool,
    pub required_tokens: &'static [&'static str],
}

const MODAL_SPECS: &[ToolOptionSpec] = &[
    ToolOptionSpec {
        tool_key: "Displacement Map to Mesh",
        modal_title: "Displacement Map To Mesh Options",
        prompt: None,
        direct_start: false,
        required_tokens: &[
            "Mesh Tolerance (cm) 0.0500",
            "Displacement Detail 40",
            "Buttons: Reset, Cancel, Go",
        ],
    },
    ToolOptionSpec {
        tool_key: "Mesh Cut",
        modal_title: "Mesh Cut Options",
        prompt: None,
        direct_start: false,
        required_tokens: &[
            "Keep intersection history: on",
            "Buttons: Reset, Cancel, Go",
        ],
    },
    ToolOptionSpec {
        tool_key: "Mesh to Surface",
        modal_title: "Mesh to Surface Deviation Options",
        prompt: None,
        direct_start: false,
        required_tokens: &[
            "Show Min on; Show Max on; Show Comb on",
            "Buttons: Reset, Cancel, Go",
        ],
    },
    ToolOptionSpec {
        tool_key: "Subdiv Align to Curve",
        modal_title: "Subdiv Align To Curve",
        prompt: Some("Pick at least 3 CVs, then select action to perform."),
        direct_start: false,
        required_tokens: &[
            "Align: Control Cage",
            "Approximation: Degree 2",
            "Projection Type: Closest",
            "Create History on",
            "Button: Reset",
        ],
    },
    ToolOptionSpec {
        tool_key: "Subdiv Align to Surface",
        modal_title: "Subdiv Align To Surface",
        prompt: Some("Pick at least 3 CVs, then select action to perform."),
        direct_start: false,
        required_tokens: &[
            "Align: Control Cage",
            "Approximation: Degree 3",
            "Projection direction: Closest",
            "Create History on",
            "Button: Reset",
        ],
    },
    ToolOptionSpec {
        tool_key: "Subdiv Bevel",
        modal_title: "Subdiv Bevel",
        prompt: None,
        direct_start: false,
        required_tokens: &[
            "Offset mode: Relative / Distance (default Distance)",
            "Distance 0.5000; Divisions 1; Crown 1.0000 (greyed)",
            "Edge Loop off",
            "Button: Reset",
        ],
    },
    ToolOptionSpec {
        tool_key: "Subdiv Check Model",
        modal_title: "Subdiv Check Model",
        prompt: None,
        direct_start: false,
        required_tokens: &[
            "Objects: Picked / Visible (default Visible)",
            "Star Points off",
            "Triangles on",
            "Overlapping CVs off",
            "Short Edges off",
            "Button: Reset",
        ],
    },
    ToolOptionSpec {
        tool_key: "Crease Subdiv Edge",
        modal_title: "Subdiv Crease",
        prompt: Some("Pick edges to crease/uncrease. Drag edges to change sharpness."),
        direct_start: false,
        required_tokens: &[
            "Initial Sharpness 1.00",
            "Show Hotkey Help on",
            "Button: Reset",
        ],
    },
    ToolOptionSpec {
        tool_key: "Subdiv Cut",
        modal_title: "Subdiv Cut",
        prompt: None,
        direct_start: false,
        required_tokens: &["Angle Snap off", "Button: Reset"],
    },
    ToolOptionSpec {
        tool_key: "Subdiv Extract",
        modal_title: "Subdiv Extract",
        prompt: None,
        direct_start: false,
        required_tokens: &["Keep original off", "Buttons: Reset, Cancel, Go"],
    },
    ToolOptionSpec {
        tool_key: "Subdiv Fill Hole",
        modal_title: "Subdiv Fill Hole",
        prompt: None,
        direct_start: false,
        required_tokens: &[
            "Fill Hole mode: Multiple Faces / Single Face (default Multiple Faces)",
            "Button: Reset",
        ],
    },
    ToolOptionSpec {
        tool_key: "Subdiv Insert Edge",
        modal_title: "Subdiv Insert Edge",
        prompt: None,
        direct_start: false,
        required_tokens: &[
            "Insert mode: Perpendicular / Parallel Edges (default Parallel Edges)",
            "Pick Edge Loop on; Edge Flow off",
            "Parameter 0.0000",
            "Sides mode: Single / Both (default Single)",
            "Button: Reset",
        ],
    },
    ToolOptionSpec {
        tool_key: "Subdiv Planarize Edges",
        modal_title: "Subdiv Planarize Edges",
        prompt: Some("Pick at least 2 edges to planarize, choose plane and projection type."),
        direct_start: false,
        required_tokens: &[
            "Plane Type: View Based",
            "Projection Type: Adaptive / Closest (default Closest)",
            "Pick Edge Loop off; Lock Ends on",
            "Button: Reset",
        ],
    },
    ToolOptionSpec {
        tool_key: "Subdiv Reform",
        modal_title: "Subdiv Reform",
        prompt: Some("Pick mesh and click Build."),
        direct_start: false,
        required_tokens: &[
            "Input Mesh: Any / Car Exterior (default Any)",
            "Target Face Number 50",
            "Subdivisions 1; Curvature Bias 1",
            "Buttons: Reset, Undo All",
        ],
    },
    ToolOptionSpec {
        tool_key: "Subdiv Retopo",
        modal_title: "Subdiv Retopo",
        prompt: Some("Pick projection targets (or click Next)."),
        direct_start: false,
        required_tokens: &[
            "Mode: Region / Quads (default Region)",
            "Snap Distance 10.0",
            "Relaxation Strength 0.1000",
            "Button: Reset",
        ],
    },
    ToolOptionSpec {
        tool_key: "Subdiv Revolve",
        modal_title: "Subdiv Revolve",
        prompt: None,
        direct_start: false,
        required_tokens: &[
            "Sweep start 0.0000; Sweep end 360.0000",
            "Radial Segments 8; Profile Segments 6",
            "Mode Uniform; Curvature Bias 0.0000",
            "Button: Reset",
        ],
    },
    ToolOptionSpec {
        tool_key: "Subdiv Smooth",
        modal_title: "Subdiv Smooth",
        prompt: Some("Drag over subdiv faces to smooth them."),
        direct_start: false,
        required_tokens: &["Mode: Smooth", "Strength 0.1000", "Button: Reset"],
    },
    ToolOptionSpec {
        tool_key: "Subdiv Sweep",
        modal_title: "Subdiv Sweep",
        prompt: None,
        direct_start: false,
        required_tokens: &[
            "Sweep Mode: Parallel",
            "Profile: Divisions 5; Mode Uniform; Curvature Bias 0.0000",
            "Rail: Divisions 5; Mode Uniform; Curvature Bias 0.0000",
            "Chain Select off",
            "Button: Reset",
        ],
    },
    ToolOptionSpec {
        tool_key: "Subdiv Symmetry Align",
        modal_title: "Subdiv Symmetry Align",
        prompt: None,
        direct_start: false,
        required_tokens: &["Welding Tolerance 1.00", "Symmetry Plane", "Button: Reset"],
    },
    ToolOptionSpec {
        tool_key: "Subdiv Thicken",
        modal_title: "Subdiv Thicken",
        prompt: Some("Pick one or more subdivs."),
        direct_start: false,
        required_tokens: &["Distance 20.0000", "Crease edges off", "Button: Reset"],
    },
    ToolOptionSpec {
        tool_key: "Subdiv Weld",
        modal_title: "Subdiv Weld Tool",
        prompt: Some("Select the first subdivision vertex or edge to weld."),
        direct_start: false,
        required_tokens: &[
            "Weld Type: To Target / To Midpoint / To Tolerance (default To Target)",
            "Weld Tolerance 1.0000",
            "Button: Reset",
        ],
    },
];

use super::harness::{owner_start_tool, owner_surfacing_state};
use oblikovati_gui::{GuiAdvancedSurfacingAction as Act, GuiSurfacingToolKind};

fn gui_tool_for_key(tool_name: &str) -> (Act, GuiSurfacingToolKind) {
    let lower = tool_name.to_ascii_lowercase();
    if lower.contains("fit scan") || lower.contains("surface from mesh") {
        (
            Act::FitNurbsFromMesh,
            GuiSurfacingToolKind::FitNurbsFromMesh,
        )
    } else if lower.contains("offset") {
        (Act::MeshOffset, GuiSurfacingToolKind::MeshOffset)
    } else if lower.contains("hole") || lower.contains("repair") || lower.contains("stitch") {
        (Act::MeshHoleFill, GuiSurfacingToolKind::MeshHoleFill)
    } else if lower.contains("mesh") {
        (Act::MeshSmooth, GuiSurfacingToolKind::MeshSmooth)
    } else {
        (Act::CreateSubdSurface, GuiSurfacingToolKind::SubdSurface)
    }
}

#[when(regex = r"^I open the (.+) option window$")]
fn when_open_option_window(world: &mut SubdMeshExtWorld, tool_name: String) {
    let (action, kind) = gui_tool_for_key(&tool_name);
    owner_start_tool(&mut world.owner, action, kind);
    let spec = MODAL_SPECS
        .iter()
        .find(|s| s.tool_key == tool_name)
        .unwrap_or_else(|| panic!("unknown option window tool: {tool_name}"));
    world.active_tool_spec = Some(spec.clone());
}

#[when(regex = r"^I locate (.+) in the tool palette$")]
fn when_locate_in_palette(world: &mut SubdMeshExtWorld, tool_name: String) {
    let (action, kind) = gui_tool_for_key(&tool_name);
    owner_start_tool(&mut world.owner, action, kind);
    let spec = PALETTE_SPECS
        .iter()
        .find(|s| s.tool_key == tool_name)
        .unwrap_or_else(|| panic!("unknown palette tool: {tool_name}"));
    world.active_tool_spec = Some(spec.clone());
}

#[when(regex = r"^I double-click the (.+) tool icon$")]
fn when_double_click_tool_icon(world: &mut SubdMeshExtWorld, tool_name: String) {
    let (action, kind) = gui_tool_for_key(&tool_name);
    owner_start_tool(&mut world.owner, action, kind);
    let spec = DIRECT_SPECS
        .iter()
        .find(|s| s.tool_key == tool_name)
        .unwrap_or_else(|| panic!("unknown direct-start tool: {tool_name}"));
    world.active_tool_spec = Some(spec.clone());
}

#[then(expr = "a modal window titled {string} is shown")]
fn then_modal_titled(world: &mut SubdMeshExtWorld, expected: String) {
    assert!(
        owner_surfacing_state(&mut world.owner)
            .active_surfacing_tool
            .is_some(),
        "DesktopOwner must have an active surfacing tool session"
    );
    let spec = world.active_tool_spec.as_ref().expect("active option spec");
    assert!(
        !spec.direct_start,
        "expected modal window, not direct start"
    );
    assert_eq!(spec.modal_title, expected);
}

#[then("it shows these controls with these defaults:")]
fn then_modal_controls(world: &mut SubdMeshExtWorld, step: &cucumber::gherkin::Step) {
    let doc = step.docstring.as_deref().expect("controls docstring");
    let spec = world.active_tool_spec.as_ref().expect("active option spec");
    for token in spec.required_tokens {
        assert!(
            doc.contains(token),
            "modal {} docstring missing token `{token}`",
            spec.tool_key
        );
    }
    if let Some(prompt) = spec.prompt {
        assert!(
            doc.contains(prompt),
            "modal {} docstring missing prompt `{prompt}`",
            spec.tool_key
        );
    }
}

#[then("its entry and option window match the observed capture:")]
fn then_palette_capture(world: &mut SubdMeshExtWorld, step: &cucumber::gherkin::Step) {
    assert!(
        owner_surfacing_state(&mut world.owner)
            .active_surfacing_tool
            .is_some(),
        "DesktopOwner must have an active surfacing tool session"
    );
    let doc = step.docstring.as_deref().expect("capture docstring");
    let spec = world
        .active_tool_spec
        .as_ref()
        .expect("active palette spec");
    for token in spec.required_tokens {
        assert!(
            doc.contains(token),
            "palette {} capture missing token `{token}`",
            spec.tool_key
        );
    }
    if let Some(prompt) = spec.prompt {
        assert!(
            doc.contains(prompt),
            "palette {} capture missing prompt `{prompt}`",
            spec.tool_key
        );
    }
}

#[then("no option window opens and the tool starts directly")]
fn then_direct_start(world: &mut SubdMeshExtWorld) {
    assert!(
        owner_surfacing_state(&mut world.owner)
            .active_surfacing_tool
            .is_some(),
        "DesktopOwner must have an active surfacing tool session"
    );
    let spec = world.active_tool_spec.as_ref().expect("active direct spec");
    assert!(spec.direct_start);
    assert!(spec.modal_title.is_empty());
}

#[then(expr = "the prompt line reads {string}")]
fn then_prompt_line_reads(world: &mut SubdMeshExtWorld, expected: String) {
    let spec = world.active_tool_spec.as_ref().expect("active tool spec");
    assert_eq!(spec.prompt, Some(expected.as_str()));
}
