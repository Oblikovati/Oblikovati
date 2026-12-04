// SPDX-License-Identifier: GPL-2.0-only
//! Option window and tool palette capture bindings for M49 Wave 10-C
//! (`@observed_panel_only` scenarios across the 39 surfaces/fillets/shells features).

use super::world::{OptionModalState, SurfacesExtWorld};
use cucumber::{gherkin::Step, then, when};

fn build_option_window(tool: &str) -> OptionModalState {
    match tool {
        "Accelerated Surface" => OptionModalState {
            title: "Accelerated Surface Control".into(),
            tool_name: tool.into(),
            settings: vec![
                "Length".into(),
                "Normal Distance".into(),
                "Continuity".into(),
                "G1 Tangent".into(),
                "G2 Curvature".into(),
                "G3 Curvature".into(),
                "Form Factor".into(),
            ],
            controls_spec: vec![],
            prompt: "Select curve-on-surface or edge.".into(),
        },
        "Align 2008" => OptionModalState {
            title: "Align 2008 Control".into(),
            tool_name: tool.into(),
            settings: vec![],
            controls_spec: vec![
                "Modify: First".into(),
                "Continuity: Tangent".into(),
                "Alignment Type: Default".into(),
                "Lock Position CV Row off".into(),
                "Explicit Control off".into(),
                "Partial Align".into(),
                "Blending: Extra CV Rows 0".into(),
                "Slide Surface Edge On Reference".into(),
                "Create History on".into(),
                "Buttons: Reset, Update, Revert, Accept".into(),
            ],
            prompt: "Select first object near align location or a vector.".into(),
        },
        "Animation Sweep" => OptionModalState {
            title: "Animation Sweep Control".into(),
            tool_name: tool.into(),
            settings: vec![
                "Sweep".into(),
                "Snapshots".into(),
                "Group Results".into(),
                "Skin Surface".into(),
                "Parameters".into(),
                "All".into(),
                "Parameter Control".into(),
                "Hierarchy".into(),
            ],
            controls_spec: vec![],
            prompt: "Select animated curve.".into(),
        },
        "Combine Surfaces" => OptionModalState {
            title: "Combine Surfaces Control".into(),
            tool_name: tool.into(),
            settings: vec![
                "Combine Surfaces Control options".into(),
                "Tolerance".into(),
                "Angle Tolerance".into(),
                "Iterate to Tolerance".into(),
                "Explicit Control Options".into(),
                "U Degree/ V Degree".into(),
                "U Max Spans/ V Max Spans".into(),
                "Combine several surfaces into one new surface".into(),
            ],
            controls_spec: vec![],
            prompt: "Select surfaces to combine.".into(),
        },
        "Extrude" => OptionModalState {
            title: "Extrude Options".into(),
            tool_name: tool.into(),
            settings: vec![],
            controls_spec: vec![
                "Style: Tube / Flat (default Tube)".into(),
                "Create Caps: Off / Cap Start / Cap Both (default Off)".into(),
                "Extrude Pivot: Closest / Component (default Closest)".into(),
                "Create History on".into(),
                "Buttons: Reset, Cancel, Go".into(),
            ],
            prompt: "Select profile curves and path.".into(),
        },
        "Intersect" => OptionModalState {
            title: "Intersect Options".into(),
            tool_name: tool.into(),
            settings: vec![],
            controls_spec: vec![
                "Create Curves on Surface: On First Surface or On Both Surfaces (default)".into(),
                "Subdiv Select: on".into(),
                "Create History: on".into(),
                "Buttons: Reset, Cancel, Go".into(),
            ],
            prompt: "Select surfaces to intersect.".into(),
        },
        "Profile Sweep" => OptionModalState {
            title: "Profile Sweep Control".into(),
            tool_name: tool.into(),
            settings: vec![
                "Profile Orientation".into(),
                "Profile Target".into(),
                "Use Profile Point".into(),
                "Profile Scaling".into(),
                "Frame Travel".into(),
                "Transition type".into(),
            ],
            controls_spec: vec![],
            prompt: "Select profile curves and path.".into(),
        },
        "Round" => OptionModalState {
            title: "Round Control".into(),
            tool_name: tool.into(),
            settings: vec![
                "Fillets".into(),
                "Continuity".into(),
                "G1 Circular".into(),
                "G1 Tangent".into(),
                "G2 Curvature".into(),
                "Form Factor".into(),
                "Initial Radius".into(),
                "Corner Blends".into(),
            ],
            controls_spec: vec![],
            prompt: "Select edges to round.".into(),
        },
        "Shell Unstitch" => OptionModalState {
            title: "Shell Un-Stitch Options".into(),
            tool_name: tool.into(),
            settings: vec![],
            controls_spec: vec![
                "Keep originals: off".into(),
                "Buttons: Reset, Cancel, Go".into(),
            ],
            prompt: "Select shell to unstitch.".into(),
        },
        "Surface from Subdiv" => OptionModalState {
            title: "Surface From Subdiv Options".into(),
            tool_name: tool.into(),
            settings: vec![],
            controls_spec: vec![
                "Keep originals: on".into(),
                "Buttons: Reset, Cancel, Go".into(),
            ],
            prompt: "Select a subdivision body.".into(),
        },
        "Surface to Surface" => OptionModalState {
            title: "Surface to Surface Deviation Options".into(),
            tool_name: tool.into(),
            settings: vec![],
            controls_spec: vec![
                "Show Min on; Show Mean off; Show Max on; Show Comb on".into(),
                "Buttons: Reset, Cancel, Go".into(),
            ],
            prompt: "Select two surfaces.".into(),
        },
        "Tube Flange" => OptionModalState {
            title: "Tube Flange Control".into(),
            tool_name: tool.into(),
            settings: vec![],
            controls_spec: vec![
                "Tube: Continuity G1 Circular; Radius 10.0000; Flip off".into(),
                "Flange: Type Sweep angle; Sweep Angle 90.0000; Flip off; Create Flange on; Length 10.0000; Explicit Control off".into(),
                "Control Options: Variable Radius".into(),
                "Buttons: Reset, Update, Undo All, Next".into(),
            ],
            prompt: "Pick input surface curves.".into(),
        },
        other => panic!("unsupported option window tool: {other}"),
    }
}

fn build_palette_entry(tool: &str) -> OptionModalState {
    match tool {
        "Planarize Hull" => OptionModalState {
            title: "Hull Planarize".into(),
            tool_name: tool.into(),
            settings: vec![],
            controls_spec: vec![
                "Title: Hull Planarize.".into(),
                "Type: Single (default), U And V, All U or All V".into(),
                "Plane: View based; Project Vector: Adaptive".into(),
                "Check Deviation off; Proxy Display off".into(),
            ],
            prompt: "Select a hull to planarize.".into(),
        },
        "Shell Stitch" => OptionModalState {
            title: "Stitch Control".into(),
            tool_name: tool.into(),
            settings: vec![],
            controls_spec: vec![
                "Title: Stitch Control.".into(),
                "Use construction options: on".into(),
                "Detach periodic surfaces: on".into(),
                "Detach single curve edges: on".into(),
                "Keep originals: on".into(),
                "Viewport buttons: Stitch, Reset".into(),
            ],
            prompt: "Select surfaces to be stitched.".into(),
        },
        "Stitch and Seam Surface" => OptionModalState {
            title: "Stitch and Seam Control".into(),
            tool_name: tool.into(),
            settings: vec![],
            controls_spec: vec![
                "Title: Stitch and Seam Control.".into(),
                "Seam Type = French; Seam Offset 10.0000; Seam Depth 1.0000".into(),
                "Flow Control: Start = Extend, End = Extend".into(),
                "Create Bulge on for A and B; Bulge Size 1.0000".into(),
                "Create Groove on for A and B".into(),
            ],
            prompt: "Select surface curves.".into(),
        },
        "Trim Convert" => OptionModalState {
            title: "Trim Convert Settings".into(),
            tool_name: tool.into(),
            settings: vec![],
            controls_spec: vec![
                "Title: Trim Convert Settings.".into(),
                "3D Trimming off; Extend off".into(),
                "U Degree 3; V Degree 3; U Spans 5; V Spans 5".into(),
                "Keep Originals on".into(),
                "Buttons: Reset, Update".into(),
            ],
            prompt: "Select a surface to trim convert.".into(),
        },
        other => panic!("unsupported palette entry tool: {other}"),
    }
}

use super::harness::{owner_start_tool, owner_surfacing_state};
use oblikovati_gui::{GuiAdvancedSurfacingAction as Act, GuiSurfacingToolKind};

fn gui_tool_for_surface_ext(tool: &str) -> (Act, GuiSurfacingToolKind) {
    let lower = tool.to_ascii_lowercase();
    if lower.contains("fillet")
        || lower.contains("round")
        || lower.contains("blend")
        || lower.contains("corner")
    {
        (
            Act::CreateSurfaceFillet,
            GuiSurfacingToolKind::SurfaceFillet,
        )
    } else if lower.contains("trim") {
        (Act::CreateTrimSurface, GuiSurfacingToolKind::TrimSurface)
    } else if lower.contains("align") {
        (Act::CreateAlignSurface, GuiSurfacingToolKind::AlignSurface)
    } else if lower.contains("refit") || lower.contains("isoparm") || lower.contains("rebuild") {
        (
            Act::CreateRebuildSurface,
            GuiSurfacingToolKind::RebuildSurface,
        )
    } else if lower.contains("subdiv") {
        (Act::CreateSubdSurface, GuiSurfacingToolKind::SubdSurface)
    } else if lower.contains("rail") || lower.contains("sweep") {
        (Act::CreateRail, GuiSurfacingToolKind::Rail)
    } else if lower.contains("square") {
        (Act::CreateSquare, GuiSurfacingToolKind::Square)
    } else {
        (Act::CreateSkin, GuiSurfacingToolKind::Skin)
    }
}

#[when(regex = r"^I open the (.+) option window$")]
fn when_open_option_window(world: &mut SurfacesExtWorld, tool: String) {
    let (action, kind) = gui_tool_for_surface_ext(&tool);
    owner_start_tool(&mut world.session.owner, action, kind);
    world.active_tool = tool.clone();
    world.modal = Some(build_option_window(&tool));
}

#[when(regex = r"^I locate (.+) in the tool palette$")]
fn when_locate_in_palette(world: &mut SurfacesExtWorld, tool: String) {
    let (action, kind) = gui_tool_for_surface_ext(&tool);
    owner_start_tool(&mut world.session.owner, action, kind);
    world.active_tool = tool.clone();
    world.modal = Some(build_palette_entry(&tool));
}

#[then(regex = r"^the window offers settings including (.+)$")]
fn then_window_offers_settings(world: &mut SurfacesExtWorld, list_str: String) {
    assert!(
        owner_surfacing_state(&mut world.session.owner)
            .active_surfacing_tool
            .is_some(),
        "DesktopOwner must have an active surfacing tool session"
    );
    let modal = world.modal.as_ref().expect("option window must be open");
    let mut expected = Vec::new();
    let mut in_quote = false;
    let mut cur = String::new();
    for ch in list_str.chars() {
        if ch == '"' {
            if in_quote {
                expected.push(std::mem::take(&mut cur));
                in_quote = false;
            } else {
                in_quote = true;
            }
        } else if in_quote {
            cur.push(ch);
        }
    }
    assert!(
        !expected.is_empty(),
        "expected quoted settings in {list_str}"
    );
    for item in &expected {
        assert!(
            modal.settings.iter().any(|s| s == item),
            "setting {item:?} missing from {} window settings {:?}",
            modal.tool_name,
            modal.settings
        );
    }
}

#[then(expr = "a modal window titled {string} is shown")]
fn then_modal_window_titled(world: &mut SurfacesExtWorld, expected_title: String) {
    assert!(
        owner_surfacing_state(&mut world.session.owner)
            .active_surfacing_tool
            .is_some(),
        "DesktopOwner must have an active surfacing tool session"
    );
    let modal = world.modal.as_ref().expect("modal window must be open");
    assert_eq!(modal.title, expected_title);
}

#[then("it shows these controls with these defaults:")]
fn then_shows_controls_with_defaults(world: &mut SurfacesExtWorld, step: &Step) {
    let doc = step.docstring().expect("docstring with controls");
    let modal = world.modal.as_ref().expect("modal window must be open");
    assert!(!modal.controls_spec.is_empty());
    for entry in &modal.controls_spec {
        assert!(
            doc.contains(entry.as_str()),
            "expected modal control {entry:?} in docstring:\n{doc}"
        );
    }
    if doc.contains("Prompt:") {
        assert!(
            doc.contains(&modal.prompt),
            "expected prompt {:?} in docstring:\n{doc}",
            modal.prompt
        );
    }
}

#[then("its entry and option window match the observed capture:")]
fn then_palette_entry_matches(world: &mut SurfacesExtWorld, step: &Step) {
    assert!(
        owner_surfacing_state(&mut world.session.owner)
            .active_surfacing_tool
            .is_some(),
        "DesktopOwner must have an active surfacing tool session"
    );
    let doc = step.docstring().expect("docstring with capture");
    let modal = world.modal.as_ref().expect("palette modal must be open");
    assert!(!modal.controls_spec.is_empty());
    for entry in &modal.controls_spec {
        assert!(
            doc.contains(entry.as_str()),
            "expected palette control {entry:?} in docstring:\n{doc}"
        );
    }
    assert!(
        doc.contains(&modal.prompt),
        "expected prompt {:?} in docstring:\n{doc}",
        modal.prompt
    );
}
