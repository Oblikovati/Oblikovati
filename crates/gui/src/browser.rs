// SPDX-License-Identifier: GPL-2.0-only
#[path = "browser_drawing_sheet.rs"]
pub(crate) mod browser_drawing_sheet;
#[path = "browser_drawing_tree.rs"]
pub(crate) mod drawing_tree;
use crate::accessible_controls::AccessibleControls;
use crate::application::workspace_layout::browser_view::BrowserView;
use crate::declarative::{drawing_table_rows::DrawingTableRow, drawing_view_rows::DrawingViewRows};
use crate::{GuiCommandState, GuiShellAction};
use imgui::{MouseButton, StyleColor, Ui};
use oblikovati_foundation::DocumentSketchId;

#[path = "browser_types.rs"]
mod browser_types;
#[path = "browser_edited_in.rs"]
mod edited_in;
pub use browser_types::*;
#[path = "browser_sketch_row.rs"]
pub(crate) mod sketch_rows;
use crate::application::workspace_layout::{
    browser_feature, browser_origin, browser_view::BrowserBranch,
};
use sketch_rows::sketch_row;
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
    if ui.is_window_hovered()
        && (ui.is_mouse_clicked(MouseButton::Left) || ui.is_mouse_clicked(MouseButton::Right))
    {
        view.focused_origin_row = None;
    }
    view.begin_frame_hover();
    view.prune_origin_sizes(state);
    view.feature_rows.clear();
    view.feature_open.clear();
    view.header(ui, browser.kind == crate::GuiBrowserKind::Drawing);
    browser_origin::follow_keys(ui, view, actions, state);
    view.follow_relationships();
    let _document = ui.push_id(format!("document-{:?}", state.document));
    edited_in::inside_assemblies(ui, &browser.edited_in, || {
        document_rows(ui, state, browser, view, actions);
    });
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
    if let Some(query) = view.query().map(str::to_owned) {
        crate::application::workspace_layout::browser_view::search_results(
            ui, state, browser, &query, view, actions,
        );
        view.feature_expansion = None;
        view.flush_hover_actions(state, actions);
        return;
    }
    let tree = BrowserTree {
        ui,
        state,
        browser,
        expansion: view.take_expansion(),
    };
    tree.draw(view, actions);
    view.flush_hover_actions(state, actions);
    // A removed or hidden branch cannot receive a pending keyboard expansion.
    view.feature_expansion = None;
    crate::application::model_browser::feature_keys::follow(ui, state, browser, view, actions);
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
        let token = match self.expansion {
            Some(open) => node.opened(open, imgui::Condition::Always).push(),
            None => node.push(),
        };
        crate::accessibility::record_tree_item(self.ui, label, true);
        token
    }
    fn modeling(
        &self,
        end_marker: &str,
        view: &mut BrowserView,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if self.browser.edited_in.is_empty() {
            self.representations(view, actions);
        }
        self.bodies(view, actions);
        for (title, bodies) in [
            ("Surface Bodies", &self.browser.surface_bodies),
            ("Curves", &self.browser.curve_bodies),
        ] {
            if !bodies.is_empty()
                && let Some(_folder) = self.branch(&format!("{title} ({})", bodies.len()), true)
            {
                for body in bodies {
                    self.body(body, self.expansion, view, actions);
                }
            }
        }
        self.origin(view, actions);
        self.parameters();
        self.sketches(view, actions);
        self.features(view, actions);
        self.scans(actions);
        self.components(view).components_and_patterns(actions);
        if self.browser.has_origin {
            browser_art::rollback_marker(self.ui, end_marker);
        }
    }
    fn representations(&self, view: &mut BrowserView, actions: &mut Vec<GuiShellAction>) {
        crate::declarative::browser_representations::RepresentationRows {
            ui: self.ui,
            state: self.state,
            expansion: self.expansion,
            views_open: view.design_view_expansion(),
            name: &mut view.representation_name,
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
        for (branch, (label, rows)) in drawing_tree::drawing_tree(drawing).iter().enumerate() {
            let token = browser_drawing_sheet::sheet_branch_node(
                self.ui,
                self.state,
                drawing,
                branch,
                label,
                self.expansion,
                view,
                actions,
            );
            let Some(_node) = token else {
                continue;
            };
            let guide_x = (self.ui.cursor_screen_pos()[0] - 8.).floor() + 0.5;
            let guide_top = self.ui.cursor_screen_pos()[1];
            for (row, name) in rows.iter().enumerate() {
                let raw_name = name.split(" (").next().unwrap_or(name);
                let selected = view.selected_row == Some((branch, row));
                if let Some((sheet, shown)) = drawing_tree::view_at_row(drawing, branch, raw_name) {
                    let rows = DrawingViewRows {
                        ui: self.ui,
                        sheet,
                        drawing: self.state.document,
                        expansion: self.expansion,
                    };
                    rows.show((shown, name), view, actions);
                    continue;
                }
                if let Some(table) = drawing_tree::table_at_row(drawing, branch, name) {
                    let row = DrawingTableRow {
                        ui: self.ui,
                        drawing: self.state.document,
                        selected: self.state.sheet_tool.table.as_ref(),
                        table,
                    };
                    row.show(name, view, actions);
                    continue;
                }
                let chosen = if name == drawing_tree::SHEET_TITLE_BLOCK {
                    drawing_tree::title_block_row(self.ui, self.expansion, selected, view)
                } else {
                    let clicked = self
                        .ui
                        .choice_row_config(format!("     {name}###draw-row-{branch}-{row}"))
                        .selected(selected)
                        .build();
                    let role = crate::GuiAccessibleRole::TreeItem;
                    let chosen = Some(selected);
                    crate::accessibility::record_last_item_checked(
                        self.ui, role, raw_name, true, chosen,
                    );
                    let shown = (drawing, self.state.document);
                    let min = self.ui.item_rect_min();
                    drawing_tree::use_sheet_format(self.ui, shown, (branch, row), actions);
                    browser_art::prefix(
                        self.ui,
                        view,
                        drawing_tree::drawing_row_glyph(name),
                        [min[0] + 2., min[1]],
                    );
                    clicked
                };
                if chosen {
                    view.selected_drawing_view = None;
                    view.selected_drawing_item = None;
                    view.selected_row = Some((branch, row));
                }
            }
            let guide_bottom = self.ui.cursor_screen_pos()[1];
            if guide_bottom > guide_top {
                self.ui
                    .get_window_draw_list()
                    .add_line(
                        [guide_x, guide_top],
                        [guide_x, guide_bottom],
                        crate::theme::border_subtle(self.ui),
                    )
                    .build();
            }
        }
    }
    fn origin(&self, view: &mut BrowserView, actions: &mut Vec<GuiShellAction>) {
        if !self.browser.has_origin || view.hide_work_features {
            return;
        }
        // Brought back by Display Preferences, the branch starts closed.
        let closed = std::mem::take(&mut view.origin_closes_on_return);
        let opened = view.take_opened_branch(BrowserBranch::Origin);
        let keyed = view.take_origin_open();
        let node = self
            .ui
            .tree_node_config("Origin")
            .default_open(true)
            .selected(view.origin_folder_chosen);
        let node = match (keyed, closed, opened, self.expansion) {
            (Some(open), ..) => node.opened(open, imgui::Condition::Always),
            (None, true, ..) => node.opened(false, imgui::Condition::Always),
            (None, false, true, _) => node.opened(true, imgui::Condition::Always),
            (None, false, false, Some(open)) => node.opened(open, imgui::Condition::Always),
            (None, false, false, None) => node,
        };
        let token = node.push();
        let role = crate::GuiAccessibleRole::TreeItem;
        let chosen = Some(view.origin_folder_chosen);
        crate::accessibility::record_last_item_checked(self.ui, role, "Origin", true, chosen);
        view.origin_open = token.is_some();
        browser_origin::origin_branch_menu(self.ui, view);
        if let Some(_origin) = token {
            for (row, label) in ORIGIN_ROWS.into_iter().enumerate() {
                browser_origin::origin_row(self.ui, self.state, view, row, label, actions);
            }
        }
    }
    fn parameters(&self) {
        if let Some(_parameters) = self.branch("Parameters", false) {
            for row in &self.state.parameters {
                self.ui.bullet_text(format!("{} = {}", row.name, row.value));
            }
        }
    }
    fn sketches(&self, view: &mut BrowserView, actions: &mut Vec<GuiShellAction>) {
        if let Some(_sketches) = self.branch("Sketches", true) {
            for row in self
                .browser
                .sketches
                .iter()
                .filter(|row| row.consumed_by.is_none())
            {
                sketch_row(self.ui, self.state, row, view, actions);
            }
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
        let node = self.ui.tree_node_config("Solid Bodies");
        let node = node.label::<&str, &str>(&label);
        // Collapse All Children folds what is under the folder and leaves the folder open.
        let node = match (children == Some(true), self.expansion) {
            (true, _) => node.opened(true, imgui::Condition::Always),
            (false, Some(open)) => node.opened(open, imgui::Condition::Always),
            (false, None) => node,
        };
        let token = node.push();
        crate::accessibility::record_tree_item(self.ui, &label, true);
        browser_feature::bodies_menu(self.ui, self.state, self.browser, view, actions);
        let Some(_folder) = token else {
            return;
        };
        for body in &self.browser.bodies {
            self.body(body, children.or(self.expansion), view, actions);
        }
    }
    fn body(
        &self,
        body: &GuiBrowserBody,
        expansion: Option<bool>,
        view: &mut BrowserView,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let _body = self.ui.push_id(format!("body-{}", body.feature.0));
        let Some(_row) = browser_feature::body_row(
            self.ui,
            self.state,
            self.browser,
            body,
            expansion,
            view,
            actions,
        ) else {
            return;
        };
        let made_by = self
            .browser
            .features
            .iter()
            .find(|feature| feature.id == body.feature);
        if let Some(feature) = made_by {
            self.feature(feature, expansion, view, actions, false);
        }
    }
    fn feature(
        &self,
        feature: &GuiBrowserFeature,
        expansion: Option<bool>,
        view: &mut BrowserView,
        actions: &mut Vec<GuiShellAction>,
        record_rows: bool,
    ) {
        use crate::application::model_browser::feature_keys::FeatureRow;
        if record_rows {
            view.feature_rows.push(FeatureRow::Feature(feature.id));
        }
        let _feature = self.ui.push_id(format!("feature-{}", feature.id.0));
        let expansion = if record_rows {
            view.take_feature_expansion(feature.id).or(expansion)
        } else {
            expansion
        };
        let token = browser_feature::feature_row(
            self.ui,
            self.state,
            self.browser,
            feature,
            expansion,
            view,
            actions,
        );
        if record_rows {
            view.feature_open.insert(feature.id, token.is_some());
        }
        if let Some(_children) = token {
            for row in self
                .browser
                .sketches
                .iter()
                .filter(|row| row.consumed_by == Some(feature.id))
            {
                if record_rows {
                    view.feature_rows.push(FeatureRow::Sketch(row.id));
                }
                sketch_row(self.ui, self.state, row, view, actions);
            }
        }
    }
}
pub(crate) use browser_art::ORIGIN_ROWS;
