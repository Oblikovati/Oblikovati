// SPDX-License-Identifier: GPL-2.0-only
//! The Find dialog: build a list of criteria, then choose the row that meets them.
use super::find_criteria::{
    FindCriterion, FindJoin, FindObject, FindRow, NAME, add_grouped, conditions_of,
    first_condition_of, first_value_of, needs_grouping, row_meets, value_choices_of,
};
use super::find_prompts::{
    GROUP_TITLE, NO_MATCH_TITLE, OPEN_TITLE, PickerAnswer, SAVE_TITLE, SavedSearch, group_prompt,
    no_match_message, open_picker, save_prompt,
};
use crate::accessible_controls::AccessibleControls;
use crate::dockable_window::DockableWindow;
use crate::{GuiCommandState, GuiModelBrowser, GuiShellAction};
use imgui::Ui;
#[cfg(test)]
#[path = "find_dialog_tests.rs"]
mod find_dialog_tests;

const SIZE: [f32; 2] = [620., 390.];
const CONTROL_WIDTH: f32 = 150.;
const LIST_HEIGHT: f32 = 130.;
const LOCATION: &str = "Active Document";
const EDGE_MARGIN: f32 = 10.;
const TOP: f32 = 170.;

/// The criterion being put together; it stays apart from the list until Add to list.
#[derive(Clone, Debug, PartialEq, Eq)]
struct PendingCriterion {
    property: &'static str,
    condition: &'static str,
    value: String,
    join: FindJoin,
}
impl PendingCriterion {
    fn of_property(property: &'static str) -> Self {
        Self {
            property,
            condition: first_condition_of(property),
            value: first_value_of(property),
            join: FindJoin::default(),
        }
    }
    fn of_listed(row: &FindCriterion) -> Self {
        Self {
            property: row.property,
            condition: row.condition,
            value: row.value.clone(),
            join: row.join,
        }
    }
    fn criterion(&self) -> FindCriterion {
        FindCriterion {
            property: self.property,
            condition: self.condition,
            value: self.value.clone(),
            join: self.join,
        }
    }
    /// A condition that names a value needs one; "any value" does not.
    fn complete(&self) -> bool {
        !self.value.trim().is_empty() || self.condition == "any value"
    }
}
impl Default for PendingCriterion {
    fn default() -> Self {
        Self::of_property(NAME)
    }
}
/// Open or not, the criteria stay for the session: reopening Find shows them again.
#[derive(Debug, Default)]
pub(crate) struct FindDialog {
    open: crate::dockable_lifecycle::DockableState,
    object: FindObject,
    match_case: bool,
    pending: PendingCriterion,
    criteria: Vec<FindCriterion>,
    selected: Option<usize>,
    /// What Add to list holds back while the grouping question stands.
    grouping: bool,
    opening_prompt: Option<&'static str>,
    saved: Vec<SavedSearch>,
    save_name: String,
    picked: usize,
}
impl DockableWindow for FindDialog {}
impl FindDialog {
    pub(crate) fn register_dockable(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        registry.register::<Self>("###find-dialog", &self.open)
    }
    /// Open it, with whatever it held; example: the browser menu's Find.
    pub(crate) fn request(&mut self) {
        self.open.set_open(true);
    }
    /// A frame must follow so a prompt opens without waiting for an event.
    pub(crate) fn needs_frame(&self) -> bool {
        self.opening_prompt.is_some()
    }
    pub(crate) fn set_suspended(&self, suspended: bool) {
        self.open.set_suspended(suspended);
    }
    pub(crate) fn panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        browser: &GuiModelBrowser,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if !self.open.is_open() {
            return;
        }
        let title = format!("Find: {}###find-dialog", self.object.label());
        let (mut still_open, mut window_open) = (true, true);
        let origin = [ui.io().display_size[0] - SIZE[0] - EDGE_MARGIN, TOP];
        Self::fit_dockable(ui, &title, origin, SIZE);
        Self::dockable_window(ui, &title, &mut window_open).build(|| {
            self.contents(ui, state, browser, &mut still_open, actions);
            self.prompts(ui);
        });
        self.open.set_open(still_open && window_open);
    }
    fn contents(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        browser: &GuiModelBrowser,
        still_open: &mut bool,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.object_row(ui);
        self.criterion_row(ui);
        self.add_row(ui);
        self.criteria_list(ui);
        ui.muted_text(format!("Search in: {LOCATION}"));
        ui.separator();
        self.buttons(ui, state, browser, still_open, actions);
    }
    fn object_row(&mut self, ui: &Ui) {
        let (case_on_line, joins_on_line) = object_row_layout(ui);
        self.draw_object_combo(ui);
        if case_on_line {
            ui.same_line();
        }
        ui.check_row("Match case", &mut self.match_case);
        if joins_on_line {
            ui.same_line();
        }
        if ui.radio_row("And", self.pending.join == FindJoin::And) {
            self.pending.join = FindJoin::And;
        }
        ui.same_line();
        if ui.radio_row("Or", self.pending.join == FindJoin::Or) {
            self.pending.join = FindJoin::Or;
        }
    }
    fn draw_object_combo(&mut self, ui: &Ui) {
        ui.set_next_item_width(CONTROL_WIDTH);
        let Some(_list) = ui.drop_list("Find##object", self.object.label()).open() else {
            return;
        };
        for (object, label) in FindObject::ALL {
            if ui
                .choice_row_config(label)
                .selected(object == self.object)
                .build()
                && object != self.object
            {
                (self.object, self.pending, self.selected) =
                    (object, PendingCriterion::default(), None);
            }
        }
    }
    fn criterion_row(&mut self, ui: &Ui) {
        let prop_w = combo_width(ui, self.object.properties());
        let cond_w = combo_width(ui, conditions_of(self.pending.property));
        let together = criteria_fit_on_one_line(ui, prop_w, cond_w);
        self.draw_property_combo(ui, prop_w);
        if together {
            ui.same_line();
        }
        self.draw_condition_combo(ui, cond_w);
        self.value_field(ui);
    }
    fn draw_property_combo(&mut self, ui: &Ui, width: f32) {
        ui.set_next_item_width(width);
        let Some(_list) = ui.drop_list("Property", self.pending.property).open() else {
            return;
        };
        for &property in self.object.properties() {
            let chosen = property == self.pending.property;
            if ui.choice_row_config(property).selected(chosen).build() && !chosen {
                let join = self.pending.join;
                self.pending = PendingCriterion::of_property(property);
                self.pending.join = join;
            }
        }
    }
    fn draw_condition_combo(&mut self, ui: &Ui, width: f32) {
        ui.set_next_item_width(width);
        let Some(_list) = ui.drop_list("Condition", self.pending.condition).open() else {
            return;
        };
        for &cond in conditions_of(self.pending.property) {
            if ui
                .choice_row_config(cond)
                .selected(cond == self.pending.condition)
                .build()
            {
                self.pending.condition = cond;
            }
        }
    }
    fn value_field(&mut self, ui: &Ui) {
        ui.set_next_item_width(CONTROL_WIDTH);
        let Some(choices) = value_choices_of(self.pending.property) else {
            ui.input_text("Value", &mut self.pending.value).build();
            ui.tell_field("Value", &self.pending.value);
            return;
        };
        if let Some(_list) = ui.drop_list("Value", &self.pending.value).open() {
            for choice in choices {
                let chosen = *choice == self.pending.value;
                if ui.choice_row_config(choice).selected(chosen).build() {
                    self.pending.value = (*choice).to_owned();
                }
            }
        }
    }
    fn add_row(&mut self, ui: &Ui) {
        let mut added = self.pending.criterion();
        let can_add = self.pending.complete() && !self.criterion_listed(&added);
        let _muted = ui.begin_disabled(!can_add);
        let pressed = crate::widget_abi::button(ui, "Add to list", [0.; 2]);
        drop(_muted);
        if !pressed {
            return;
        }
        if needs_grouping(&self.criteria, &added) {
            (self.grouping, self.opening_prompt) = (true, Some(GROUP_TITLE));
            return;
        }
        if self.criteria.is_empty() {
            added.join = FindJoin::And;
        }
        self.criteria.push(added);
        self.selected = None;
    }
    fn criterion_listed(&self, added: &FindCriterion) -> bool {
        self.criteria.iter().any(|r| {
            r.property == added.property && r.condition == added.condition && r.value == added.value
        })
    }
    fn criteria_list(&mut self, ui: &Ui) {
        let mut chosen = None;
        ui.child_window("##find-criteria")
            .size([0., LIST_HEIGHT])
            .border(true)
            .build(|| chosen = self.draw_criteria_rows(ui));
        if let Some(index) = chosen {
            self.selected = chosen;
            self.pending = PendingCriterion::of_listed(&self.criteria[index]);
        }
    }
    fn draw_criteria_rows(&self, ui: &Ui) -> Option<usize> {
        let mut chosen = None;
        for (i, row) in self.criteria.iter().enumerate() {
            let label = format!("{}##criterion-{i}", row.row_text());
            if ui
                .choice_row_config(&label)
                .selected(self.selected == Some(i))
                .build()
            {
                chosen = Some(i);
            }
        }
        chosen
    }
    fn buttons(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        browser: &GuiModelBrowser,
        still_open: &mut bool,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.draw_search_buttons(ui, state, browser, actions);
        if crate::widget_abi::button(ui, "Open Search", [0.; 2]) {
            (self.picked, self.opening_prompt) = (0, Some(OPEN_TITLE));
        }
        ui.same_line();
        if crate::widget_abi::button(ui, "Close", [0.; 2]) {
            *still_open = false;
        }
    }
    fn draw_search_buttons(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        browser: &GuiModelBrowser,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let _muted = ui.begin_disabled(self.criteria.is_empty());
        if crate::widget_abi::button(ui, "Find Now", [0.; 2]) {
            self.find_now(state, browser, actions);
        }
        ui.same_line();
        if crate::widget_abi::button(ui, "Save Search", [0.; 2]) {
            self.save_name.clear();
            self.opening_prompt = Some(SAVE_TITLE);
        }
        ui.same_line();
    }
    /// The first row met is chosen; with none, a message says so and the dialog stays.
    fn find_now(
        &mut self,
        state: &GuiCommandState,
        browser: &GuiModelBrowser,
        actions: &mut Vec<GuiShellAction>,
    ) {
        match self.first_match(state, browser) {
            Some(action) => actions.push(action),
            None => self.opening_prompt = Some(NO_MATCH_TITLE),
        }
    }
    fn first_match(
        &self,
        state: &GuiCommandState,
        browser: &GuiModelBrowser,
    ) -> Option<GuiShellAction> {
        let document = state.document?;
        match self.object {
            FindObject::Features => self.first_matching_feature(document, browser),
            FindObject::Sketches => self.first_matching_sketch(document, state, browser),
        }
    }
    fn first_matching_feature(
        &self,
        doc: u64,
        browser: &GuiModelBrowser,
    ) -> Option<GuiShellAction> {
        let row = browser.features.iter().find(|r| {
            let facts = FindRow {
                name: &r.name,
                kind: r.kind,
                suppressed: r.suppressed,
                parameters: Vec::new(),
            };
            row_meets(&self.criteria, &facts, self.match_case)
        })?;
        Some(GuiShellAction::SelectBrowserFeature {
            document: doc,
            feature: row.id,
        })
    }
    fn first_matching_sketch(
        &self,
        document: u64,
        state: &GuiCommandState,
        browser: &GuiModelBrowser,
    ) -> Option<GuiShellAction> {
        let params: Vec<&str> = state.parameters.iter().map(|k| k.name.as_str()).collect();
        let row = browser
            .sketches
            .iter()
            .find(|r| self.sketch_matches(&r.name, &params))?;
        Some(GuiShellAction::SelectBrowserSketch {
            document,
            sketch: row.id,
            toggle: false,
        })
    }
    fn sketch_matches(&self, name: &str, params: &[&str]) -> bool {
        let facts = FindRow {
            name,
            parameters: params.to_vec(),
            ..Default::default()
        };
        row_meets(&self.criteria, &facts, self.match_case)
    }
    fn prompts(&mut self, ui: &Ui) {
        if let Some(title) = self.opening_prompt.take() {
            ui.open_popup(title);
        }
        if let Some(yes) = group_prompt(ui) {
            if yes && self.grouping {
                add_grouped(&mut self.criteria, self.pending.criterion());
            }
            self.grouping = false;
        }
        no_match_message(ui);
        if let Some(name) = save_prompt(ui, &mut self.save_name) {
            self.save_search(name);
        }
        self.handle_open_picker(ui);
    }
    fn save_search(&mut self, name: String) {
        self.saved.push(SavedSearch {
            name,
            object: self.object,
            match_case: self.match_case,
            criteria: self.criteria.clone(),
        });
    }
    fn handle_open_picker(&mut self, ui: &Ui) {
        match open_picker(ui, &self.saved, &mut self.picked) {
            Some(PickerAnswer::Open(index)) => self.open_saved(index),
            Some(PickerAnswer::Delete(index)) => {
                if index < self.saved.len() {
                    self.saved.remove(index);
                }
                self.picked = 0;
            }
            None => {}
        }
    }
    fn open_saved(&mut self, index: usize) {
        let Some(search) = self.saved.get(index) else {
            return;
        };
        self.object = search.object;
        self.match_case = search.match_case;
        self.criteria = search.criteria.clone();
        self.selected = None;
    }
}

fn object_row_layout(ui: &Ui) -> (bool, bool) {
    let style = ui.clone_style();
    let avail = ui.content_region_avail()[0];
    let find_w = CONTROL_WIDTH + style.item_inner_spacing[0] + ui.calc_text_size("Find")[0];
    let case_w =
        ui.frame_height() + style.item_inner_spacing[0] + ui.calc_text_size("Match case")[0];
    let joins_w = 2. * (ui.frame_height() + style.item_inner_spacing[0])
        + ui.calc_text_size("And")[0]
        + ui.calc_text_size("Or")[0];
    let case_on = find_w + style.item_spacing[0] + case_w <= avail;
    let joins_on = case_on && find_w + case_w + joins_w + 3. * style.item_spacing[0] <= avail;
    (case_on, joins_on)
}

fn combo_width(ui: &Ui, options: &[&str]) -> f32 {
    let text = options
        .iter()
        .map(|option| ui.calc_text_size(option)[0])
        .fold(0., f32::max);
    (text + ui.frame_height() + 2. * ui.clone_style().frame_padding[0]).max(CONTROL_WIDTH)
}

fn criteria_fit_on_one_line(ui: &Ui, property_width: f32, condition_width: f32) -> bool {
    let style = ui.clone_style();
    let labels = ui.calc_text_size("Property")[0] + ui.calc_text_size("Condition")[0];
    let spacing = 2. * style.item_inner_spacing[0] + style.item_spacing[0];
    property_width + condition_width + labels + spacing <= ui.content_region_avail()[0]
}
