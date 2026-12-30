// SPDX-License-Identifier: GPL-2.0-only
//! Context menus and viewport selection toolbars for browser feature and body rows.
use super::super::browser_view::{BrowserBranch, BrowserView, muted_menu_item};
use super::{BODIES_MENU, BODY_MENU, FEATURE_MENU, FeatureCtx, body_visibility, edit, push_choice};
use crate::accessible_controls::AccessibleControls;
use crate::application::model_browser::{browser_root::find_in_window, relationships::RelatedRow};
use crate::declarative::addin_menu;
use crate::{
    GuiBrowserChoice, GuiBrowserFeature, GuiCommandState, GuiFrameRequest, GuiModelBrowser,
    GuiShellAction,
};
use imgui::{Condition, MouseButton, Ui};

#[path = "face_toolbar_placement.rs"]
mod face_toolbar_placement;

const SELECTION_TOOLBAR: &str = "##selection-toolbar";
/// The window has no title bar, thus a screen reader needs its name (#4404).
const SELECTION_TOOLBAR_NAME: &str = "Selection toolbar";
const TOOLBAR_RISE: f32 = 40.;

pub(super) fn feature_menu(
    ctx: &FeatureCtx<'_, '_>,
    feature: &GuiBrowserFeature,
    view: &mut BrowserView,
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(_menu) = ctx.ui.popup_menu(FEATURE_MENU) else {
        return;
    };
    feature_menu_edit_items(ctx, feature, actions);
    ctx.ui.separator();
    feature_menu_property_items(ctx, feature, view, actions);
    ctx.ui.separator();
    feature_menu_tail_items(ctx, feature, view, actions);
}

fn feature_menu_edit_items(
    ctx: &FeatureCtx<'_, '_>,
    feature: &GuiBrowserFeature,
    actions: &mut Vec<GuiShellAction>,
) {
    edit_sketch_row(ctx, feature, actions);
    let edit = GuiShellAction::OpenFeatureEdit(feature.id);
    if menu_enabled(ctx.ui, "Edit Feature", edit.enabled(ctx.state)) {
        actions.push(edit);
    }
    if ctx.ui.menu_row("Show Dimensions") {
        let choice = GuiBrowserChoice::ShowFeatureDimensions(Some(feature.id));
        push_choice(ctx.state, choice, actions);
    }
}

fn menu_enabled(ui: &Ui, label: &str, enabled: bool) -> bool {
    ui.menu_row_config(label).enabled(enabled).build()
}

fn menu_selected(ui: &Ui, label: &str, selected: bool) -> bool {
    ui.menu_row_config(label).selected(selected).build()
}

fn feature_menu_property_items(
    ctx: &FeatureCtx<'_, '_>,
    feature: &GuiBrowserFeature,
    view: &mut BrowserView,
    actions: &mut Vec<GuiShellAction>,
) {
    muted_menu_item(ctx.ui, "Copy");
    edit::feature_delete_menu_item(ctx.ui, ctx.state, feature, actions);
    muted_menu_item(ctx.ui, "Measure");
    if ctx.ui.menu_row("Properties") {
        view.feature_properties.request(feature);
    }
    edit::datum_visibility_menu_item(ctx.ui, ctx.state, ctx.browser, feature, actions);
    edit::plane_auto_resize_menu_item(ctx.ui, ctx.state, ctx.browser, feature, actions);
}

fn feature_menu_tail_items(
    ctx: &FeatureCtx<'_, '_>,
    feature: &GuiBrowserFeature,
    view: &mut BrowserView,
    actions: &mut Vec<GuiShellAction>,
) {
    if ctx.ui.menu_row("Expand All Children") {
        view.open_branch(BrowserBranch::Feature(feature.id));
    }
    // A feature's direct rows stay; only what sits below them folds, and nothing does yet.
    ctx.ui.menu_row("Collapse All Children");
    ctx.ui.separator();
    if ctx.ui.menu_row("Relationships") {
        view.relationships.request(RelatedRow::Feature(feature.id));
    }
    if ctx.ui.menu_row("Find in Window") {
        find_in_window(view, ctx.ui, actions);
    }
    addin_menu::draw_feature_rows(ctx.ui, ctx.state, feature.kind, actions);
}

pub(super) fn body_menu(
    ctx: &FeatureCtx<'_, '_>,
    body: &crate::GuiBrowserBody,
    view: &mut BrowserView,
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(_menu) = ctx.ui.popup_menu(BODY_MENU) else {
        return;
    };
    if ctx.browser.has_solid(body.feature) && ctx.ui.menu_row("Properties") {
        view.body_properties.request(body.feature);
    }
    if menu_selected(ctx.ui, "Visibility", body.visible) {
        let doc = ctx.state.document.unwrap_or(0);
        actions.push(body_visibility(doc, body, !body.visible));
    }
    addin_menu::draw_addin_rows(ctx.ui, ctx.state, "body", actions);
}

/// A right-click on the Solid Bodies row.
pub(crate) fn bodies_menu(
    ui: &Ui,
    state: &GuiCommandState,
    browser: &GuiModelBrowser,
    view: &mut BrowserView,
    actions: &mut Vec<GuiShellAction>,
) {
    if ui.is_item_hovered() && ui.is_mouse_clicked(MouseButton::Right) {
        ui.open_popup(BODIES_MENU);
    }
    if let Some(_popup) = ui.popup_menu(BODIES_MENU) {
        bodies_visibility_item(ui, state, browser, actions);
        ui.separator();
        bodies_expand_items(ui, view);
    }
}

fn bodies_expand_items(ui: &Ui, view: &mut BrowserView) {
    if ui.menu_row("Expand All Children") {
        view.set_bodies_expansion(true);
    }
    if ui.menu_row("Collapse All Children") {
        view.set_bodies_expansion(false);
    }
}

fn bodies_visibility_item(
    ui: &Ui,
    state: &GuiCommandState,
    browser: &GuiModelBrowser,
    actions: &mut Vec<GuiShellAction>,
) {
    let all_visible = browser.bodies.iter().all(|body| body.visible);
    if ui
        .menu_row_config("Visibility")
        .selected(all_visible)
        .build()
    {
        let doc = state.document.unwrap_or(0);
        for body in &browser.bodies {
            actions.push(body_visibility(doc, body, !all_visible));
        }
    }
}

/// Edit Sketch opens the sketch the feature consumed, when there is one to open.
fn edit_sketch_row(
    ctx: &FeatureCtx<'_, '_>,
    feature: &GuiBrowserFeature,
    actions: &mut Vec<GuiShellAction>,
) {
    let source = consumed_sketch(ctx.browser, feature);
    if menu_enabled(ctx.ui, "Edit Sketch", source.is_some())
        && let Some(sketch) = source
    {
        push_edit_sketch(ctx.state, sketch, actions);
    }
}

fn consumed_sketch(
    browser: &GuiModelBrowser,
    feature: &GuiBrowserFeature,
) -> Option<oblikovati_foundation::DocumentSketchId> {
    browser
        .sketches
        .iter()
        .find(|r| r.consumed_by == Some(feature.id))
        .map(|r| r.id)
}

fn push_edit_sketch(
    state: &GuiCommandState,
    sketch: oblikovati_foundation::DocumentSketchId,
    actions: &mut Vec<GuiShellAction>,
) {
    let document = state.document.unwrap_or(0);
    actions.push(GuiShellAction::EditSketch { document, sketch });
}

/// A small bar over the chosen feature's solid, with what is most often done to it next.
pub(crate) fn selection_toolbar(
    ui: &Ui,
    request: &GuiFrameRequest,
    actions: &mut Vec<GuiShellAction>,
) {
    let commands = &request.commands;
    if has_open_candidates(commands) {
        return;
    }
    if commands.selected_edge_count > 0 {
        return edge_selection_toolbar(ui, request, actions);
    }
    if commands.model_face_chosen {
        return face_selection_toolbar(ui, request, actions);
    }
    if let Some(place) = commands.sketch_item_place {
        return sketch_item_toolbar(ui, request, place, actions);
    }
    feature_selection_toolbar(ui, request, actions);
}

/// The list of the candidates is at the same place, and the bar covered its last rows.
fn has_open_candidates(commands: &GuiCommandState) -> bool {
    let cue = commands.sketch_pick_cue.as_ref();
    cue.is_some_and(|cue| cue.list_open)
}

/// The bar beside a point or a curve of a 3D sketch that is not open.
fn sketch_item_toolbar(
    ui: &Ui,
    request: &GuiFrameRequest,
    place: crate::GuiSketchItemPlace,
    actions: &mut Vec<GuiShellAction>,
) {
    let near = face_toolbar_placement::beside_cue(ui, request, place.pixel);
    let Some((position, pivot)) = near else {
        return;
    };
    selection_toolbar_at(ui, position, pivot, || {
        if crate::widget_abi::button(ui, "Edit 3D Sketch", [0.; 2]) {
            push_edit_sketch(&request.commands, place.sketch, actions);
        }
    });
}

fn feature_selection_toolbar(
    ui: &Ui,
    request: &GuiFrameRequest,
    actions: &mut Vec<GuiShellAction>,
) {
    let commands = &request.commands;
    let Some((browser, feature, corner)) = selected_feature_target(request) else {
        return;
    };
    let ctx = FeatureCtx {
        ui,
        state: commands,
        browser,
    };
    selection_toolbar_window(ui, corner, || {
        draw_feature_toolbar_buttons(&ctx, feature, actions)
    });
}

fn selected_feature_target(
    request: &GuiFrameRequest,
) -> Option<(&GuiModelBrowser, &GuiBrowserFeature, [f32; 2])> {
    let browser = request.commands.browser.as_ref()?;
    let feature = selected_feature_in(browser)?;
    let corner = outline_corner(request)?;
    Some((browser, feature, corner))
}

fn selected_feature_in(browser: &GuiModelBrowser) -> Option<&GuiBrowserFeature> {
    let id = browser.selected_feature?;
    browser.features.iter().find(|r| r.id == id)
}

fn draw_feature_toolbar_buttons(
    ctx: &FeatureCtx<'_, '_>,
    feature: &GuiBrowserFeature,
    actions: &mut Vec<GuiShellAction>,
) {
    edit_sketch_row_button(ctx, feature, actions);
    ctx.ui.same_line();
    let edit = GuiShellAction::OpenFeatureEdit(feature.id);
    let _muted = ctx.ui.begin_disabled(!edit.enabled(ctx.state));
    if crate::widget_abi::button(ctx.ui, "Edit Feature", [0.; 2]) && edit.enabled(ctx.state) {
        actions.push(edit);
    }
}

fn edge_selection_toolbar(ui: &Ui, request: &GuiFrameRequest, actions: &mut Vec<GuiShellAction>) {
    let Some(corner) = outline_corner(request) else {
        return;
    };
    selection_toolbar_window(ui, corner, || {
        let action = GuiShellAction::OpenFillet;
        let disabled = ui.begin_disabled(!action.dispatchable(&request.commands));
        if crate::widget_abi::button(ui, "Fillet", [0.; 2]) {
            actions.push(action);
        }
        drop(disabled);
    });
}

fn face_selection_toolbar(ui: &Ui, request: &GuiFrameRequest, actions: &mut Vec<GuiShellAction>) {
    let anchor = request.commands.face_toolbar_anchor;
    let placement = anchor
        .and_then(|anchor| face_toolbar_placement::near_pick(ui, request, anchor))
        .or_else(|| outline_corner(request).map(|[x, y]| ([x, y - TOOLBAR_RISE], [0.; 2])));
    let Some((position, pivot)) = placement else {
        return;
    };
    selection_toolbar_at(ui, position, pivot, || {
        if crate::widget_abi::button(ui, face_toolbar_placement::ZOOM_LABEL, [0.; 2]) {
            let cmd = crate::GuiViewCommand::ZoomSelected {
                extent: request.extent,
            };
            actions.push(GuiShellAction::ViewCommand(cmd));
        }
    });
}

fn selection_toolbar_window(ui: &Ui, corner: [f32; 2], draw: impl FnOnce()) {
    selection_toolbar_at(ui, [corner[0], corner[1] - TOOLBAR_RISE], [0.; 2], draw);
}

fn selection_toolbar_at(ui: &Ui, position: [f32; 2], pivot: [f32; 2], draw: impl FnOnce()) {
    crate::widget_abi::window_position_with_pivot(ui, position, pivot, Condition::Always);
    ui.window(SELECTION_TOOLBAR)
        .always_auto_resize(true)
        .no_decoration()
        .focus_on_appearing(false)
        .save_settings(false)
        .build(|| {
            let role = crate::GuiAccessibleRole::Toolbar;
            crate::accessibility::record_current_window(ui, role, SELECTION_TOOLBAR_NAME);
            draw();
        });
}

fn edit_sketch_row_button(
    ctx: &FeatureCtx<'_, '_>,
    feature: &GuiBrowserFeature,
    actions: &mut Vec<GuiShellAction>,
) {
    let source = consumed_sketch(ctx.browser, feature);
    let _muted = ctx.ui.begin_disabled(source.is_none());
    if crate::widget_abi::button(ctx.ui, "Edit Sketch", [0.; 2])
        && let Some(sketch) = source
    {
        push_edit_sketch(ctx.state, sketch, actions);
    }
}

/// The top left of the outlines of the selected items, in layout units.
fn outline_corner(request: &GuiFrameRequest) -> Option<[f32; 2]> {
    let scale = request.layout_scale();
    let corner = request.commands.selection_corner?;
    Some(std::array::from_fn(|axis| {
        corner[axis] as f32 / scale[axis]
    }))
}
