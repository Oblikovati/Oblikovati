// SPDX-License-Identifier: GPL-2.0-only
#[path = "browser_drawing_sheet.rs"]
pub(crate) mod browser_drawing_sheet;
#[path = "browser_drawing_tree.rs"]
pub(crate) mod drawing_tree;
use crate::accessible_controls::AccessibleControls;
use crate::application::workspace_layout::browser_view::BrowserView;
use crate::{GuiCommandState, GuiShellAction};
use imgui::{MouseButton, StyleColor, Ui};
use oblikovati_foundation::DocumentSketchId;

#[path = "browser_types.rs"]
mod browser_types;
pub use browser_types::*;
#[path = "browser_block_rows.rs"]
mod block_rows;
#[path = "browser_group_rows.rs"]
mod group_rows;
#[path = "browser_image_rows.rs"]
mod image_rows;
#[path = "browser_sketch_row.rs"]
pub(crate) mod sketch_rows;
use crate::application::workspace_layout::{
    browser_feature, browser_origin, browser_view::BrowserBranch,
};
use sketch_rows::sketch_row;
#[path = "browser_found_row.rs"]
pub(crate) mod found_row;
pub use found_row::{GuiBrowserRow, GuiFoundRow};
#[path = "browser_art.rs"]
pub(crate) mod browser_art;
/// Draw the browser tree, or the rows a search leaves; example: inside the Model window.
pub(crate) fn browser_contents(
    ui: &Ui,
    state: &GuiCommandState,
    view: &mut BrowserView,
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(browser) = &state.browser else {
        ui.plain_text("(no document)");
        return;
    };
    reset_browser_frame(ui, state, browser, view, actions);
    let _document = ui.push_id(format!("document-{:?}", state.document));
    crate::declarative::browser_edited_in::inside_assemblies(ui, &browser.edited_in, || {
        document_rows(ui, state, browser, view, actions);
    });
}

fn reset_browser_frame(
    ui: &Ui,
    state: &GuiCommandState,
    browser: &GuiModelBrowser,
    view: &mut BrowserView,
    actions: &mut Vec<GuiShellAction>,
) {
    let clicked = ui.is_mouse_clicked(MouseButton::Left) || ui.is_mouse_clicked(MouseButton::Right);
    if ui.is_window_hovered() && clicked {
        view.focused_origin_row = None;
    }
    view.begin_frame_hover();
    view.prune_origin_sizes(state);
    view.feature_rows.clear();
    view.feature_open.clear();
    view.header(ui, browser.kind == crate::GuiBrowserKind::Drawing);
    browser_origin::follow_keys(ui, view, actions, state);
    view.follow_relationships();
}

/// The rows of the document in front.
fn document_rows(
    ui: &Ui,
    state: &GuiCommandState,
    browser: &GuiModelBrowser,
    view: &mut BrowserView,
    actions: &mut Vec<GuiShellAction>,
) {
    crate::application::model_browser::browser_root::root_row(ui, state, browser, view, actions);
    found_row::prepare(state, view);
    if let Some(query) = view.query().map(str::to_owned) {
        draw_search_rows(ui, state, browser, &query, view, actions);
        return;
    }
    draw_document_tree(ui, state, browser, view, actions);
}

fn draw_document_tree(
    ui: &Ui,
    state: &GuiCommandState,
    browser: &GuiModelBrowser,
    view: &mut BrowserView,
    actions: &mut Vec<GuiShellAction>,
) {
    let expansion = view.take_expansion();
    BrowserTree {
        ui,
        state,
        browser,
        expansion,
    }
    .draw(view, actions);
    view.flush_hover_actions(state, actions);
    // A removed or hidden branch cannot receive a pending keyboard expansion.
    view.feature_expansion = None;
    crate::application::model_browser::feature_keys::follow(ui, state, browser, view, actions);
}

fn draw_search_rows(
    ui: &Ui,
    state: &GuiCommandState,
    browser: &GuiModelBrowser,
    query: &str,
    view: &mut BrowserView,
    actions: &mut Vec<GuiShellAction>,
) {
    crate::application::workspace_layout::browser_view::search_results(
        ui, state, browser, query, view, actions,
    );
    view.feature_expansion = None;
    view.flush_hover_actions(state, actions);
}
/// One frame's tree; `expansion` is set for the single frame after Expand All or Collapse All.
struct BrowserTree<'a> {
    ui: &'a Ui,
    state: &'a GuiCommandState,
    browser: &'a GuiModelBrowser,
    expansion: Option<bool>,
}
impl BrowserTree<'_> {
    fn draw(&self, view: &mut BrowserView, actions: &mut Vec<GuiShellAction>) {
        self.edited_representations(view, actions);
        match self.browser.kind {
            GuiBrowserKind::Part => self.modeling("End of Part", view, actions),
            GuiBrowserKind::SheetMetal => self.folded_model(view, actions),
            GuiBrowserKind::Assembly => self.assembly(view, actions),
            GuiBrowserKind::Drawing => self.drawing(view, actions),
            GuiBrowserKind::Presentation => self.ui.plain_text("Scene1"),
        }
    }
    fn branch(&self, label: &str, default_open: bool) -> Option<imgui::TreeNodeToken<'_>> {
        let node = self.ui.tree_node_config(label).default_open(default_open);
        let found = found_row::opens(self.state, label).then_some(true);
        let token = match found.or(self.expansion) {
            Some(open) => node.opened(open, imgui::Condition::Always).push(),
            None => node.push(),
        };
        crate::accessibility::record_tree_item(self.ui, label, true);
        token
    }
    fn modeling(&self, end: &str, view: &mut BrowserView, actions: &mut Vec<GuiShellAction>) {
        if self.browser.edited_in.is_empty() {
            self.representations(view, actions);
        }
        self.bodies(view, actions);
        self.body_folder(
            "Surface Bodies",
            &self.browser.surface_bodies,
            view,
            actions,
        );
        self.body_folder("Curves", &self.browser.curve_bodies, view, actions);
        self.groups(view, actions);
        self.modeling_tail(end, view, actions);
    }
    fn modeling_tail(&self, end: &str, view: &mut BrowserView, actions: &mut Vec<GuiShellAction>) {
        self.origin(view, actions);
        self.parameters();
        self.blocks(view, actions);
        self.sketches(view, actions);
        self.features(view, actions);
        self.layers(view, actions);
        self.scans(actions);
        self.locators(view, actions);
        crate::declarative::browser_cameras::draw((self.ui, self.state), self.browser, actions);
        self.components(view).components_and_patterns(actions);
        if self.browser.has_origin {
            browser_art::rollback_marker(self.ui, end);
        }
    }
    fn body_folder(
        &self,
        title: &str,
        bodies: &[GuiBrowserBody],
        view: &mut BrowserView,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if !bodies.is_empty()
            && let Some(_folder) = self.branch(&format!("{title} ({})", bodies.len()), true)
        {
            for body in bodies {
                self.body(body, self.expansion, view, actions);
            }
        }
    }
    fn representations(&self, view: &mut BrowserView, actions: &mut Vec<GuiShellAction>) {
        crate::declarative::browser_representations::RepresentationRows {
            ui: self.ui,
            state: self.state,
            expansion: self.expansion,
            views_open: view.design_view_expansion(),
            ui_state: &mut view.representations,
        }
        .draw(self.browser, actions);
    }
    /// A component that is edited in its assembly keeps the one branch of its row in the assembly.
    fn edited_representations(&self, view: &mut BrowserView, actions: &mut Vec<GuiShellAction>) {
        let kind = self.browser.kind;
        let is_part = matches!(kind, GuiBrowserKind::Part | GuiBrowserKind::SheetMetal);
        let shows = is_part && !self.browser.edited_in.is_empty();
        if shows && let Some(_branch) = self.branch("Representations", true) {
            self.representations(view, actions);
        }
    }
    fn folded_model(&self, view: &mut BrowserView, actions: &mut Vec<GuiShellAction>) {
        if let Some(_folded) = self.branch("Folded Model", true) {
            self.modeling("End of Folded", view, actions);
        }
    }
    fn assembly(&self, view: &mut BrowserView, actions: &mut Vec<GuiShellAction>) {
        let reps_node = self.ui.tree_node_config("Representations");
        let reps_node = if let Some(open) = self.expansion {
            reps_node.opened(open, imgui::Condition::Always)
        } else {
            reps_node.opened(view.auto_expand_representations(), imgui::Condition::Once)
        };
        let reps_token = reps_node.push();
        crate::accessibility::record_tree_item(self.ui, "Representations", true);
        if let Some(_reps) = reps_token {
            self.ui.muted_text("Model State: Primary");
            self.ui.muted_text("View: Default");
            self.ui.muted_text("Position");
        }
        if let Some(_rels) = self.branch("Relationships", true) {
            let rows = &self.browser.assembly_relationships;
            self.components(view).relationships(rows, actions);
        }
        self.modeling("End of Assembly", view, actions);
    }
    fn components<'v>(
        &'v self,
        view: &'v BrowserView,
    ) -> crate::declarative::browser_components::ComponentRows<'v> {
        crate::declarative::browser_components::ComponentRows {
            ui: self.ui,
            state: self.state,
            browser: self.browser,
            expansion: self.expansion,
            icons: view.icons.as_ref(),
        }
    }
    fn drawing(&self, view: &mut BrowserView, actions: &mut Vec<GuiShellAction>) {
        let drawing = self
            .state
            .document
            .and_then(|id| self.state.drawing_documents.get(&id));
        view.follow_sheet_selection(self.state.selected_sheet_view.as_deref());
        let ctx = browser_drawing_sheet::DrawingBranchCtx {
            ui: self.ui,
            state: self.state,
            drawing,
            expansion: self.expansion,
        };
        for (branch, (label, rows)) in drawing_tree::drawing_tree(drawing).iter().enumerate() {
            ctx.draw_branch(branch, label, rows, view, actions);
        }
    }
    fn origin(&self, view: &mut BrowserView, actions: &mut Vec<GuiShellAction>) {
        if !self.browser.has_origin || view.hide_work_features {
            return;
        }
        let token = self.push_origin_node(view, actions);
        view.origin_open = token.is_some();
        browser_origin::origin_branch_menu(self.ui, view);
        if let Some(_origin) = token {
            for (row, label) in ORIGIN_ROWS.into_iter().enumerate() {
                browser_origin::origin_row(self.ui, self.state, view, row, label, actions);
            }
        }
    }
    fn push_origin_node(
        &self,
        view: &mut BrowserView,
        actions: &mut Vec<GuiShellAction>,
    ) -> Option<imgui::TreeNodeToken<'_>> {
        let closed = std::mem::take(&mut view.origin_closes_on_return);
        let opened = view.take_opened_branch(BrowserBranch::Origin);
        let asked = (view.take_origin_open(), closed, opened, self.expansion);
        let node = self
            .ui
            .tree_node_config("Origin")
            .default_open(true)
            .selected(view.origin_folder_chosen);
        let token = push_origin_token(node, asked);
        self.record_origin(view.origin_folder_chosen);
        if self.ui.is_item_clicked() {
            browser_origin::choose_origin_folder(self.state, view, actions);
        }
        token
    }
    fn record_origin(&self, chosen: bool) {
        let role = crate::GuiAccessibleRole::TreeItem;
        crate::accessibility::record_last_item_checked(self.ui, role, "Origin", true, Some(chosen));
    }
    fn parameters(&self) {
        if let Some(_parameters) = self.branch("Parameters", false) {
            for row in &self.state.parameters {
                self.ui.bullet_line(format!("{} = {}", row.name, row.value));
            }
        }
    }
    fn blocks(&self, view: &mut BrowserView, actions: &mut Vec<GuiShellAction>) {
        if !self.browser.block_definitions.is_empty()
            && let Some(_blocks) = self.branch(block_rows::BRANCH, true)
        {
            block_rows::definition_rows(self.ui, self.state, view, actions);
        }
    }
    fn sketches(&self, view: &mut BrowserView, actions: &mut Vec<GuiShellAction>) {
        if let Some(_sketches) = self.branch("Sketches", true) {
            for row in self
                .browser
                .sketches
                .iter()
                .filter(|row| row.consumed_by.is_none() || row.is_shared())
            {
                sketch_row(self.ui, self.state, row, view, actions);
            }
        }
    }
    fn layers(&self, view: &mut BrowserView, actions: &mut Vec<GuiShellAction>) {
        use crate::declarative::browser_layers::{BRANCH, LayerRows};
        let layers = &self.browser.layers;
        if !layers.is_empty()
            && let Some(_layers) = self.branch(BRANCH, true)
        {
            let (ui, state) = (self.ui, self.state);
            LayerRows { ui, state }.draw(layers, &mut view.layers, actions);
        }
    }
    fn scans(&self, actions: &mut Vec<GuiShellAction>) {
        let scans = &self.browser.scans;
        if !scans.is_empty()
            && let Some(_scans) = self.branch(&format!("Point Clouds ({})", scans.len()), true)
        {
            crate::declarative::browser_scans::ScanRows {
                ui: self.ui,
                state: self.state,
            }
            .draw(scans, actions);
        }
    }
    fn locators(&self, view: &mut BrowserView, actions: &mut Vec<GuiShellAction>) {
        use crate::declarative::browser_locators::{BRANCH, LocatorRows};
        let locators = &self.browser.locators;
        if !locators.is_empty()
            && let Some(_locators) = self.branch(BRANCH, true)
        {
            let (ui, state) = (self.ui, self.state);
            let name = &mut view.representations.rename_buffer;
            LocatorRows { ui, state, name }.draw(locators, actions);
        }
    }
    fn features(&self, view: &mut BrowserView, actions: &mut Vec<GuiShellAction>) {
        if let Some(_features) = self.branch("Features", true) {
            for feature in &self.browser.features {
                self.feature(feature, self.expansion, view, actions, true);
            }
            let machined = &self.browser.assembly_features;
            self.components(view).assembly_features(machined, actions);
        }
    }
    /// The Solid Bodies folder: each solid, and under it the feature that made it.
    fn bodies(&self, view: &mut BrowserView, actions: &mut Vec<GuiShellAction>) {
        if self.browser.bodies.is_empty() {
            return;
        }
        let children = view.take_bodies_expansion();
        let label = format!("Solid Bodies ({})", self.browser.bodies.len());
        let is_dim = self.state.only_sketch_shown;
        let muted = is_dim.then(|| browser_feature::push_disabled_text(self.ui));
        let token = self.push_bodies_node(&label, children);
        drop(muted);
        browser_feature::bodies_menu(self.ui, self.state, self.browser, view, actions);
        if let Some(_folder) = token {
            for body in &self.browser.bodies {
                self.body(body, children.or(self.expansion), view, actions);
            }
        }
    }
    fn push_bodies_node(
        &self,
        label: &str,
        children: Option<bool>,
    ) -> Option<imgui::TreeNodeToken<'_>> {
        let node = self
            .ui
            .tree_node_config("Solid Bodies")
            .label::<&str, &str>(label);
        let open = (children == Some(true)).then_some(true).or(self.expansion);
        let token = match open {
            Some(o) => node.opened(o, imgui::Condition::Always).push(),
            None => node.push(),
        };
        crate::accessibility::record_tree_item(self.ui, label, true);
        token
    }
    fn body(
        &self,
        body: &GuiBrowserBody,
        exp: Option<bool>,
        view: &mut BrowserView,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let _body = self.ui.push_id(format!("body-{}", body.feature.0));
        let (ui, st, br) = (self.ui, self.state, self.browser);
        if browser_feature::body_row(ui, st, br, body, exp, view, actions).is_none() {
            return;
        }
        if let Some(f) = br.features.iter().find(|f| f.id == body.feature) {
            self.feature(f, exp, view, actions, false);
        }
    }
    fn feature(
        &self,
        feat: &GuiBrowserFeature,
        exp: Option<bool>,
        view: &mut BrowserView,
        actions: &mut Vec<GuiShellAction>,
        record: bool,
    ) {
        let _feature = self.ui.push_id(format!("feature-{}", feat.id.0));
        let exp = self.prepare_feature_row(feat.id, exp, record, view);
        let (ui, st, br) = (self.ui, self.state, self.browser);
        let token = browser_feature::feature_row(ui, st, br, feat, exp, view, actions);
        if record {
            view.feature_open.insert(feat.id, token.is_some());
        }
        if let Some(_children) = token {
            browser_feature::ucs_items::draw(ui, st, feat, actions);
            self.feature_sketches(feat.id, record, view, actions);
        }
    }
    fn prepare_feature_row(
        &self,
        id: oblikovati_foundation::DatumFeatureId,
        exp: Option<bool>,
        record: bool,
        view: &mut BrowserView,
    ) -> Option<bool> {
        use crate::application::model_browser::feature_keys::FeatureRow;
        if !record {
            return exp;
        }
        view.feature_rows.push(FeatureRow::Feature(id));
        view.take_feature_expansion(id).or(exp)
    }
    fn feature_sketches(
        &self,
        feature_id: oblikovati_foundation::DatumFeatureId,
        record_rows: bool,
        view: &mut BrowserView,
        actions: &mut Vec<GuiShellAction>,
    ) {
        use crate::application::model_browser::feature_keys::FeatureRow;
        for row in self
            .browser
            .sketches
            .iter()
            .filter(|row| row.consumed_by == Some(feature_id))
        {
            if record_rows {
                view.feature_rows.push(FeatureRow::Sketch(row.id));
            }
            sketch_row(self.ui, self.state, row, view, actions);
        }
    }
}
fn push_origin_token<'ui, T: AsRef<str>, L: AsRef<str>>(
    node: imgui::TreeNode<'ui, T, L>,
    (keyed, closed, opened, expansion): (Option<bool>, bool, bool, Option<bool>),
) -> Option<imgui::TreeNodeToken<'ui>> {
    match (keyed, closed, opened, expansion) {
        (Some(open), ..) => node.opened(open, imgui::Condition::Always).push(),
        (None, true, ..) => node.opened(false, imgui::Condition::Always).push(),
        (None, false, true, _) => node.opened(true, imgui::Condition::Always).push(),
        (None, false, false, Some(open)) => node.opened(open, imgui::Condition::Always).push(),
        (None, false, false, None) => node.push(),
    }
}
pub(crate) use browser_art::ORIGIN_ROWS;
