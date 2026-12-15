// SPDX-License-Identifier: GPL-2.0-only
#[path = "browser_blocks.rs"]
mod browser_blocks;
#[path = "browser_drawing_break_out.rs"]
mod browser_drawing_break_out;
#[path = "browser_drawing_crop.rs"]
mod browser_drawing_crop;
#[path = "browser_drawing_overlay.rs"]
mod browser_drawing_overlay;
#[path = "browser_drawing_sheet.rs"]
pub(crate) mod browser_drawing_sheet;
#[path = "browser_drawing_slice.rs"]
mod browser_drawing_slice;
#[path = "browser_drawing_table.rs"]
mod browser_drawing_table;
#[path = "browser_inline_edit.rs"]
pub(crate) mod browser_inline_edit;
#[path = "browser_model_state.rs"]
pub(crate) mod browser_model_state;
#[path = "browser_part_view.rs"]
mod browser_part_view;
#[path = "browser_part_view_edit.rs"]
pub(crate) mod browser_part_view_edit;
#[path = "browser_part_view_scale.rs"]
pub(crate) mod browser_part_view_scale;
#[path = "browser_sketch_images.rs"]
mod browser_sketch_images;
#[path = "browser_drawing_tree.rs"]
pub(crate) mod drawing_tree;
use crate::application::workspace_layout::browser_view::BrowserView;
use crate::{GuiCommandState, GuiShellAction};
use imgui::{MouseButton, StyleColor, Ui};
use oblikovati_model::document_sketch::DocumentSketchId;

#[path = "browser_types.rs"]
mod browser_types;
pub use browser_types::*;
#[path = "browser_sketch_row.rs"]
pub(crate) mod sketch_rows;
use crate::application::workspace_layout::{
    browser_feature, browser_origin, browser_view::BrowserBranch,
};
use sketch_rows::sketch_row;
#[path = "browser_art.rs"]
pub(crate) mod browser_art;
#[path = "browser_assembly_patterns.rs"]
mod browser_assembly_patterns;
#[path = "browser_direct_edit.rs"]
mod browser_direct_edit;
#[path = "browser_finish.rs"]
pub(crate) mod browser_finish;
#[path = "browser_import.rs"]
pub(crate) mod browser_import;
#[path = "browser_layers.rs"]
mod browser_layers;
#[path = "browser_occurrence_suppression.rs"]
pub(crate) mod browser_occurrence_suppression;
#[path = "browser_occurrences.rs"]
mod browser_occurrences;
#[path = "browser_ucs.rs"]
pub(crate) mod browser_ucs;
/// Draw the browser tree, or the rows a search leaves; example: inside the Model window.
pub(crate) fn browser_contents(
    ui: &Ui,
    state: &GuiCommandState,
    view: &mut BrowserView,
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(browser) = &state.browser else {
        ui.text("(no document)");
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
        if self.state.authoring == crate::GuiAuthoringContext::ShapeGenerator
            && let Some(sg) = self.state.shape_generator.as_ref()
        {
            crate::shape_generator::browser::study_browser_tree(self.ui, sg, actions);
            return;
        }
        match self.browser.kind {
            GuiBrowserKind::Part => self.modeling("End of Part", view, actions),
            GuiBrowserKind::SheetMetal => self.folded_model(view, actions),
            GuiBrowserKind::Assembly => self.assembly(view, actions),
            GuiBrowserKind::Drawing => self.drawing(view, actions),
            GuiBrowserKind::Presentation => self.ui.text("Scene1"),
        }
    }
    fn branch(&self, label: &str, default_open: bool) -> Option<imgui::TreeNodeToken<'_>> {
        let node = self.ui.tree_node_config(label).default_open(default_open);
        match self.expansion {
            Some(open) => node.opened(open, imgui::Condition::Always).push(),
            None => node.push(),
        }
    }
    fn modeling(
        &self,
        end_marker: &str,
        view: &mut BrowserView,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.representations(view, actions);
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
        crate::application::view_visibility::browser_analysis_folder(
            self.ui,
            &self.browser.analyses,
            self.expansion,
            actions,
        );
        browser_finish::finishes_folder(
            self.ui,
            self.state,
            self.browser,
            self.expansion,
            view,
            actions,
        );
        self.origin(view, actions);
        browser_import::third_party_folder(self.ui, self.browser, self.expansion);
        browser_layers::layers_folder(self.ui, &self.browser.layers, self.expansion, actions);
        self.parameters();
        self.blocks(view, actions);
        self.sketches(view, actions);
        self.features(view, actions);
        if let Some(sg) = self.state.shape_generator.as_ref() {
            crate::shape_generator::browser::promoted_part_row(self.ui, sg);
        }
        if self.browser.kind == GuiBrowserKind::Assembly {
            self.occurrences(&self.browser.occurrences, view, actions);
            browser_assembly_patterns::draw_component_patterns(
                self.ui,
                self.state,
                self.browser,
                &self.browser.component_patterns,
                view,
                actions,
            );
        }
        if self.browser.has_origin {
            browser_art::rollback_marker(self.ui, end_marker);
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
        if let Some(_reps) = reps_node.push() {
            self.ui.text_disabled("Model State: Primary");
            self.ui.text_disabled("View: Default");
            self.ui.text_disabled("Position");
        }
        let has_rels = !self.browser.assembly_relationships.is_empty()
            || self
                .state
                .assembly_constraint
                .as_ref()
                .is_some_and(|ac| !ac.relationships.is_empty());
        if let Some(_rels) = self.branch("Relationships", has_rels) {
            crate::browser_assembly_relationships::draw_root_relationships(
                self.ui,
                self.state,
                &self.browser.assembly_relationships,
                actions,
            );
        }
        crate::browser_assembly_relationships::draw_assembly_work_planes(
            self.ui, self.state, actions,
        );
        self.modeling("End of Assembly", view, actions);
    }
    fn occurrences(
        &self,
        rows: &[GuiBrowserOccurrence],
        view: &mut BrowserView,
        actions: &mut Vec<GuiShellAction>,
    ) {
        browser_occurrences::draw_occurrences(
            self.ui,
            self.state,
            self.browser,
            rows,
            self.expansion,
            view,
            actions,
        );
    }
    fn drawing(&self, view: &mut BrowserView, actions: &mut Vec<GuiShellAction>) {
        let drawing = self
            .state
            .document
            .and_then(|id| self.state.drawing_documents.get(&id));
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
                let selected = view.selected_row == Some((branch, row))
                    || (branch > 0 && view.selected_drawing_view.as_deref() == Some(raw_name));
                let children = drawing_tree::projected_children(drawing, branch, name);
                let breaks = drawing_tree::view_breaks(drawing, branch, name);
                let has_crop_or_sketches =
                    browser_drawing_crop::view_has_crop_or_sketches(drawing, branch, name);
                let chosen = if name == drawing_tree::SHEET_TITLE_BLOCK {
                    drawing_tree::title_block_row(self.ui, self.expansion, selected, view)
                } else if !children.is_empty() || !breaks.is_empty() || has_crop_or_sketches {
                    drawing_tree::nested_view_row(
                        self.ui,
                        drawing,
                        self.state.document,
                        self.expansion,
                        selected,
                        (branch, row),
                        name,
                        &children,
                        view,
                        actions,
                    )
                } else if let Some(table) = browser_drawing_table::find_table(drawing, branch, name)
                {
                    browser_drawing_table::draw_table_row(
                        self.ui,
                        self.state.document,
                        table,
                        (branch, row),
                        name,
                        selected,
                        view,
                        actions,
                    )
                } else {
                    let clicked = self
                        .ui
                        .selectable_config(format!("     {name}###draw-row-{branch}-{row}"))
                        .selected(selected)
                        .build();
                    crate::accessibility::record_tree_item(self.ui, raw_name, true);
                    let min = self.ui.item_rect_min();
                    browser_art::prefix(
                        self.ui,
                        view,
                        drawing_tree::drawing_row_glyph(name),
                        [min[0] + 2., min[1]],
                    );
                    clicked
                };
                if chosen {
                    view.selected_row = Some((branch, row));
                    view.selected_drawing_view = Some(raw_name.to_owned());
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
    fn features(&self, view: &mut BrowserView, actions: &mut Vec<GuiShellAction>) {
        if let Some(_features) = self.branch("Features", true) {
            for feature in browser_finish::regular_features(&self.browser.features) {
                self.feature(feature, self.expansion, view, actions, true);
            }
        }
    }
    /// The Solid Bodies folder: each solid, and under it the feature that made it.
    fn bodies(&self, view: &mut BrowserView, actions: &mut Vec<GuiShellAction>) {
        if self.browser.bodies.is_empty() {
            return;
        }
        let children = view.take_bodies_expansion();
        let node = self
            .ui
            .tree_node_config("Solid Bodies")
            .label::<String, String>(format!("Solid Bodies ({})", self.browser.bodies.len()));
        // Collapse All Children folds what is under the folder and leaves the folder open.
        let node = match (children == Some(true), self.expansion) {
            (true, _) => node.opened(true, imgui::Condition::Always),
            (false, Some(open)) => node.opened(open, imgui::Condition::Always),
            (false, None) => node,
        };
        let token = node.push();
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
            browser_art::browser_repair::feature_child_rows(
                self.ui,
                self.state,
                self.browser,
                feature,
                view,
                actions,
            );
        }
    }
}
pub(crate) use browser_art::ORIGIN_ROWS;
