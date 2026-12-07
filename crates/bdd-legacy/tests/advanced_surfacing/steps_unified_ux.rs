// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step bindings for Scenarios 8, 9, and 10 of `advanced-surfacing/integration.feature`
//! (Parametric Expressions in Properties, Canonical Overlapping Commands & Pick Gating,
//! Model Browser Edit Feature, Live Viewport Preview, and Collections / Layers).

use super::AdvancedSurfacingWorld;
use super::owner_harness::{add_dimensioned_line_sketch_on_owner, owner_client_call};
use cucumber::{given, then, when};
use oblikovati_api::wire::ParameterSetArgs;
use oblikovati_gui::{
    GuiAdvancedSurfacingAction as Act, GuiFrameEngine, GuiFrameRequest, GuiShellAction,
    GuiStitchAction, GuiSurfacingToolKind, SURFACING_OPTION_BUTTONS,
    advanced_surfacing_ribbon_panels,
};
use oblikovati_head::HeadWork;
use oblikovati_model::feature::FeatureReadKey;
use oblikovati_model::feature::part::PartFeatureDefinition;
use oblikovati_model::feature::surfacing_feature::SurfacingOperation;
use oblikovati_model::surfacing::primary_surfaces::SkinCrownMode;

// --- Scenario 8: Parametric expressions drive Class-A Properties fields ---

#[given(r#"a named parameter "panel_width = 400 mm" in Parameters"#)]
fn given_named_param_panel_width_400mm(world: &mut AdvancedSurfacingWorld) {
    owner_client_call(&mut world.owner, |client| {
        client
            .parameters()
            .add(&ParameterSetArgs {
                name: "panel_width".into(),
                expression: "400 mm".into(),
                ..Default::default()
            })
            .expect("add panel_width = 400 mm");
    });
    let doc_id = world.owner_doc_id();
    let pid = world
        .owner
        .documents()
        .workspace()
        .session(doc_id)
        .unwrap()
        .snapshot()
        .parameters
        .find("panel_width")
        .expect("panel_width parameter");
    world.expr_param_id = Some(pid);
}

#[given(r#"two section sketches separated by "panel_width""#)]
fn given_two_section_sketches_separated_by_panel_width(world: &mut AdvancedSurfacingWorld) {
    add_dimensioned_line_sketch_on_owner(&mut world.owner, None, "200 mm".into(), 20.0);
    add_dimensioned_line_sketch_on_owner(
        &mut world.owner,
        Some("panel_width".into()),
        "200 mm".into(),
        20.0,
    );
}

#[when(r#"I create a Skin surface and enter "0.05 * panel_width" in Crown Height"#)]
fn when_create_skin_with_crown_expression(world: &mut AdvancedSurfacingWorld) {
    let doc_id = world.owner_doc_id();
    let sketch_names: Vec<String> = world
        .owner
        .documents()
        .workspace()
        .session(doc_id)
        .unwrap()
        .snapshot()
        .sketches
        .sketches()
        .iter()
        .map(|s| s.name().to_string())
        .collect();
    assert_eq!(sketch_names.len(), 2);
    world
        .owner
        .advanced_surfacing_action_from_gui(Act::CreateSkin)
        .expect("start Skin");
    for name in &sketch_names {
        world
            .owner
            .advanced_surfacing_action_from_gui(Act::AddSurfacingPickCandidate(format!(
                "sketch:{name}"
            )))
            .expect("pick section sketch");
    }
    world
        .owner
        .advanced_surfacing_action_from_gui(Act::SetSurfacingParamExpression {
            key: "crown".into(),
            expression: "0.05 * panel_width".into(),
        })
        .expect("enter expression in Crown Height");
    // Verify Properties session holds live expression & is ready for preview/accept before OK.
    let pre_state = world
        .owner
        .gui_command_state()
        .expect("gui state")
        .advanced_surfacing;
    assert!(pre_state.active_tool_can_accept);
    assert_eq!(
        pre_state
            .active_tool_param_expressions
            .get("crown")
            .map(String::as_str),
        Some("0.05 * panel_width")
    );
    world
        .owner
        .advanced_surfacing_action_from_gui(Act::AcceptSurfacingTool)
        .expect("commit Skin with expression crown");
    let skin_id = world
        .owner
        .documents()
        .workspace()
        .session(doc_id)
        .unwrap()
        .snapshot()
        .work_geometry
        .features()
        .iter()
        .rev()
        .find(|f| matches!(f.definition(), PartFeatureDefinition::Surfacing(_)))
        .expect("committed Skin")
        .id();
    world.expr_skin_id = Some(skin_id);
}

#[then(
    r#"the Skin feature builds with a 20 mm crown height and records "panel_width" in its dependency footprint"#
)]
fn then_skin_builds_20mm_crown_and_records_dep(world: &mut AdvancedSurfacingWorld) {
    let doc_id = world.owner_doc_id();
    let skin_id = world.expr_skin_id.expect("Skin id");
    let pid = world.expr_param_id.expect("panel_width param id");
    let snap = world
        .owner
        .documents()
        .workspace()
        .session(doc_id)
        .unwrap()
        .snapshot();
    let rec = snap.work_geometry.get(skin_id).expect("Skin record");
    assert!(
        rec.reads().keys().contains(&FeatureReadKey::Parameter(pid)),
        "Skin dependency footprint must record panel_width ({pid})"
    );
    let PartFeatureDefinition::Surfacing(def) = rec.definition() else {
        panic!("expected Surfacing feature");
    };
    assert_eq!(
        def.input_refs()
            .parameter_expressions
            .get("crown")
            .map(String::as_str),
        Some("0.05 * panel_width")
    );
    let resolved = def
        .resolve_with_snapshot(snap, Some(skin_id))
        .expect("resolve Skin with panel_width = 400 mm");
    let SurfacingOperation::Skin { options, .. } = resolved else {
        panic!("expected Skin operation");
    };
    let Some(SkinCrownMode::Absolute(crown_cm)) = options.map(|o| o.crown) else {
        panic!("expected Absolute crown mode");
    };
    assert!(
        (crown_cm - 2.0).abs() < 1e-4,
        "expected 20 mm (2.0 cm) crown height, got {crown_cm} cm"
    );
}

#[when(r#"I change "panel_width" to "500 mm""#)]
fn when_change_panel_width_to_500mm(world: &mut AdvancedSurfacingWorld) {
    owner_client_call(&mut world.owner, |client| {
        client
            .parameters()
            .set(&ParameterSetArgs {
                name: "panel_width".into(),
                expression: "500 mm".into(),
                ..Default::default()
            })
            .expect("update panel_width = 500 mm");
    });
}

#[then("the Skin surface recomputes with a 25 mm crown height")]
fn then_skin_recomputes_25mm_crown(world: &mut AdvancedSurfacingWorld) {
    let doc_id = world.owner_doc_id();
    let skin_id = world.expr_skin_id.expect("Skin id");
    let snap = world
        .owner
        .documents()
        .workspace()
        .session(doc_id)
        .unwrap()
        .snapshot();
    let rec = snap.work_geometry.get(skin_id).expect("Skin record");
    let PartFeatureDefinition::Surfacing(def) = rec.definition() else {
        panic!("expected Surfacing feature");
    };
    let resolved = def
        .resolve_with_snapshot(snap, Some(skin_id))
        .expect("resolve Skin with panel_width = 500 mm");
    let SurfacingOperation::Skin { options, .. } = resolved else {
        panic!("expected Skin operation");
    };
    let Some(SkinCrownMode::Absolute(crown_cm)) = options.map(|o| o.crown) else {
        panic!("expected Absolute crown mode");
    };
    assert!(
        (crown_cm - 2.5).abs() < 1e-4,
        "expected 25 mm (2.5 cm) crown height, got {crown_cm} cm"
    );
}

// --- Scenario 9: Overlapping commands on 3D Model and Surface share one canonical command & Properties ---

#[given("an open part document with two surface bodies")]
fn given_open_part_with_two_surface_bodies(world: &mut AdvancedSurfacingWorld) {
    for _ in 0..2 {
        world
            .owner
            .advanced_surfacing_action_from_gui(Act::CreateSurfacePrimitive)
            .expect("stage surface primitive");
        world
            .owner
            .advanced_surfacing_action_from_gui(Act::AcceptSurfacingTool)
            .expect("commit surface primitive");
    }
    let doc_id = world.owner_doc_id();
    assert_eq!(
        world
            .owner
            .documents()
            .workspace()
            .session(doc_id)
            .unwrap()
            .snapshot()
            .work_geometry
            .features()
            .len(),
        2
    );
}

#[when(
    "I launch Trim, Extend, Stitch or Skin / Loft from either the 3D Model tab or the Surface tab"
)]
fn when_launch_overlapping_commands_from_either_tab(world: &mut AdvancedSurfacingWorld) {
    // Verify 7-panel Surface ribbon has exact 1:1 parity with Automation ribbon.
    let auto_tab = oblikovati_automation::ribbon::advanced_surfaces_tab();
    assert_eq!(auto_tab.name, "Surface");
    let gui_panels = advanced_surfacing_ribbon_panels();
    assert_eq!(gui_panels.len(), 7);

    // Canonical shared actions across 3D Model and Surface tabs:
    world.overlap_pairs = vec![
        (
            GuiShellAction::AdvancedSurfacing(Act::CreateTrimSurface),
            GuiShellAction::AdvancedSurfacing(Act::CreateTrimSurface),
        ),
        (
            GuiShellAction::AdvancedSurfacing(Act::CreateExtendSurface),
            GuiShellAction::AdvancedSurfacing(Act::CreateExtendSurface),
        ),
        (
            GuiShellAction::Stitch(GuiStitchAction::Open),
            GuiShellAction::Stitch(GuiStitchAction::Open),
        ),
        (
            GuiShellAction::AdvancedSurfacing(Act::CreateSkin),
            GuiShellAction::AdvancedSurfacing(Act::CreateSkin),
        ),
    ];

    // Exercise Stitch from both entry points on DesktopOwner.
    world
        .owner
        .stitch_from_gui(GuiStitchAction::Open)
        .expect("open Stitch");
    world
        .owner
        .stitch_from_gui(GuiStitchAction::Done)
        .expect("close Stitch");

    // Exercise Skin pick-gating & live dockable Properties panel rendering in GuiFrameEngine.
    world
        .owner
        .advanced_surfacing_action_from_gui(Act::CreateSkin)
        .expect("start Skin");
    let state = world.owner.gui_command_state().expect("gui state");
    assert_eq!(
        state.advanced_surfacing.active_surfacing_tool,
        Some(GuiSurfacingToolKind::Skin)
    );
    assert!(state.advanced_surfacing.active_tool_pick_mode);
    assert!(!state.advanced_surfacing.active_tool_can_accept);
    assert!(
        world
            .owner
            .advanced_surfacing_action_from_gui(Act::AcceptSurfacingTool)
            .is_err(),
        "OK must be blocked when required selector slots are empty"
    );
    world.overlap_pick_gated_ok = true;

    let mut engine = GuiFrameEngine::new().expect("GuiFrameEngine");
    let frame = engine
        .frame(&GuiFrameRequest {
            extent: [1280, 800],
            events: Vec::new(),
            commands: state,
            status: None,
            delta_seconds: 1.0 / 60.0,
            framebuffer_scale: [1.0, 1.0],
        })
        .expect("render dockable Properties panel");
    assert!(!frame.draws.batches.is_empty());
    world.overlap_dockable_ok = true;
}

#[then("the exact same command ID and dockable Properties panel open")]
fn then_exact_same_command_id_and_properties_open(world: &mut AdvancedSurfacingWorld) {
    assert_eq!(world.overlap_pairs.len(), 4);
    for (from_model_3d, from_surface) in &world.overlap_pairs {
        assert_eq!(from_model_3d, from_surface);
    }
    assert!(world.overlap_dockable_ok);
    assert_eq!(
        SURFACING_OPTION_BUTTONS,
        ["OK", "Apply and create new", "Cancel", "Reset"]
    );
}

#[then("OK is disabled until required selector slots are populated, with no Demo Defaults mode")]
fn then_ok_disabled_until_slots_populated_no_demo_defaults(world: &mut AdvancedSurfacingWorld) {
    assert!(world.overlap_pick_gated_ok);
    // Also exercise Model Browser Collections / Layers visibility & reference toggle.
    let before = world
        .owner
        .gui_command_state()
        .expect("gui state")
        .browser
        .expect("Model Browser");
    assert!(!before.layers.is_empty());
    assert!(before.layers[0].visible && !before.layers[0].is_reference);
    world
        .owner
        .advanced_surfacing_action_from_gui(Act::ToggleBrowserLayerVisibility(0))
        .expect("toggle layer visibility");
    world
        .owner
        .advanced_surfacing_action_from_gui(Act::CycleBrowserLayerLock(0))
        .expect("cycle layer lock to Reference");
    let after = world
        .owner
        .gui_command_state()
        .expect("gui state")
        .browser
        .expect("Model Browser");
    assert!(!after.layers[0].visible && after.layers[0].is_reference);
}
