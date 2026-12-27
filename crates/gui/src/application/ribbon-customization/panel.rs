// SPDX-License-Identifier: GPL-2.0-only
//! Render applied commands through the same actions as the built-in ribbon.
use super::{Command, RibbonCustomization, state::Entry};
use crate::accessible_controls::AccessibleControls;
use crate::application::viewport_orientation::ZoomAction;
use crate::icons::{GuiRibbonIcons, IconGlyph};
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;

impl RibbonCustomization {
    #[cfg(test)]
    pub(crate) fn seed_all_commands_for_test(&mut self, tab: crate::ribbon::RibbonTab) {
        let entries = [
            Command::Separator,
            Command::Drawing2D,
            Command::Pdf3D,
            Command::ExportPdf3D,
            Command::ZParallel,
            Command::Sketches,
            Command::Annotations,
            Command::Tool(crate::GuiSketchTool::Line),
            Command::Constraint(crate::GuiSketchConstraint::Coincident),
            Command::Dimension,
            Command::Measure,
            Command::CancelSketch,
            Command::FinishSketch,
            Command::Zoom(ZoomAction::Zoom),
            Command::Zoom(ZoomAction::All),
            Command::Zoom(ZoomAction::Window),
            Command::Zoom(ZoomAction::Selected),
        ]
        .into_iter()
        .enumerate()
        .map(|(i, command)| Entry {
            command,
            large: i % 2 == 0,
            text: i % 3 != 0,
            expanded: i >= 12,
        })
        .collect();
        self.draft.applied_mut(tab, entries);
    }

    /// Report whether the ribbon still shows the applied panel, such as on Tools during Apply.
    pub(crate) fn has_panel(&self, tab: crate::ribbon::RibbonTab) -> bool {
        self.open.is_open() && self.draft.retained_panels.contains(&tab)
            || self
                .draft
                .applied(tab)
                .iter()
                .any(|entry| entry.command != Command::Separator)
    }

    /// Measure active commands using the same cells that the normal ribbon draws.
    pub(crate) fn main_panel_width(
        &self,
        ui: &Ui,
        tab: crate::ribbon::RibbonTab,
        icons: &GuiRibbonIcons,
    ) -> f32 {
        let spacing = ui.clone_style().item_spacing[0];
        self.draft
            .applied(tab)
            .iter()
            .filter(|entry| !entry.expanded)
            .enumerate()
            .map(|(i, e)| (if i == 0 { 0. } else { spacing }) + entry_width(ui, icons, e))
            .sum()
    }

    pub(crate) fn draw_panel(
        &mut self,
        ui: &Ui,
        (tab, expanded): (crate::ribbon::RibbonTab, Option<bool>),
        ctx: (&GuiCommandState, &crate::icons::GuiRibbonIcons),
        actions: &mut Vec<GuiShellAction>,
    ) -> bool {
        let entries = self.draft.applied(tab).to_vec();
        let (mut right_clicked, origin) = (false, ui.cursor_pos());
        let normal = ctx.1.appearance == crate::ribbon_command_layout::RibbonAppearance::Normal;
        for (count, (index, entry)) in entries
            .iter()
            .enumerate()
            .filter(|(_, e)| expanded.is_none_or(|shown| e.expanded == shown))
            .enumerate()
        {
            let slot = EntrySlot::new(tab, index, count, origin, normal);
            right_clicked |= self.draw_panel_entry(ui, slot, entry, ctx, actions);
        }
        right_clicked
    }

    fn draw_panel_entry(
        &mut self,
        ui: &Ui,
        slot: EntrySlot,
        entry: &Entry,
        ctx: (&GuiCommandState, &GuiRibbonIcons),
        actions: &mut Vec<GuiShellAction>,
    ) -> bool {
        position_entry(ui, ctx.1, slot.origin, slot.count, slot.normal);
        let _id = ui.push_id(format!("custom-command-{}", slot.index));
        let label = command_label(entry, slot.normal);
        let _name =
            crate::declarative::accessible_values::name_hidden_caption(entry.command.label());
        let size = entry_size(entry, ctx.1, slot.count, slot.normal);
        let spec = (entry.command, label, size, slot.normal);
        self.draw_entry_command(ui, spec, ctx, actions);
        entry.command != Command::Separator
            && self.command_menu(ui, slot.tab, entry.command, entry.expanded)
    }

    fn draw_entry_command(
        &mut self,
        ui: &Ui,
        (cmd, label, size, normal): (Command, &str, [f32; 2], bool),
        ctx: (&GuiCommandState, &GuiRibbonIcons),
        actions: &mut Vec<GuiShellAction>,
    ) {
        if let Some(action) = shell_action_for_command(cmd) {
            return ctx
                .1
                .command_button(ui, label, action, ctx.0, size, actions);
        }
        match cmd {
            Command::Sketches => sketch_visibility(ui, (label, size), ctx, actions),
            Command::CancelSketch => draw_cancel_sketch(ui, label, size),
            Command::Zoom(z) => self.draw_zoom_command(ui, (label, size), ctx, z),
            Command::Separator => separator(ui, if normal { [8., 58.] } else { size }),
            _ => draw_unavailable_command(ui, cmd, label, size, ctx.1),
        }
    }

    fn draw_zoom_command(
        &mut self,
        ui: &Ui,
        layout: (&str, [f32; 2]),
        ctx: (&GuiCommandState, &GuiRibbonIcons),
        zoom: ZoomAction,
    ) {
        if zoom_button(ui, layout, ctx, zoom) {
            self.pending_zoom = Some(zoom);
        }
    }

    fn command_menu(
        &mut self,
        ui: &Ui,
        tab: crate::ribbon::RibbonTab,
        cmd: Command,
        exp: bool,
    ) -> bool {
        let right = right_clicked_item(ui);
        if right {
            ui.open_popup("##custom-command-context");
        }
        if let Some(_popup) = ui.popup_menu("##custom-command-context") {
            self.command_menu_items(ui, tab, cmd, exp);
        }
        right
    }

    fn command_menu_items(
        &mut self,
        ui: &Ui,
        tab: crate::ribbon::RibbonTab,
        cmd: Command,
        exp: bool,
    ) {
        let label = if exp {
            "Move to Main Panel"
        } else {
            "Move to Expanded Panel"
        };
        if ui.menu_row(label)
            && let Err(err) = self.relocate_command(tab, cmd, !exp)
        {
            (self.command_error, self.command_error_opening) = (Some(err), true);
        }
    }
}

struct EntrySlot {
    tab: crate::ribbon::RibbonTab,
    index: usize,
    count: usize,
    origin: [f32; 2],
    normal: bool,
}

impl EntrySlot {
    fn new(
        tab: crate::ribbon::RibbonTab,
        index: usize,
        count: usize,
        origin: [f32; 2],
        normal: bool,
    ) -> Self {
        Self {
            tab,
            index,
            count,
            origin,
            normal,
        }
    }
}

fn entry_size(entry: &Entry, icons: &GuiRibbonIcons, count: usize, normal: bool) -> [f32; 2] {
    if normal {
        normal_size(entry)
    } else {
        icons.appearance.cell(count).1
    }
}

fn right_clicked_item(ui: &Ui) -> bool {
    ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED)
        && ui.is_mouse_clicked(imgui::MouseButton::Right)
}

fn entry_width(ui: &Ui, icons: &GuiRibbonIcons, entry: &Entry) -> f32 {
    if entry.command == Command::Separator {
        8.
    } else {
        icons.normal_button_width(ui, command_label(entry, true), normal_size(entry))
    }
}

fn position_entry(ui: &Ui, icons: &GuiRibbonIcons, origin: [f32; 2], count: usize, normal: bool) {
    if normal && count > 0 {
        ui.same_line();
    } else if !normal {
        icons.cursor(ui, origin, icons.appearance.cell(count).0);
    }
}

fn shell_action_for_command(command: Command) -> Option<GuiShellAction> {
    Some(match command {
        Command::Tool(tool) => GuiShellAction::PlaceSketchTool(tool),
        Command::Constraint(c) => GuiShellAction::ConstrainSketch(c),
        Command::Dimension => GuiShellAction::Dimension(crate::GuiDimensionAction::Start),
        Command::Measure => GuiShellAction::Command("Inspect.Measure"),
        Command::FinishSketch => GuiShellAction::FinishSketch,
        _ => return None,
    })
}

fn draw_cancel_sketch(ui: &Ui, label: &str, size: [f32; 2]) {
    let _disabled = ui.begin_disabled(true);
    let caption = if label == "##icon-only" { "×" } else { label };
    crate::widget_abi::button(ui, caption, size);
    if ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED) {
        ui.tip_text("Cancel Sketch is unavailable in this build.");
    }
}

fn draw_unavailable_command(
    ui: &Ui,
    command: Command,
    label: &str,
    size: [f32; 2],
    icons: &GuiRibbonIcons,
) {
    let _disabled = ui.begin_disabled(true);
    let glyph = match command {
        Command::Annotations => IconGlyph::Annotation,
        Command::ZParallel => IconGlyph::Parallel,
        _ => IconGlyph::NewDrawing,
    };
    icons.button(ui, label, glyph, size);
    if command != Command::Annotations
        && ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED)
    {
        super::locations::show_unavailable(ui, command);
    }
}

fn command_label(entry: &Entry, normal: bool) -> &str {
    if entry.text || !normal {
        entry.command.label()
    } else {
        "##icon-only"
    }
}

fn normal_size(entry: &Entry) -> [f32; 2] {
    match (entry.large, entry.text) {
        (true, _) => [90., 58.],
        (false, true) => [90., 26.],
        (false, false) => [26., 26.],
    }
}
fn zoom_glyph(zoom: ZoomAction) -> IconGlyph {
    match zoom {
        ZoomAction::All => IconGlyph::ZoomAll,
        ZoomAction::Window => IconGlyph::ZoomWindow,
        ZoomAction::Zoom | ZoomAction::Selected => IconGlyph::Find,
    }
}
fn zoom_button(
    ui: &Ui,
    (label, size): (&str, [f32; 2]),
    (state, icons): (&GuiCommandState, &GuiRibbonIcons),
    zoom: ZoomAction,
) -> bool {
    let part_or_sketch = matches!(
        state.authoring,
        crate::GuiAuthoringContext::Part | crate::GuiAuthoringContext::Sketch
    );
    let _disabled = ui.begin_disabled(!(state.view_axes.is_some() && part_or_sketch));
    let pressed = icons.button(ui, label, zoom_glyph(zoom), size);
    if label == "##icon-only" && ui.is_item_hovered() {
        ui.tip_text(zoom.label());
    }
    pressed
}
fn separator(ui: &Ui, size: [f32; 2]) {
    let [x, y] = ui.cursor_screen_pos();
    ui.get_window_draw_list()
        .add_line(
            [x + 3., y + 2.],
            [x + 3., y + size[1] - 2.],
            ui.style_color(imgui::StyleColor::Separator),
        )
        .build();
    ui.dummy([8., size[1]]);
}
fn sketch_visibility(
    ui: &Ui,
    (label, size): (&str, [f32; 2]),
    (state, icons): (&GuiCommandState, &GuiRibbonIcons),
    actions: &mut Vec<GuiShellAction>,
) {
    let sketches = state.browser.as_ref().map_or(&[][..], |b| &b.sketches);
    let disabled = ui.begin_disabled(sketches.is_empty() || state.transaction_open);
    let pressed = icons.button(ui, label, IconGlyph::CreateSketch, size);
    drop(disabled);
    if let Some(document) = state.document.filter(|_| pressed) {
        push_sketch_visibility(document, sketches, actions);
    }
}

fn push_sketch_visibility(
    document: u64,
    sketches: &[crate::GuiBrowserSketch],
    actions: &mut Vec<GuiShellAction>,
) {
    let visible = !sketches.iter().any(|row| row.visible);
    for row in sketches {
        actions.push(GuiShellAction::SetSketchVisibility {
            document,
            sketch: row.id,
            visible,
        });
    }
}
