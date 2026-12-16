// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Style and Standard Editor and New Local Style dialog for drawing dimension styles.
use crate::declarative::view_models::drawing::{
    GuiDrawingDimensionStyle as DrawingDimensionStyle, GuiDrawingLinearUnit as DrawingLinearUnit,
    GuiDrawingToleranceMethod as DrawingToleranceMethod,
};
use crate::dockable_lifecycle::{DockRegistry, DockableState};
use crate::dockable_window::DockableWindow;
use crate::{GuiCommandState, GuiDrawingDimensionAction, GuiShellAction};
use imgui::Ui;

pub(crate) const STYLE_EDITOR_WINDOW: &str = "Style and Standard Editor";
pub(crate) const NEW_LOCAL_STYLE_WINDOW: &str = "New Local Style";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum StyleEditorTab {
    #[default]
    Units,
    AlternateUnits,
    Display,
    Text,
    Tolerance,
    Options,
    NotesAndLeaders,
}

impl StyleEditorTab {
    const ALL: [Self; 7] = [
        Self::Units,
        Self::AlternateUnits,
        Self::Display,
        Self::Text,
        Self::Tolerance,
        Self::Options,
        Self::NotesAndLeaders,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::Units => "Units",
            Self::AlternateUnits => "Alternate Units",
            Self::Display => "Display",
            Self::Text => "Text",
            Self::Tolerance => "Tolerance",
            Self::Options => "Options",
            Self::NotesAndLeaders => "Notes and Leaders",
        }
    }
}

/// Sub-dialog opened by toolbar "New" inside Style and Standard Editor.
#[derive(Default)]
pub(crate) struct NewLocalStyleDialog {
    dock_state: DockableState,
    open: bool,
    source_name: String,
    name_input: String,
    add_to_standard: bool,
}

impl DockableWindow for NewLocalStyleDialog {}

impl NewLocalStyleDialog {
    fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        registry.register::<Self>(NEW_LOCAL_STYLE_WINDOW, &self.dock_state)
    }

    fn sync_before_docking(&mut self) {
        self.dock_state.set_open(self.open);
    }

    fn open_for(&mut self, source_name: &str) {
        self.source_name = source_name.to_owned();
        self.name_input = format!("Copy of {source_name}");
        self.add_to_standard = true;
        self.open = true;
    }

    fn draw(&mut self, ui: &Ui) -> Option<(String, String, bool)> {
        if !self.open {
            return None;
        }
        let mut keep_open = true;
        let mut accepted = None;
        if let Some(_win) = Self::dockable_window(ui, NEW_LOCAL_STYLE_WINDOW, &mut keep_open)
            .size([320.0, 150.0], imgui::Condition::FirstUseEver)
            .begin()
        {
            crate::accessibility::record_dialog(ui, NEW_LOCAL_STYLE_WINDOW);
            ui.text("Name:");
            ui.set_next_item_width(290.0);
            ui.input_text("##new-local-style-name", &mut self.name_input)
                .build();
            crate::accessibility::record_input(ui, "Name", true);
            crate::accessibility::checkbox(ui, "Add to standard", &mut self.add_to_standard, true);
            let can_ok = !self.name_input.trim().is_empty();
            {
                let _dis = ui.begin_disabled(!can_ok);
                if crate::accessibility::button(ui, "OK", [0., 0.], can_ok) {
                    accepted = Some((
                        self.source_name.clone(),
                        self.name_input.trim().to_owned(),
                        self.add_to_standard,
                    ));
                    self.open = false;
                }
            }
            ui.same_line();
            if crate::accessibility::button(ui, "Cancel", [0., 0.], true) {
                self.open = false;
            }
        }
        self.open &= keep_open;
        accepted
    }
}

/// Dockable Style and Standard Editor for inspecting, editing, and copying local dimension styles.
pub(crate) struct DimensionStyleEditorDialog {
    dock_state: DockableState,
    open: bool,
    document: Option<u64>,
    active_tab: StyleEditorTab,
    selected_style_name: String,
    working: Option<DrawingDimensionStyle>,
    saved_snapshot: Option<DrawingDimensionStyle>,
    read_only_library: bool,
    new_dialog: NewLocalStyleDialog,
    pending_select_name: Option<String>,
}

impl Default for DimensionStyleEditorDialog {
    fn default() -> Self {
        Self {
            dock_state: DockableState::default(),
            open: false,
            document: None,
            active_tab: StyleEditorTab::Units,
            selected_style_name: String::new(),
            working: None,
            saved_snapshot: None,
            read_only_library: true,
            new_dialog: NewLocalStyleDialog::default(),
            pending_select_name: None,
        }
    }
}

impl DockableWindow for DimensionStyleEditorDialog {}

impl DimensionStyleEditorDialog {
    pub(crate) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        registry.register::<Self>(STYLE_EDITOR_WINDOW, &self.dock_state)?;
        self.new_dialog.register_dockable(registry)
    }

    pub(crate) fn is_open(&self) -> bool {
        self.open
    }

    pub(crate) fn sync_before_docking(&mut self, state: &GuiCommandState) {
        if self.open && self.document != state.document {
            self.close();
        }
        if let Some(pending) = self.pending_select_name.clone()
            && let Some(doc_id) = self.document
            && let Some(doc) = state.drawing_documents.get(&doc_id)
            && let Some(found) = doc
                .dimension_styles()
                .into_iter()
                .find(|s| s.name == pending)
        {
            self.selected_style_name = found.name.clone();
            self.working = Some(found.clone());
            self.saved_snapshot = Some(found);
            self.pending_select_name = None;
        }
        self.dock_state.set_open(self.open);
        self.new_dialog.sync_before_docking();
    }

    pub(crate) fn open_for(
        &mut self,
        document: u64,
        style: DrawingDimensionStyle,
        tab: StyleEditorTab,
    ) {
        self.document = Some(document);
        self.selected_style_name = style.name.clone();
        self.working = Some(style.clone());
        self.saved_snapshot = Some(style);
        self.active_tab = tab;
        self.read_only_library = true;
        self.open = true;
    }

    pub(crate) fn close(&mut self) {
        self.open = false;
        self.document = None;
        self.working = None;
        self.saved_snapshot = None;
        self.new_dialog.open = false;
    }

    fn is_dirty(&self) -> bool {
        self.working.is_some() && self.working != self.saved_snapshot
    }

    pub(crate) fn draw(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if !self.open {
            return;
        }
        let Some(doc_id) = self.document else {
            return;
        };
        let styles = state
            .drawing_documents
            .get(&doc_id)
            .map(|doc| doc.dimension_styles())
            .unwrap_or_default();

        let mut keep_open = true;
        if let Some(_win) = Self::dockable_window(ui, STYLE_EDITOR_WINDOW, &mut keep_open)
            .size([680.0, 440.0], imgui::Condition::FirstUseEver)
            .begin()
        {
            crate::accessibility::record_dialog(ui, STYLE_EDITOR_WINDOW);
            self.draw_header_and_toolbar(ui, doc_id, actions);
            ui.separator();
            ui.columns(2, "style-editor-columns", true);
            ui.set_column_width(0, 195.0);
            self.draw_style_tree(ui, &styles);
            ui.next_column();
            self.draw_tabs_and_body(ui);
            ui.columns(1, "style-editor-columns-end", false);
            ui.separator();
            self.draw_footer(ui, doc_id, actions);
        }
        if !keep_open {
            self.close();
        }
        if let Some((source_name, new_name, add_to_standard)) = self.new_dialog.draw(ui) {
            self.pending_select_name = Some(new_name.clone());
            actions.push(GuiShellAction::DrawingDimension(
                GuiDrawingDimensionAction::CopyStyle {
                    drawing: doc_id,
                    source_name,
                    new_name,
                    add_to_standard,
                },
            ));
        }
    }

    fn draw_header_and_toolbar(&mut self, ui: &Ui, doc_id: u64, actions: &mut Vec<GuiShellAction>) {
        if self.read_only_library {
            ui.text("Style Library: Read-Only");
            ui.same_line();
        }
        ui.text("Scope: Local Styles");
        let _ = crate::accessibility::button(ui, "Back", [0., 0.], true);
        ui.same_line();
        if crate::accessibility::button(ui, "New", [0., 0.], true)
            && !self.selected_style_name.is_empty()
        {
            self.new_dialog.open_for(&self.selected_style_name);
        }
        ui.same_line();
        let dirty = self.is_dirty();
        {
            let _dis = ui.begin_disabled(!dirty);
            if crate::accessibility::button(ui, "Save", [0., 0.], dirty)
                && let Some(style) = self.working.clone()
            {
                self.saved_snapshot = Some(style.clone());
                actions.push(GuiShellAction::DrawingDimension(
                    GuiDrawingDimensionAction::SaveStyle {
                        drawing: doc_id,
                        style: Box::new(style),
                    },
                ));
            }
            ui.same_line();
            if crate::accessibility::button(ui, "Reset", [0., 0.], dirty) {
                self.working = self.saved_snapshot.clone();
            }
        }
    }

    fn draw_style_tree(&mut self, ui: &Ui, styles: &[DrawingDimensionStyle]) {
        if let Some(_node) = ui.tree_node_config("Dimension").default_open(true).push() {
            for style in styles {
                let selected = self.selected_style_name == style.name;
                let picked = ui.selectable_config(&style.name).selected(selected).build();
                crate::accessibility::record_tree_item(ui, &style.name, true);
                if picked {
                    self.selected_style_name = style.name.clone();
                    self.working = Some(style.clone());
                    self.saved_snapshot = Some(style.clone());
                }
            }
        }
    }

    fn draw_tabs_and_body(&mut self, ui: &Ui) {
        for (idx, tab) in StyleEditorTab::ALL.into_iter().enumerate() {
            if idx > 0 && idx != 4 {
                ui.same_line();
            }
            let active = self.active_tab == tab;
            let _c = active
                .then(|| ui.push_style_color(imgui::StyleColor::Button, [0.16, 0.45, 0.78, 1.0]));
            let clicked = ui.small_button(tab.label());
            crate::accessibility::record_button(ui, tab.label(), true);
            if clicked {
                self.active_tab = tab;
            }
        }
        ui.separator();
        let Some(style) = self.working.as_mut() else {
            return;
        };
        match self.active_tab {
            StyleEditorTab::Units => draw_units_tab(ui, style),
            StyleEditorTab::AlternateUnits => draw_alternate_units_tab(ui, style),
            StyleEditorTab::Display => draw_display_tab(ui, style),
            StyleEditorTab::Text => draw_text_tab(ui, style),
            StyleEditorTab::Tolerance => draw_tolerance_tab(ui, style),
            StyleEditorTab::Options => draw_options_tab(ui, style),
            StyleEditorTab::NotesAndLeaders => draw_notes_tab(ui),
        }
    }

    fn draw_footer(&mut self, ui: &Ui, doc_id: u64, actions: &mut Vec<GuiShellAction>) {
        let _ = crate::accessibility::button(ui, "Import", [0., 0.], true);
        ui.same_line();
        if crate::accessibility::button(ui, "Save and Close", [0., 0.], true) {
            if let Some(style) = self.working.clone() {
                actions.push(GuiShellAction::DrawingDimension(
                    GuiDrawingDimensionAction::SaveStyle {
                        drawing: doc_id,
                        style: Box::new(style),
                    },
                ));
            }
            self.close();
        }
        ui.same_line();
        if crate::accessibility::button(ui, "Cancel", [0., 0.], true) {
            self.close();
        }
    }
}

fn draw_units_tab(ui: &Ui, style: &mut DrawingDimensionStyle) {
    ui.set_next_item_width(140.0);
    if let Some(_c) = ui.begin_combo("Linear Units", style.linear_unit.label()) {
        for unit in DrawingLinearUnit::ALL {
            let picked = ui
                .selectable_config(unit.label())
                .selected(style.linear_unit == unit)
                .build();
            crate::accessibility::record_list_item(ui, unit.label(), true);
            if picked {
                style.linear_unit = unit;
            }
        }
    }
    crate::accessibility::record_list_item(ui, "Linear Units", true);
    crate::accessibility::checkbox(ui, "Unit String", &mut style.unit_string, true);
    ui.text(format!(
        "Linear Format: Decimal   Precision: {}   Angular Format: Decimal Degrees   Angular Precision: {}",
        style.linear_precision, style.angular_precision
    ));
    crate::accessibility::checkbox(ui, "Leading Zeros", &mut style.leading_zeros, true);
    ui.same_line();
    crate::accessibility::checkbox(ui, "Trailing Zeros", &mut style.trailing_zeros, true);
}

fn draw_alternate_units_tab(ui: &Ui, style: &mut DrawingDimensionStyle) {
    crate::accessibility::checkbox(
        ui,
        "Display Alternate Units",
        &mut style.alternate_units_enabled,
        true,
    );
    ui.text("Alternate Units: Inches   Format: Decimal   Precision: 2");
    ui.text("Dual Format: [ Side by side ]  [ Below ]  [ Above ]");
}

fn draw_display_tab(ui: &Ui, style: &mut DrawingDimensionStyle) {
    ui.text(format!(
        "Line Type: Continuous   Weight: 0.25 mm   Terminator: {} ({:.1} mm)",
        style.arrowhead_style.label(),
        style.arrow_size_mm
    ));
    ui.text("Spacing Diagram: Part Offset 2.0 mm | Extension 2.0 mm | Origin Offset 1.0 mm | Spacing 6.0 mm");
}

fn draw_text_tab(ui: &Ui, style: &mut DrawingDimensionStyle) {
    ui.text(format!(
        "Primary Text Style: Note Text (ISO)   Size: {:.1} mm   Orientation: Parallel / Inline",
        style.text_height_mm
    ));
    ui.set_next_item_width(120.0);
    ui.input_text("Prefix", &mut style.prefix).build();
    crate::accessibility::record_input(ui, "Prefix", true);
    ui.same_line();
    ui.set_next_item_width(120.0);
    ui.input_text("Suffix", &mut style.suffix).build();
    crate::accessibility::record_input(ui, "Suffix", true);
}

fn draw_tolerance_tab(ui: &Ui, style: &mut DrawingDimensionStyle) {
    ui.set_next_item_width(200.0);
    if let Some(_c) = ui.begin_combo("Method", style.tolerance_method.label()) {
        for method in DrawingToleranceMethod::ALL {
            let picked = ui
                .selectable_config(method.label())
                .selected(style.tolerance_method == method)
                .build();
            crate::accessibility::record_list_item(ui, method.label(), true);
            if picked {
                style.tolerance_method = method;
            }
        }
    }
    crate::accessibility::record_list_item(ui, "Method", true);
    ui.text("Upper: 0.00   Lower: 0.00   Precision: 2   Display: Stacked");
}

fn draw_options_tab(ui: &Ui, style: &mut DrawingDimensionStyle) {
    ui.text(format!(
        "Arrowhead Placement: Inside ({})   Extension Lines: Visible",
        style.arrowhead_style.label()
    ));
    ui.text("Radius / Diameter: Leader from Center   Angular / Arc: Standard   Ordinate: Origin Indicator");
}

fn draw_notes_tab(ui: &Ui) {
    ui.text("Note Format: Hole / Chamfer / Punch   Values and Symbols: <<>>");
    ui.text("Leader Style: Default   Thread Formatting: ISO Metric");
}
