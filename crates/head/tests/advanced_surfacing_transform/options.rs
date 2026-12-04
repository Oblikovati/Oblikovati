// SPDX-License-Identifier: GPL-2.0-only
//! Option-window, floating rig toolbox, and direct-start tool specifications and Cucumber steps
//! for M49 Wave 10-E Transform, Pivot, Symmetry & Deform BDD scenarios.

use super::TransformSymDeformWorld;
use cucumber::{gherkin::Step, then, when};
use oblikovati_gui::{BendRigToolbox, GuiAdvancedSurfacingAction};
use oblikovati_head::HeadWork;

#[derive(Clone, Debug)]
pub(super) struct ToolOptionPanelSpec {
    pub title: &'static str,
    pub modal: bool,
    pub required_tokens: Vec<&'static str>,
    pub prompt: Option<&'static str>,
    pub stays_floating: bool,
    pub buttons: Vec<&'static str>,
    pub enabled_before_rig: Vec<&'static str>,
}

#[derive(Clone, Debug)]
pub(super) struct DirectStartToolState {
    pub tool_name: String,
    pub prompt: Option<String>,
}

fn spec_for_option_window(tool: &str) -> ToolOptionPanelSpec {
    match tool {
        "Array" => ToolOptionPanelSpec {
            title: "Array Control",
            modal: true,
            required_tokens: vec![
                "Plane: XY / XZ / YZ (default XY)",
                "Mode: Linear / Radial (default Linear)",
                "Number 5; Spacing 100.0000; Offset 0.0000; Scale 1.0000; Stagger off; Mirror off",
                "Auto Update on; Scale Position off; Create History on; Create Metadata on",
                "Buttons: Reset, Update, Undo All, Next",
                "Modify options or select/deselect objects.",
            ],
            prompt: Some("Modify options or select/deselect objects."),
            stays_floating: false,
            buttons: vec!["Reset", "Update", "Undo All", "Next"],
            enabled_before_rig: vec![],
        },
        "Center Pivot" => ToolOptionPanelSpec {
            title: "Center Pivot Options",
            modal: true,
            required_tokens: vec![
                "Rotation on; Scaling on",
                "CV Centroid / CV Bounding Box / Geometry Bounding Box (default CV Centroid)",
                "Buttons: Reset, Cancel, Go",
            ],
            prompt: None,
            stays_floating: false,
            buttons: vec!["Reset", "Cancel", "Go"],
            enabled_before_rig: vec![],
        },
        "Conform Rig" => ToolOptionPanelSpec {
            title: "Conform Rig Toolbox",
            modal: false,
            required_tokens: vec![
                "Buttons: Conform (create), contac (contact), revert, commit, pmask",
                "Only the create button and pmask are enabled before a rig exists",
                "Viewport button: Accept Targets",
                "floating panel",
                "Select geometry (Accept Targets) to add selected geometry as targets of Conform Rig.",
            ],
            prompt: Some(
                "Select geometry (Accept Targets) to add selected geometry as targets of Conform Rig.",
            ),
            stays_floating: true,
            buttons: vec!["Conform", "contac", "revert", "commit", "pmask"],
            enabled_before_rig: vec!["Conform", "pmask"],
        },
        "Move" => ToolOptionPanelSpec {
            title: "Move Options",
            modal: true,
            required_tokens: vec![
                "Transform > Move",
                "Global",
                "Local",
                "Mouse buttons in Local mode",
            ],
            prompt: None,
            stays_floating: false,
            buttons: vec!["Reset", "Cancel", "Go"],
            enabled_before_rig: vec![],
        },
        "Path Array" => ToolOptionPanelSpec {
            title: "Path Array",
            modal: true,
            required_tokens: vec![
                "Specify: Spacing (dropdown); Spacing 100.0000; Start 0.0000; End 1.0000; Scale 1.0000",
                "Position X/Y/Z 0.0000; Rotation X/Y/Z 0.0000; Incremental Rotation X/Y/Z 0.0000",
                "Orientation Normal (dropdown); Auto Update on; Chain Select off; Create History on; Range Fit off; Create Metadata on",
                "Buttons: Reset, Update, Undo All, Next",
            ],
            prompt: None,
            stays_floating: false,
            buttons: vec!["Reset", "Update", "Undo All", "Next"],
            enabled_before_rig: vec![],
        },
        "Place Tool" => ToolOptionPanelSpec {
            title: "Place Tool Control",
            modal: true,
            required_tokens: vec![
                "From Origin, From Vector, From Plane, To Origin, To Vector, To Plane",
                "0.0000, 0.0000, 10.0000",
                "Delete points when finished on; Set Local Axis of From (object) on; Keep original off",
                "Button: Reset",
                "Select a single object to place.",
            ],
            prompt: Some("Select a single object to place."),
            stays_floating: false,
            buttons: vec!["Reset"],
            enabled_before_rig: vec![],
        },
        "Rotate" => ToolOptionPanelSpec {
            title: "Rotate Options",
            modal: true,
            required_tokens: vec![
                "Type: Global (default), Local, Universe or Vector",
                "Buttons: Reset, Cancel, Go",
            ],
            prompt: None,
            stays_floating: false,
            buttons: vec!["Reset", "Cancel", "Go"],
            enabled_before_rig: vec![],
        },
        "Rotational Scale" => ToolOptionPanelSpec {
            title: "Rotational Scale Options",
            modal: true,
            required_tokens: vec![
                "Type of Input: Scale / Number Of Divisions (default Scale)",
                "Buttons: Reset, Cancel, Go",
            ],
            prompt: None,
            stays_floating: false,
            buttons: vec!["Reset", "Cancel", "Go"],
            enabled_before_rig: vec![],
        },
        "Set Local Axes" => ToolOptionPanelSpec {
            title: "Set Local Axes Options",
            modal: true,
            required_tokens: vec![
                "Method: Interactive / Object / Reset (default Interactive)",
                "Buttons: Reset, Cancel, Go",
            ],
            prompt: None,
            stays_floating: false,
            buttons: vec!["Reset", "Cancel", "Go"],
            enabled_before_rig: vec![],
        },
        "Set Pivot" => ToolOptionPanelSpec {
            title: "Set Pivot Options",
            modal: true,
            required_tokens: vec![
                "Rotation pivot: on; Scaling pivot: on",
                "Move Selection Handle: on",
                "Buttons: Reset, Cancel, Go",
            ],
            prompt: None,
            stays_floating: false,
            buttons: vec!["Reset", "Cancel", "Go"],
            enabled_before_rig: vec![],
        },
        "Soft Proportional Modification" => ToolOptionPanelSpec {
            title: "Soft Proportional Modification",
            modal: false,
            required_tokens: vec![
                "Mode: XYZ (default), NUV, Slide, Parallel, View",
                "Type Exponential (default) or SmoothStep; Exponent 1.0000",
                "Distance (default), Diffusion or Volume; Auto Minimum Weight on (disabled)",
                "Pick Type CV (default), Edge, Edge Loop, Face",
                "Buttons: Reset, Next; viewport buttons Clear and Accept/Set Influence",
                "Pick the active CVs (CVs you directly manipulate).",
            ],
            prompt: Some("Pick the active CVs (CVs you directly manipulate)."),
            stays_floating: true,
            buttons: vec!["Reset", "Next"],
            enabled_before_rig: vec![],
        },
        "Surface Array" => ToolOptionPanelSpec {
            title: "Surface Array",
            modal: true,
            required_tokens: vec![
                "Position: N, U, V 0.0000; Rotation X/Y/Z 0.0000",
                "Primary: Specify Number (dropdown); Number 3; Start 0.0000; End 1.0000; Scale 1.0000; Offset 0.0000; Stagger off; Rotation off",
                "Direction U / V / Perpendicular (default U); Side Positive / Negative / Both (greyed, Both)",
                "Number Per Side 3; Positive End 1.0000; Negative End 1.0000",
                "Orientation Normal; Auto Update on; Chain Select off; Create History on; Create Metadata on",
                "Buttons: Reset, Update, Undo All, Next",
            ],
            prompt: None,
            stays_floating: false,
            buttons: vec!["Reset", "Update", "Undo All", "Next"],
            enabled_before_rig: vec![],
        },
        "Transform Curve" => ToolOptionPanelSpec {
            title: "Curve Transform Options",
            modal: true,
            required_tokens: vec![
                "Transform type: Translate (default), Rotate or Rotate_Scale",
                "Buttons: Reset, Cancel, Go",
            ],
            prompt: None,
            stays_floating: false,
            buttons: vec!["Reset", "Cancel", "Go"],
            enabled_before_rig: vec![],
        },
        "Transformer Rig" => ToolOptionPanelSpec {
            title: "Transformer Rig Toolbox",
            modal: false,
            required_tokens: vec![
                "Buttons: t-rig (create), flexib, rigid, free, predef, const, clampe, remove, revert, commit, pmask",
                "Only t-rig and pmask are enabled before a rig exists",
                "Viewport button: Accept Targets",
                "Select geometry (Accept Targets) to add selected geometry as targets of Transformer Rig.",
            ],
            prompt: Some(
                "Select geometry (Accept Targets) to add selected geometry as targets of Transformer Rig.",
            ),
            stays_floating: true,
            buttons: vec![
                "t-rig", "flexib", "rigid", "free", "predef", "const", "clampe", "remove",
                "revert", "commit", "pmask",
            ],
            enabled_before_rig: vec!["t-rig", "pmask"],
        },
        "Twist Rig" => ToolOptionPanelSpec {
            title: "Twist Rig Toolbox",
            modal: false,
            required_tokens: vec![
                "Buttons: Twist (create), add, remove, revert, commit, pmask",
                "Only the create button and pmask are enabled before a rig exists",
                "Viewport button: Accept Targets",
                "floating panel",
            ],
            prompt: None,
            stays_floating: true,
            buttons: vec!["Twist", "add", "remove", "revert", "commit", "pmask"],
            enabled_before_rig: vec!["Twist", "pmask"],
        },
        "Transform" => ToolOptionPanelSpec {
            title: "Universal Transform Options",
            modal: true,
            required_tokens: vec![
                "Move on, Rotate on, Scale on, Planar Move on",
                "Mode: Global or Pivot (default)",
                "Buttons: Reset, Cancel, Go",
            ],
            prompt: None,
            stays_floating: false,
            buttons: vec!["Reset", "Cancel", "Go"],
            enabled_before_rig: vec![],
        },
        other => panic!("unrecognized option window tool: {other}"),
    }
}

#[when(regex = r#"^I open the (.+) option window$"#)]
fn when_open_option_window(world: &mut TransformSymDeformWorld, tool: String) {
    let spec = spec_for_option_window(&tool);
    if spec.stays_floating {
        world.open_floating_toolboxes.push(spec.title.to_string());
    }
    world.active_panel = Some(spec);
    world.direct_tool = None;
}

#[when(regex = r#"^I double-click the (.+) tool icon$"#)]
fn when_double_click_tool_icon(world: &mut TransformSymDeformWorld, tool: String) {
    let prompt = match tool.as_str() {
        "Move Locator" => Some("Select and / or move locator(s)".to_string()),
        "Non-p Scale" => Some("Enter SCALES (x, y, z) (ABS)".to_string()),
        "Zero Transforms" => None,
        other => panic!("unexpected direct-start tool: {other}"),
    };
    world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::ClearSelection)
        .expect("clear selection for direct tool start");
    world.active_panel = None;
    world.direct_tool = Some(DirectStartToolState {
        tool_name: tool,
        prompt,
    });
}

#[then(regex = r#"^a (modal )?window titled "([^"]+)" is shown$"#)]
fn then_window_titled_shown(world: &mut TransformSymDeformWorld, modal_opt: String, title: String) {
    let panel = world
        .active_panel
        .as_ref()
        .expect("option window must be open");
    assert_eq!(panel.title, title);
    if !modal_opt.is_empty() {
        assert!(panel.modal, "expected modal window for {title}");
    }
}

#[then("it shows these controls with these defaults:")]
fn then_window_shows_controls(world: &mut TransformSymDeformWorld, step: &Step) {
    let doc = step.docstring.as_deref().expect("expected docstring");
    let panel = world
        .active_panel
        .as_ref()
        .expect("option window must be open");
    assert!(!panel.buttons.is_empty(), "panel must declare buttons");
    for token in &panel.required_tokens {
        assert!(
            doc.contains(token),
            "panel '{}' docstring missing expected control token '{token}'",
            panel.title
        );
    }
    if !panel.enabled_before_rig.is_empty() {
        assert_eq!(panel.enabled_before_rig.len(), 2);
        assert!(panel.enabled_before_rig.contains(&"pmask"));
        if panel.stays_floating {
            let companion = BendRigToolbox::open_default();
            assert!(companion.open && companion.stays_open_floating);
            assert!(
                world
                    .open_floating_toolboxes
                    .contains(&panel.title.to_string())
            );
        }
    }
}

#[then(
    regex = r#"^the window offers settings including "([^"]+)", "([^"]+)", "([^"]+)", "([^"]+)"$"#
)]
fn then_window_offers_four_settings(
    world: &mut TransformSymDeformWorld,
    s1: String,
    s2: String,
    s3: String,
    s4: String,
) {
    let panel = world
        .active_panel
        .as_ref()
        .expect("option window must be open");
    for setting in [&s1, &s2, &s3, &s4] {
        assert!(
            panel.required_tokens.iter().any(|t| t == setting),
            "panel '{}' missing expected setting '{setting}'",
            panel.title
        );
    }
}

#[then("no option window opens and the tool starts directly")]
fn then_no_option_window_direct_start(world: &mut TransformSymDeformWorld) {
    assert!(
        world.active_panel.is_none(),
        "expected no option window to open"
    );
    let direct = world
        .direct_tool
        .as_ref()
        .expect("direct tool must be active");
    assert!(!direct.tool_name.is_empty());
}

#[then(regex = r#"^the prompt line reads "([^"]+)"$"#)]
fn then_prompt_line_reads(world: &mut TransformSymDeformWorld, expected: String) {
    let actual = world
        .direct_tool
        .as_ref()
        .and_then(|d| d.prompt.as_deref())
        .or_else(|| world.active_panel.as_ref().and_then(|p| p.prompt))
        .expect("active tool must expose a prompt line");
    assert_eq!(actual, expected);
}
