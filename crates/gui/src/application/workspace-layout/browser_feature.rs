// SPDX-License-Identifier: GPL-2.0-only
//! A feature's browser row: its label, its menu, and the outline of its solid over the view.
use super::browser_view::{BrowserBranch, BrowserView};
use crate::{
    GuiBrowserChoice, GuiBrowserFeature, GuiCommandState, GuiModelBrowser, GuiShellAction,
};
use imgui::{Condition, MouseButton, TreeNodeFlags, Ui};
#[path = "browser_feature_edit.rs"]
pub(crate) mod edit;
#[path = "browser_feature/health_mark.rs"]
mod health_mark;
#[path = "browser_feature_menus.rs"]
mod menus;
#[path = "browser_feature/related_mark.rs"]
mod related_mark;
#[path = "browser_feature_states.rs"]
mod states;
#[path = "browser_feature/ucs_items.rs"]
pub(crate) mod ucs_items;
pub(crate) use menus::{bodies_menu, selection_toolbar};
pub(super) const FEATURE_MENU: &str = "##feature-menu";
pub(super) const BODIES_MENU: &str = "##bodies-menu";
pub(super) const BODY_MENU: &str = "##body-menu";
#[cfg(test)]
fn feature_label(feature: &GuiBrowserFeature, extended_names: bool) -> String {
    let base = match (extended_names, feature.extended.as_deref()) {
        (true, Some(ext)) => format!("{} ({ext})", feature.name),
        _ => feature.name.clone(),
    };
    if feature.suppressed {
        format!("{base} (suppressed)")
    } else {
        base
    }
}
pub(super) struct FeatureCtx<'ui, 'a> {
    pub(super) ui: &'ui Ui,
    pub(super) state: &'a GuiCommandState,
    pub(super) browser: &'a GuiModelBrowser,
}
/// Draw one feature row; a press on it, with either button, chooses the feature.
/// The token holds the branch open for its children; example: the sketch it consumed.
pub(crate) fn feature_row<'ui>(
    ui: &'ui Ui,
    state: &GuiCommandState,
    browser: &GuiModelBrowser,
    feature: &GuiBrowserFeature,
    expansion: Option<bool>,
    view: &mut BrowserView,
    actions: &mut Vec<GuiShellAction>,
) -> Option<imgui::TreeNodeToken<'ui>> {
    let ctx = FeatureCtx { ui, state, browser };
    let token = ctx.draw_feature_row(feature, expansion, view, actions);
    let place = crate::GuiBrowserRow::Feature(feature.id);
    crate::browser::found_row::scroll_to(ui, state, place);
    token
}
impl<'ui> FeatureCtx<'ui, '_> {
    fn draw_feature_row(
        &self,
        feature: &GuiBrowserFeature,
        expansion: Option<bool>,
        view: &mut BrowserView,
        actions: &mut Vec<GuiShellAction>,
    ) -> Option<imgui::TreeNodeToken<'ui>> {
        let glyph = crate::browser::browser_art::feature_glyph(feature.kind);
        let has_picture = glyph.is_some() || feature.problem.is_some();
        let inset = if has_picture { "      " } else { "" };
        let token = self.push_feature_node(feature, (inset, expansion), view);
        related_mark::draw(self.ui, self.browser, feature);
        draw_feature_decorations(self.ui, feature, glyph, inset, view);
        self.handle_feature_row(feature, view, actions);
        token
    }
    fn handle_feature_row(
        &self,
        feature: &GuiBrowserFeature,
        view: &mut BrowserView,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let hovered = self.ui.is_item_hovered();
        view.note_feature_hover(hovered, feature);
        let left = self.ui.item_rect_min()[0];
        let ind = states::model_state_indicator(self.ui, self.browser, feature);
        self.choose_on_press(feature, view, actions, (hovered && !ind, left));
        menus::feature_menu(self, feature, view, actions);
    }
    fn push_feature_node(
        &self,
        feature: &GuiBrowserFeature,
        (inset, exp): (&str, Option<bool>),
        view: &mut BrowserView,
    ) -> Option<imgui::TreeNodeToken<'ui>> {
        let sel = edit::is_feature_selected(self.browser, feature.id);
        let name = feature_display_name(feature, view.show_extended_names);
        let opened = view.take_opened_branch(BrowserBranch::Feature(feature.id));
        let hidden = self.browser.hidden_datums.contains(&feature.id);
        let muted = (feature.suppressed || hidden).then(|| push_disabled_text(self.ui));
        let label = format!("{inset}{name}");
        let token = build_feature_node(self.ui, (&label, &name), feature, (sel, opened, exp));
        drop(muted);
        token
    }
    /// The arrow only folds the branch; the rest of the row chooses the feature.
    fn choose_on_press(
        &self,
        feature: &GuiBrowserFeature,
        view: &mut BrowserView,
        actions: &mut Vec<GuiShellAction>,
        (hovered, row_left): (bool, f32),
    ) {
        let asks_menu = hovered && self.ui.is_mouse_clicked(MouseButton::Right);
        if asks_menu {
            self.ui.open_popup(FEATURE_MENU);
            push_choice(
                self.state,
                GuiBrowserChoice::ShowFeatureDimensions(None),
                actions,
            );
        }
        let past_arrow = self.ui.io().mouse_pos[0] > row_left + self.ui.frame_height();
        let clicked = hovered && past_arrow && self.ui.is_mouse_clicked(MouseButton::Left);
        self.apply_feature_press(feature, view, (clicked, asks_menu), actions);
    }
    fn apply_feature_press(
        &self,
        feature: &GuiBrowserFeature,
        view: &mut BrowserView,
        (clicked, asks_menu): (bool, bool),
        actions: &mut Vec<GuiShellAction>,
    ) {
        if clicked || asks_menu {
            view.selected_origin_row = None;
            view.origin_folder_chosen = false;
            let doc = self.state.document.unwrap_or(0);
            actions.push(edit::feature_click_action(
                self.ui, doc, feature.id, asks_menu,
            ));
        }
        let dbl = clicked && self.ui.is_mouse_double_clicked(MouseButton::Left);
        if dbl && GuiShellAction::OpenFeatureEdit(feature.id).enabled(self.state) {
            actions.push(GuiShellAction::OpenFeatureEdit(feature.id));
        }
    }
    fn push_body_node(
        &self,
        body: &crate::GuiBrowserBody,
        expansion: Option<bool>,
        view: &BrowserView,
    ) -> Option<imgui::TreeNodeToken<'ui>> {
        let sel = self.state.selected_body_keys.contains(&body.key);
        let is_dim = !body.visible || self.state.only_sketch_shown;
        let muted = is_dim.then(|| push_disabled_text(self.ui));
        let token = build_body_node(self.ui, &body.name, sel, expansion);
        drop(muted);
        let label = crate::browser::browser_art::tree_label_anchor(self.ui);
        crate::browser::browser_art::prefix(self.ui, view, crate::icons::IconGlyph::NewPart, label);
        record_body_appearance(self.ui, body, &self.browser.appearances);
        token
    }
    fn handle_body_click(
        &self,
        body: &crate::GuiBrowserBody,
        view: &mut BrowserView,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let hovered = self.ui.is_item_hovered();
        let asks_menu = hovered && self.ui.is_mouse_clicked(MouseButton::Right);
        if asks_menu {
            self.ui.open_popup(BODY_MENU);
        }
        if asks_menu || (hovered && self.ui.is_mouse_clicked(MouseButton::Left)) {
            view.selected_origin_row = None;
            let toggle = !asks_menu && (self.ui.io().key_ctrl || self.ui.io().key_shift);
            push_choice(self.state, body_choice(body, toggle), actions);
        }
    }
}

fn record_body_appearance(
    ui: &Ui,
    body: &crate::GuiBrowserBody,
    choices: &[crate::GuiAssetChoice],
) {
    let shown = choices
        .iter()
        .find(|c| c.id == body.appearance)
        .map_or(super::body_properties::AS_PART, |c| c.name.as_str());
    let (min, max) = (ui.item_rect_min(), ui.item_rect_max());
    let name = format!("Body Appearance ({})", body.name);
    let bounds = [min[0], min[1], max[0], max[1]];
    crate::declarative::accessible_values::record_annotation(&name, shown, bounds, None);
}
fn body_choice(body: &crate::GuiBrowserBody, toggle: bool) -> GuiBrowserChoice {
    GuiBrowserChoice::Body {
        key: body.key.clone(),
        feature: body.feature,
        toggle,
    }
}
pub(super) fn push_choice(
    state: &GuiCommandState,
    choice: GuiBrowserChoice,
    actions: &mut Vec<GuiShellAction>,
) {
    actions.push(GuiShellAction::BrowserChoice {
        document: state.document.unwrap_or(0),
        choice,
    });
}
fn feature_display_name(feature: &GuiBrowserFeature, show_extended: bool) -> String {
    match (show_extended, feature.extended.as_deref()) {
        (true, Some(ext)) => format!("{} ({ext})", feature.name),
        _ => feature.name.clone(),
    }
}
fn build_feature_node<'ui>(
    ui: &'ui Ui,
    (label, name): (&str, &str),
    feature: &GuiBrowserFeature,
    (selected, opened, expansion): (bool, bool, Option<bool>),
) -> Option<imgui::TreeNodeToken<'ui>> {
    let default_open = feature.kind != ucs_items::UCS_KIND;
    let node = ui
        .tree_node_config("feature-row")
        .label::<&str, &str>(label)
        .flags(feature_node_flags(selected))
        .default_open(default_open);
    let token = push_expanded_node(node, if opened { Some(true) } else { expansion });
    let (role, ok) = (crate::GuiAccessibleRole::TreeItem, !feature.suppressed);
    crate::accessibility::record_last_item_checked(ui, role, name, ok, Some(selected));
    token
}
fn feature_node_flags(selected: bool) -> TreeNodeFlags {
    let base = TreeNodeFlags::OPEN_ON_ARROW
        | TreeNodeFlags::SPAN_AVAIL_WIDTH
        | TreeNodeFlags::ALLOW_ITEM_OVERLAP;
    if selected {
        base | TreeNodeFlags::SELECTED
    } else {
        base
    }
}
fn body_node_flags(selected: bool) -> TreeNodeFlags {
    let base = TreeNodeFlags::OPEN_ON_ARROW | TreeNodeFlags::SPAN_AVAIL_WIDTH;
    if selected {
        base | TreeNodeFlags::SELECTED
    } else {
        base
    }
}
fn build_body_node<'ui>(
    ui: &'ui Ui,
    name: &str,
    selected: bool,
    expansion: Option<bool>,
) -> Option<imgui::TreeNodeToken<'ui>> {
    let node = ui
        .tree_node_config(name)
        .label::<String, String>(format!("      {name}"))
        .flags(body_node_flags(selected));
    let token = push_expanded_node(node, expansion);
    let role = crate::GuiAccessibleRole::TreeItem;
    crate::accessibility::record_last_item_checked(ui, role, name, true, Some(selected));
    token
}
fn push_expanded_node<'ui, T: AsRef<str>, L: AsRef<str>>(
    node: imgui::TreeNode<'ui, T, L>,
    expansion: Option<bool>,
) -> Option<imgui::TreeNodeToken<'ui>> {
    match expansion {
        Some(open) => node.opened(open, Condition::Always).push(),
        None => node.push(),
    }
}
pub(crate) fn push_disabled_text(ui: &Ui) -> imgui::ColorStackToken<'_> {
    ui.push_style_color(
        imgui::StyleColor::Text,
        ui.style_color(imgui::StyleColor::TextDisabled),
    )
}
fn draw_feature_decorations(
    ui: &Ui,
    feature: &GuiBrowserFeature,
    glyph: Option<crate::icons::IconGlyph>,
    inset: &str,
    view: &BrowserView,
) {
    let label = crate::browser::browser_art::tree_label_anchor(ui);
    if let Some(glyph) = glyph {
        crate::browser::browser_art::prefix(ui, view, glyph, label);
    }
    if feature.suppressed {
        let start = label[0] + ui.calc_text_size(inset)[0];
        crate::browser::browser_art::strike_feature_name(ui, &feature.name, start);
    }
    health_mark::draw(ui, feature, label);
}
/// One solid's row; a press on it chooses the feature that made it, which outlines the solid.
pub(crate) fn body_row<'ui>(
    ui: &'ui Ui,
    state: &GuiCommandState,
    browser: &GuiModelBrowser,
    body: &crate::GuiBrowserBody,
    expansion: Option<bool>,
    view: &mut BrowserView,
    actions: &mut Vec<GuiShellAction>,
) -> Option<imgui::TreeNodeToken<'ui>> {
    let ctx = FeatureCtx { ui, state, browser };
    let token = ctx.push_body_node(body, expansion, view);
    ctx.handle_body_click(body, view, actions);
    menus::body_menu(&ctx, body, view, actions);
    token
}
pub(super) fn body_visibility(
    document: u64,
    body: &crate::GuiBrowserBody,
    visible: bool,
) -> GuiShellAction {
    let choice = GuiBrowserChoice::BodyVisible {
        key: body.key.clone(),
        visible,
    };
    GuiShellAction::BrowserChoice { document, choice }
}
#[cfg(test)]
#[path = "browser_feature/click_tests.rs"]
mod click_tests;
#[cfg(test)]
#[path = "browser_feature/tests.rs"]
mod tests;
