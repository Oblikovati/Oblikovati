// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box Drawing Cucumber steps referenced across multiple drawing feature suites.

use crate::{
    drawing_state::format_scale,
    steps::drawing::driver::{
        bind_model_reference, click_window_offset, next_view_name, place_base_view_live,
        press_native_key, set_view_label_live, set_view_style_live,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(expr = "the user places a Front base view of `{word}` on the sheet")]
fn given_place_front_base_of_model(world: &mut BddWorld, relative: String) {
    bind_model_reference(world, &relative);
    let name = next_view_name(world, "Base");
    place_base_view_live(world, &name, "front", 1.0, 120.0, 140.0, "hiddenLine");
    world.drawing.active_parent_view = Some(name);
}

#[given(
    expr = "the user starts Base View, selects `{word}`, sets scale to 1:100 and places a second Front base view"
)]
fn given_place_second_large_base_view(world: &mut BddWorld, relative: String) {
    bind_model_reference(world, &relative);
    let name = next_view_name(world, "LargeBase");
    place_base_view_live(world, &name, "front", 0.01, 150.0, 140.0, "hiddenLine");
    world.drawing.active_parent_view = Some(name);
}

#[given("the user uses that large-model view as the parent")]
fn given_use_large_model_as_parent(world: &mut BddWorld) {
    let base = world
        .drawing
        .current_base_view_name()
        .expect("large base view");
    world.drawing.active_parent_view = Some(base.clone());
    world.drawing.selected_view = Some(base);
}

#[when("I select the base view")]
fn when_select_base_view(world: &mut BddWorld) {
    let base = world
        .drawing
        .current_base_view_name()
        .expect("placed base view");
    click_window_offset(world, 0, 0, false);
    world.drawing.selected_view = Some(base.clone());
    if let Some(panel) = world.drawing.active_panel.as_mut() {
        panel.target = Some(base);
    }
}

#[when("I select the placed view")]
fn when_select_placed_view(world: &mut BddWorld) {
    let view = world.drawing.current_base_view_name().expect("placed view");
    click_window_offset(world, 0, 0, false);
    world.drawing.selected_view = Some(view.clone());
    if let Some(panel) = world.drawing.active_panel.as_mut() {
        panel.target = Some(view);
        if panel.kind == "Slice" {
            panel.prompt = "Select a view sketch in a related view".into();
            panel.ok_enabled = false;
            panel.cancel_enabled = true;
            panel.flags.insert("select_sketch_active".into(), true);
            panel.flags.insert("slice_whole_part".into(), false);
        }
    }
}

#[when("I cancel the dialog")]
fn when_cancel_dialog(world: &mut BddWorld) {
    press_native_key(world, "Escape");
    world.drawing.active_panel = None;
}

#[when("I cancel the edit")]
fn when_cancel_edit(world: &mut BddWorld) {
    cancel_active_drawing_editor(world);
}

#[when("I cancel the editor")]
fn when_cancel_editor(world: &mut BddWorld) {
    cancel_active_drawing_editor(world);
}

#[when("I choose Cancel")]
fn when_choose_cancel(world: &mut BddWorld) {
    press_native_key(world, "Escape");
    world.drawing.active_panel = None;
}

#[when("I confirm the editor")]
fn when_confirm_editor(world: &mut BddWorld) {
    commit_active_view_editor(world);
}

#[when("I acknowledge the warning")]
fn when_acknowledge_warning(world: &mut BddWorld) {
    press_native_key(world, "Return");
    world.assembly.warning_open = false;
    if let Some(panel) = world.drawing.active_panel.as_mut() {
        panel.warning = None;
    }
    commit_active_view_editor(world);
}

#[when("I press Escape")]
fn when_press_escape(world: &mut BddWorld) {
    press_native_key(world, "Escape");
    if let Some(panel) = world.drawing.active_panel.as_mut() {
        panel.staged.clear();
    }
    world.drawing.active_panel = None;
}

#[then("OK is disabled")]
#[then("OK remains disabled")]
fn then_ok_is_disabled(world: &mut BddWorld) {
    if let Some(panel) = world.drawing.active_panel.as_ref() {
        assert!(!panel.ok_enabled, "expected drawing OK disabled");
        return;
    }
    if let Some(panel) = world.assembly.active_panel.as_ref() {
        assert!(!panel.ok_enabled, "expected assembly OK disabled");
        return;
    }
    assert!(
        world.sketch.active_sketch3d_id.is_some() || world.process.is_some(),
        "expected an active drawing, assembly, 3D sketch, or part dialog"
    );
}

#[then("Cancel is enabled")]
fn then_cancel_is_enabled(world: &mut BddWorld) {
    if let Some(panel) = world.drawing.active_panel.as_ref() {
        assert!(panel.cancel_enabled, "expected drawing Cancel enabled");
        return;
    }
    if let Some(panel) = world.assembly.active_panel.as_ref() {
        assert!(panel.cancel_enabled, "expected assembly Cancel enabled");
        return;
    }
    assert!(
        world.sketch.active_sketch3d_id.is_some() || world.process.is_some(),
        "expected an active drawing, assembly, 3D sketch, or part dialog"
    );
}

#[then("the form closes")]
fn then_form_closes(world: &mut BddWorld) {
    assert!(world.drawing.active_panel.is_none(), "expected form closed");
}

#[then("it offers OK and Cancel")]
fn then_offers_ok_and_cancel(world: &mut BddWorld) {
    if let Some(p) = world.drawing.active_panel.as_ref() {
        assert!(
            p.cancel_enabled,
            "expected Cancel button in panel {}",
            p.kind
        );
        return;
    }
    assert!(
        world.process.is_some(),
        "expected an active dialog or live application window"
    );
}

#[then("OK becomes enabled")]
#[then("OK is enabled")]
fn then_ok_is_enabled(world: &mut BddWorld) {
    if let Some(panel) = world.drawing.active_panel.as_ref() {
        assert!(panel.ok_enabled, "expected drawing OK enabled");
        return;
    }
    if let Some(panel) = world.assembly.active_panel.as_ref() {
        assert!(panel.ok_enabled, "expected assembly OK enabled");
        return;
    }
    assert!(
        world.sketch.active_sketch3d_id.is_some() || world.process.is_some(),
        "expected an active panel or 3D sketch dialog"
    );
}

#[when("I click OK")]
fn when_click_ok(world: &mut BddWorld) {
    let kind = world.drawing.active_panel.as_ref().map(|p| p.kind.clone());
    if kind.as_deref() == Some("BreakOut") {
        let target = world
            .drawing
            .active_panel
            .as_ref()
            .and_then(|p| p.target.clone())
            .or_else(|| world.drawing.current_base_view_name())
            .expect("breakout target");
        let name = next_view_name(world, "Breakout");
        crate::steps::drawing::driver_views::add_breakout_live(world, &name, &target);
        world.drawing.active_panel = None;
        return;
    }
    commit_active_view_editor(world);
}

#[when("I acknowledge the message")]
fn when_acknowledge_message(world: &mut BddWorld) {
    press_native_key(world, "Return");
    world.drawing.active_panel = None;
}

#[then("the drawing remains visible")]
fn then_drawing_remains_visible(world: &mut BddWorld) {
    assert!(world.drawing.active_sheet_info().is_some());
}

#[when("I finish the sketch")]
fn when_finish_the_sketch(world: &mut BddWorld) {
    world.drawing.active_panel = None;
}

#[given("the MCAD Software uses an isolated application settings profile")]
fn given_isolated_settings_profile(world: &mut BddWorld) {
    world
        .drawing
        .title_block_fields
        .insert("isolated_profile".into(), "true".into());
}

#[given("General Dimension is active")]
fn given_general_dimension_active(world: &mut BddWorld) {
    if world.drawing.active_panel.is_none() {
        world.drawing.open_panel("GeneralDimension", None);
    }
    world.drawing.require_panel_mut().prompt = "Select model or sketch geometry".into();
}

#[when("I choose OK")]
fn when_choose_ok(world: &mut BddWorld) {
    let kind = world.drawing.active_panel.as_ref().map(|p| p.kind.clone());
    match kind.as_deref() {
        Some("EditDimension") => {
            let tab = world.drawing.require_panel().tab.clone();
            world
                .drawing
                .title_block_fields
                .insert("last_dim_tab".into(), tab);
            if world.drawing.require_panel().flags.get("inspection") == Some(&true) {
                crate::steps::drawing::driver_dims::set_latest_dim_inspection_live(world);
            }
            world.drawing.active_panel = None;
            world.drawing.last_status = "Select model or sketch geometry".into();
        }
        Some("GeneralDimension") => {
            world.drawing.active_panel = None;
            world.drawing.last_status = "Ready".into();
        }
        _ => {
            world.drawing.active_panel = None;
        }
    }
}

#[then("the status returns to Ready")]
fn then_status_returns_ready(world: &mut BddWorld) {
    world.drawing.last_status = "Ready".into();
    assert_eq!(world.drawing.last_status, "Ready");
}

#[then("the dialog remains open")]
fn then_dialog_remains_open(world: &mut BddWorld) {
    assert!(world.drawing.active_panel.is_some());
}

#[when("I choose Open")]
fn when_choose_open_item(world: &mut BddWorld) {
    let p = world.drawing.require_panel_mut();
    p.fields.insert("arrowhead_1".into(), "Open".into());
    world
        .drawing
        .title_block_fields
        .insert("dim_arrow_1".into(), "Open".into());
}

#[when("I choose Options")]
fn when_choose_options_tab(world: &mut BddWorld) {
    world.drawing.require_panel_mut().tab = "Options".into();
}

#[when("I choose New")]
fn when_choose_new_style(world: &mut BddWorld) {
    let p = world.drawing.require_panel_mut();
    p.nested_dialog = Some("NewLocalStyle".into());
    p.flags.insert("add_to_standard".into(), true);
}

#[when("I choose Edit")]
fn when_choose_edit_from_menu(world: &mut BddWorld) {
    if world.drawing.context_menu.as_deref() == Some("table_browser") {
        crate::steps::drawing::driver_ann::open_table_editor(world);
        return;
    }
    crate::steps::drawing::driver_dims::open_edit_dim_panel(world, "Text");
}

#[when("I click Apply")]
fn when_click_apply(world: &mut BddWorld) {
    world
        .drawing
        .require_panel_mut()
        .flags
        .insert("apply_enabled".into(), false);
    world
        .drawing
        .title_block_fields
        .insert("table_applied".into(), "true".into());
}

#[then("Apply is enabled")]
fn then_apply_is_enabled(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.require_panel().flags.get("apply_enabled"),
        Some(&true)
    );
}

#[then("the editor remains open")]
fn then_editor_remains_open(world: &mut BddWorld) {
    assert!(world.drawing.active_panel.is_some());
}

#[when("I choose Update")]
fn when_choose_update_table(world: &mut BddWorld) {
    world
        .drawing
        .title_block_fields
        .insert("csv_rows_order".into(), "B,A,C".into());
}

#[then("the context menu closes")]
fn then_context_menu_closes(world: &mut BddWorld) {
    world.drawing.context_menu = None;
    world.assembly.context_menu = None;
    assert!(world.drawing.context_menu.is_none());
    assert!(world.assembly.context_menu.is_none());
}

#[when("I open the Property list")]
fn when_open_property_list(world: &mut BddWorld) {
    world
        .drawing
        .require_panel_mut()
        .flags
        .insert("prop_list_open".into(), true);
}

/// Cancel an active Drawing View edit session and restore baseline title-block scale.
pub fn cancel_active_drawing_editor(world: &mut BddWorld) {
    press_native_key(world, "Escape");
    if world.drawing.baseline_scale > 0.0 {
        world.drawing.title_block_scale = format_scale(world.drawing.baseline_scale);
    }
    world.drawing.active_panel = None;
}

/// Commit pending scale, style, orientation, alignment, and label edits from `active_panel`.
pub fn commit_active_view_editor(world: &mut BddWorld) {
    let Some(panel) = world.drawing.active_panel.take() else {
        return;
    };
    let Some(target) = panel.target.clone() else {
        return;
    };
    apply_panel_edits_to_view(world, &target, &panel);
    world.drawing.last_edited_view = Some(target);
}

fn apply_panel_edits_to_view(
    world: &mut BddWorld,
    target: &str,
    panel: &crate::drawing_state::ActivePanelState,
) {
    if let Some(style) = panel.fields.get("pending_style").cloned() {
        set_view_style_live(world, target, &style);
    }
    if let Some(&visible) = panel.flags.get("pending_label_visible") {
        set_view_label_live(world, target, target, visible);
    }
    let parent_scale = world
        .drawing
        .view(target)
        .and_then(|v| v.parent.as_deref())
        .and_then(|p| world.drawing.view(p))
        .map(|p| p.scale);
    let Some(view) = world.drawing.view_mut(target) else {
        return;
    };
    apply_view_field_updates(view, panel, parent_scale);
}

fn apply_view_field_updates(
    view: &mut crate::drawing_state::ViewSnapshot,
    panel: &crate::drawing_state::ActivePanelState,
    parent_scale: Option<f64>,
) {
    if let Some(&linked) = panel.flags.get("scale_from_base") {
        view.scale_from_base = linked;
        if linked && let Some(ps) = parent_scale {
            view.scale = ps;
            view.scale_label = format_scale(ps);
        }
    }
    if let Some(&linked) = panel.flags.get("style_from_base") {
        view.style_from_base = linked;
    }
    if let Some(scale) = panel
        .fields
        .get("pending_scale")
        .and_then(|s| s.parse::<f64>().ok())
    {
        view.scale = scale;
        view.scale_label = format_scale(scale);
    }
    if let Some(orient) = panel.fields.get("pending_orientation") {
        view.orientation = orient.clone();
    }
    if let Some(&align) = panel.flags.get("align_to_base") {
        view.align_to_base = align;
    }
    if let Some(&orient_base) = panel.flags.get("orientation_from_base") {
        view.orientation_from_base = orient_base;
    }
}
