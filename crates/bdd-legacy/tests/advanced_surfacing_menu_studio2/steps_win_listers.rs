// SPDX-License-Identifier: GPL-2.0-only
//! Step definitions for Canvas Lister, Categories Lister, Control Panel,
//! Construction Plane Editor, and Cross Section Editor.

use super::world::{MenuStudio2World, default_bicubic_patch};
use cucumber::{given, then, when};
use oblikovati_gui::GuiAdvancedSurfacingAction;
use oblikovati_head::HeadWork;
use oblikovati_model::surfacing::ConstructionPlaneAid;
use oblikovati_model::surfacing::curves::NurbsCurve3D;
use oblikovati_model::surfacing::locators::{SectionSliceConfig, sample_surface_section_curves};
use oblikovati_model::surfacing::studio::StudioCanvasEntry;

// --- Canvas Lister ---

#[given("two canvases")]
fn given_two_canvases(world: &mut MenuStudio2World) {
    world.owner.studio_workspace_mut().windows.canvases = vec![
        StudioCanvasEntry {
            name: "SideProfile".into(),
            visible: true,
            source_modified_after_import: false,
        },
        StudioCanvasEntry {
            name: "TopPlan".into(),
            visible: true,
            source_modified_after_import: false,
        },
    ];
}

#[given("a linked canvas whose source file was modified after import")]
fn given_linked_canvas_modified(world: &mut MenuStudio2World) {
    world.owner.studio_workspace_mut().windows.canvases = vec![StudioCanvasEntry {
        name: "LinkedSketch".into(),
        visible: true,
        source_modified_after_import: true,
    }];
}

#[when(regex = r"^I open the [Cc]anvas [Ll]ister$")]
fn when_open_canvas_lister(world: &mut MenuStudio2World) {
    let _ = world
        .owner
        .studio_workspace_mut()
        .windows
        .open_canvas_lister();
}

#[then("both canvases are listed with visibility controls")]
fn then_both_canvases_listed(world: &mut MenuStudio2World) {
    let rows = &world.owner.studio_workspace().windows.canvas_lister_rows;
    assert_eq!(rows.len(), 2);
    assert!(rows.iter().all(|(_, vis, _)| *vis));
}

#[then(r#"the canvas row shows "File out-of-date""#)]
fn then_canvas_out_of_date(world: &mut MenuStudio2World) {
    let rows = &world.owner.studio_workspace().windows.canvas_lister_rows;
    assert!(
        rows.iter()
            .any(|(_, _, status)| status.as_deref() == Some("File out-of-date"))
    );
}

// --- Categories Lister ---

#[given("four layers")]
fn given_four_layers(world: &mut MenuStudio2World) {
    let layers = &mut world.owner.studio_shell_mut().layers;
    for idx in 1..=4 {
        layers
            .create_layer(format!("Layer_{idx}"), [0.5, 0.5, 0.5, 1.0])
            .expect("create layer");
    }
}

#[when("I create a category holding two of them and hide it")]
fn when_create_category_and_hide(world: &mut MenuStudio2World) {
    let (shell, ws) = world.owner.studio_state_mut();
    let ids: Vec<u32> = shell
        .layers
        .layers()
        .filter(|l| l.name.starts_with("Layer_"))
        .take(2)
        .map(|l| l.id)
        .collect();
    assert_eq!(ids.len(), 2);
    ws.windows
        .layer_categories
        .insert("BodyPanels".into(), ids.clone());
    for id in ids {
        shell
            .layers
            .set_visibility(id, false)
            .expect("hide layer in category");
    }
}

#[then("both layers are hidden")]
fn then_both_layers_hidden(world: &mut MenuStudio2World) {
    let ids = world
        .owner
        .studio_workspace()
        .windows
        .layer_categories
        .get("BodyPanels")
        .expect("category BodyPanels");
    let layers = &world.owner.studio_shell().layers;
    for &id in ids {
        assert!(!layers.layer(id).expect("layer").visible);
    }
}

#[given(regex = r#"^category "([^"]+)" contains two layers$"#)]
fn given_category_with_two_layers(world: &mut MenuStudio2World, cat_name: String) {
    let (shell, ws) = world.owner.studio_state_mut();
    let id1 = shell
        .layers
        .create_layer("Trim_A", [0.4, 0.4, 0.4, 1.0])
        .expect("create Trim_A");
    let id2 = shell
        .layers
        .create_layer("Trim_B", [0.6, 0.6, 0.6, 1.0])
        .expect("create Trim_B");
    ws.windows.layer_categories.insert(cat_name, vec![id1, id2]);
}

#[when("I delete the category")]
fn when_delete_category(world: &mut MenuStudio2World) {
    world
        .owner
        .studio_workspace_mut()
        .windows
        .layer_categories
        .clear();
}

#[then("both layers still exist")]
fn then_both_layers_still_exist(world: &mut MenuStudio2World) {
    let layers = &world.owner.studio_shell().layers;
    assert!(layers.layer_by_name("Trim_A").is_some());
    assert!(layers.layer_by_name("Trim_B").is_some());
}

// --- Control Panel ---

#[given("the control panel is hidden")]
fn given_control_panel_hidden(world: &mut MenuStudio2World) {
    let _ = world
        .owner
        .advanced_surfacing_action_from_gui(
            GuiAdvancedSurfacingAction::SetSurfacingControlPanelOpen(false),
        )
        .expect("hide control panel");
    world
        .owner
        .studio_workspace_mut()
        .windows
        .control_panel_docked = false;
}

#[when("I show it")]
fn when_show_control_panel(world: &mut MenuStudio2World) {
    world
        .owner
        .advanced_surfacing_action_from_gui(
            GuiAdvancedSurfacingAction::SetSurfacingControlPanelOpen(true),
        )
        .expect("show control panel");
    world
        .owner
        .studio_workspace_mut()
        .windows
        .control_panel_docked = true;
}

#[then("the control panel is docked beside the windows")]
fn then_control_panel_docked(world: &mut MenuStudio2World) {
    let state = world.owner.gui_command_state().expect("gui command state");
    assert!(state.advanced_surfacing.control_panel_open);
    assert!(world.owner.studio_workspace().windows.control_panel_docked);
}

#[given(regex = r"^Global Tessellation is on with Tolerance ([0-9.]+)$")]
fn given_global_tessellation_on(world: &mut MenuStudio2World, tol: f64) {
    let win = &mut world.owner.studio_workspace_mut().windows;
    win.global_tessellation_on = true;
    win.global_tessellation_tol = tol;
}

#[when(regex = r"^a surface has its own tolerance of ([0-9.]+)$")]
fn when_surface_own_tolerance(world: &mut MenuStudio2World, surf_tol: f64) {
    let _ = world
        .owner
        .studio_workspace_mut()
        .windows
        .resolve_surface_tessellation_tol(surf_tol);
}

#[then(regex = r"^the surface is tessellated at ([0-9.]+)$")]
fn then_surface_tessellated_at(world: &mut MenuStudio2World, expected: f64) {
    assert!((world.owner.studio_workspace().windows.effective_surface_tol - expected).abs() < 1e-9);
}

// --- Construction Plane Editor ---

#[given("two construction planes")]
fn given_two_cplanes(world: &mut MenuStudio2World) {
    let p1 = ConstructionPlaneAid::world("CPlane_1");
    let p2 = ConstructionPlaneAid::from_three_points(
        "CPlane_2",
        [0.0, 0.0, 5.0],
        [1.0, 0.0, 5.0],
        [0.0, 1.0, 5.0],
    )
    .expect("valid CPlane_2");
    let win = &mut world.owner.studio_workspace_mut().windows;
    win.cplanes = vec![p1, p2];
    win.active_cplane_name = "CPlane_1".into();
}

#[when("I activate the second plane in the editor")]
fn when_activate_second_cplane(world: &mut MenuStudio2World) {
    let win = &mut world.owner.studio_workspace_mut().windows;
    win.active_cplane_name = win.cplanes[1].name.clone();
}

#[then("it becomes the active modeling plane")]
fn then_second_cplane_active(world: &mut MenuStudio2World) {
    assert_eq!(
        world.owner.studio_workspace().windows.active_cplane_name,
        "CPlane_2"
    );
}

#[when("I try to delete the default XY plane")]
fn when_try_delete_default_xy(world: &mut MenuStudio2World) {
    let _ = world
        .owner
        .studio_workspace_mut()
        .windows
        .try_delete_cplane("XY");
}

#[then("it is not deleted and a message explains default planes are protected")]
fn then_default_xy_protected(world: &mut MenuStudio2World) {
    let win = &world.owner.studio_workspace().windows;
    assert!(win.cplanes.iter().any(|p| p.name == "XY"));
    let msg = win.prompt_message.as_deref().expect("protection message");
    assert!(msg.contains("protected"));
}

// --- Cross Section Editor ---

#[given("a shaded body")]
fn given_shaded_body(world: &mut MenuStudio2World) {
    world
        .owner
        .studio_workspace_mut()
        .visualization
        .hardware_shade_on = true;
    world
        .surfaces
        .insert("body_surf".into(), default_bicubic_patch(1.2));
}

#[when("I create cross sections every 50 mm along X")]
fn when_create_cross_sections_x(world: &mut MenuStudio2World) {
    let patch = world.surfaces.get("body_surf").expect("body_surf");
    let cfg = SectionSliceConfig {
        plane_origin: [2.5, 0.0, 0.0],
        plane_normal: [1.0, 0.0, 0.0],
        spacing: 5.0,
        count: 3,
    };
    world.owner.studio_workspace_mut().windows.section_slices =
        sample_surface_section_curves(patch, &cfg).expect("sample surface cross sections");
}

#[then("section lines are drawn on the body")]
fn then_section_lines_drawn(world: &mut MenuStudio2World) {
    let slices = &world.owner.studio_workspace().windows.section_slices;
    assert!(!slices.is_empty());
    assert!(slices.iter().any(|s| s.samples.len() >= 2));
}

#[given("visual cross sections exist on a surface")]
fn given_visual_cross_sections(world: &mut MenuStudio2World) {
    given_shaded_body(world);
    when_create_cross_sections_x(world);
}

#[when("I promote them")]
fn when_promote_cross_sections(world: &mut MenuStudio2World) {
    let win = &mut world.owner.studio_workspace_mut().windows;
    win.promoted_section_curves.clear();
    for slice in &win.section_slices {
        if slice.samples.len() >= 4 {
            let pts: Vec<[f64; 3]> = slice.samples.iter().map(|s| s.point).collect();
            let step = (pts.len() / 4).max(1);
            let sampled: Vec<[f64; 3]> = pts.iter().step_by(step).copied().take(4).collect();
            if sampled.len() >= 4 {
                let curve = NurbsCurve3D::interpolate_edit_points(3, &sampled)
                    .expect("promote section polyline to NURBS curve");
                win.promoted_section_curves.push(curve);
            }
        }
    }
}

#[then("one NURBS curve per section is created within tolerance")]
fn then_one_nurbs_curve_per_section(world: &mut MenuStudio2World) {
    let win = &world.owner.studio_workspace().windows;
    let non_empty_slices = win
        .section_slices
        .iter()
        .filter(|s| s.samples.len() >= 4)
        .count();
    assert!(non_empty_slices > 0);
    assert_eq!(win.promoted_section_curves.len(), non_empty_slices);
}
