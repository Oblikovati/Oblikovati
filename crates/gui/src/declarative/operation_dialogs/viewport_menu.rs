// SPDX-License-Identifier: GPL-2.0-only
//! The menu of the right mouse button in the viewport. The host owns its commands (#4308, #4422).

use super::{marking_flick::MarkingFlick, menu_place::MenuPlace};
use crate::accessible_controls::AccessibleControls;
use crate::icons::GuiRibbonIcons;
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;
use oblikovati_command_core::MarkingMenuStyle;

const POPUP: &str = "##viewport-menu";
/// The quadrants of the API in the rows of a 3 x 3 grid; the cursor is at the empty center.
const GRID: [[Option<u8>; 3]; 3] = [
    [Some(7), Some(0), Some(1)],
    [Some(6), None, Some(2)],
    [Some(5), Some(4), Some(3)],
];
const ROW_HEIGHT: f32 = 28.;

/// One command of the menu.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiViewportMenuRow {
    pub label: String,
    /// The row shows a check mark, because its option is on.
    pub checked: bool,
    /// The host can start the command now.
    pub enabled: bool,
    pub action: GuiShellAction,
    /// The rows that open beside this row; `action` is then not used.
    pub rows: Vec<GuiViewportMenuRow>,
}

impl GuiViewportMenuRow {
    /// A row that starts `action`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{GuiShellAction, GuiViewportMenuRow};
    /// let row = GuiViewportMenuRow::new("Undo", GuiShellAction::Undo);
    /// assert!(row.enabled && !row.checked);
    /// ```
    pub fn new(label: &str, action: GuiShellAction) -> Self {
        Self {
            label: label.into(),
            checked: false,
            enabled: true,
            action,
            rows: Vec::new(),
        }
    }

    /// A row that opens `rows` beside it.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{GuiShellAction, GuiViewportMenuRow};
    /// let undo = GuiViewportMenuRow::new("Undo", GuiShellAction::Undo);
    /// assert_eq!(GuiViewportMenuRow::group("Edit", vec![undo]).rows.len(), 1);
    /// ```
    pub fn group(label: &str, rows: Vec<Self>) -> Self {
        Self {
            rows,
            ..Self::new(label, GuiShellAction::Home)
        }
    }
}

/// One command of the marking menu, in the direction of `quadrant` (0 is north, then clockwise).
#[derive(Clone, Debug, PartialEq)]
pub struct GuiMarkingSector {
    pub quadrant: u8,
    pub row: GuiViewportMenuRow,
}

/// The menu at the cursor; example: a new `token` opens it again at the new position.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GuiViewportMenu {
    pub token: u64,
    /// The commands around the cursor.
    pub sectors: Vec<GuiMarkingSector>,
    /// The commands in a list below them.
    pub rows: Vec<GuiViewportMenuRow>,
}

/// The parts of the window that decide how the menu looks.
pub(crate) struct ViewportMenuLook<'a> {
    pub icons: &'a GuiRibbonIcons,
    pub marking_menu_enabled: bool,
    pub can_repeat_wheel: bool,
}

/// The menu that this window opened last. It stays known when the host has no menu: the host keeps
/// the menu of a sketch that closed, and an old menu must not open with the next sketch.
#[derive(Default)]
pub(crate) struct ViewportMenuUi {
    opened: Option<u64>,
    is_shown: bool,
    repeat_wheel_requested: bool,
    place: MenuPlace,
    flick: MarkingFlick,
}

impl ViewportMenuUi {
    /// The menu was on the screen in the last frame that the window drew.
    pub(crate) fn is_shown(&self) -> bool {
        self.is_shown
    }

    /// Consume a request from the viewport menu to reopen the navigation wheel.
    pub(crate) fn take_repeat_wheel_request(&mut self) -> bool {
        std::mem::take(&mut self.repeat_wheel_requested)
    }

    pub(crate) fn draw(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        look: &ViewportMenuLook<'_>,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.flick.follow(ui);
        let menu = usable_menu(state, look);
        let token = menu.map(|menu| menu.token);
        let is_new = token.is_some() && token != self.opened;
        if is_new && crate::widget_abi::input_waits(ui) {
            return;
        }
        if self.opened.is_none() && token.is_none() {
            return self.is_shown = false;
        }
        self.show(ui, (state, look), (menu, is_new), actions);
        self.opened = token.or(self.opened);
    }

    fn show(
        &mut self,
        ui: &Ui,
        (state, look): (&GuiCommandState, &ViewportMenuLook<'_>),
        (menu, is_new): (Option<&GuiViewportMenu>, bool),
        actions: &mut Vec<GuiShellAction>,
    ) {
        let flicked = menu.and_then(|menu| self.flicked_action(state, menu, look));
        let radial = menu.is_some_and(|menu| shows_directions(state, menu, look));
        self.place.prepare(ui, is_new, radial.then_some(ROW_HEIGHT));
        if is_new && flicked.is_none() {
            ui.open_popup(POPUP);
        }
        // A flick or a tool started, or the sketch closed, thus the rows are not valid now.
        let menu = menu.filter(|_| flicked.is_none());
        actions.extend(flicked);
        let repeat = &mut self.repeat_wheel_requested;
        let size = draw_popup(ui, state, menu, look, repeat, actions);
        self.is_shown = self.place.note_size(size);
    }

    /// The command that a drag of the right button starts. The classic menu has no directions.
    fn flicked_action(
        &mut self,
        state: &GuiCommandState,
        menu: &GuiViewportMenu,
        look: &ViewportMenuLook<'_>,
    ) -> Option<GuiShellAction> {
        let row = self.flick.take_row(menu, ROW_HEIGHT)?;
        let starts = shows_directions(state, menu, look) && is_enabled(row, state);
        starts.then(|| row.action.clone())
    }
}

/// A menu without rows and sectors would be an empty window.
fn usable_menu<'a>(
    state: &'a GuiCommandState,
    look: &ViewportMenuLook<'_>,
) -> Option<&'a GuiViewportMenu> {
    let menu = state.viewport_menu.as_ref();
    menu.filter(|menu| shows_sectors(menu, look) || !menu.rows.is_empty())
}

/// The answer is the size of the menu window; `None` when the menu is closed.
fn draw_popup(
    ui: &Ui,
    state: &GuiCommandState,
    menu: Option<&GuiViewportMenu>,
    look: &ViewportMenuLook<'_>,
    repeat_wheel: &mut bool,
    actions: &mut Vec<GuiShellAction>,
) -> Option<[f32; 2]> {
    let _popup = ui.popup_menu(POPUP)?;
    let Some(menu) = menu else {
        ui.close_current_popup();
        return None;
    };
    let body = ui.begin_group();
    draw_popup_body(ui, state, menu, look, repeat_wheel, actions);
    body.end();
    leave_with_escape(ui);
    let (rows, border) = (ui.item_rect_size(), ui.clone_style().window_padding);
    Some([0, 1].map(|axis| rows[axis] + 2. * border[axis]))
}

/// Dear ImGui lets one Escape take back only the open group. A menu of the view closes completely,
/// but a menu of the ribbon keeps its parent (#4430).
fn leave_with_escape(ui: &Ui) {
    if ui.is_key_pressed_no_repeat(imgui::Key::Escape) {
        ui.close_current_popup();
    }
}

fn draw_popup_body(
    ui: &Ui,
    state: &GuiCommandState,
    menu: &GuiViewportMenu,
    look: &ViewportMenuLook<'_>,
    repeat_wheel: &mut bool,
    actions: &mut Vec<GuiShellAction>,
) {
    draw_repeat_wheel_row(ui, look.can_repeat_wheel, repeat_wheel);
    if shows_sectors(menu, look) {
        draw_sectors(ui, state, menu, look, actions);
    }
    for row in &menu.rows {
        draw_row(ui, state, row, actions);
    }
}

fn draw_repeat_wheel_row(ui: &Ui, can_repeat: bool, repeat_wheel: &mut bool) {
    if !can_repeat {
        return;
    }
    if ui.menu_row("Repeat Navigation Wheel") {
        *repeat_wheel = true;
    }
    ui.separator();
}

/// The classic menu is a list, thus it has no directions.
fn shows_directions(
    state: &GuiCommandState,
    menu: &GuiViewportMenu,
    look: &ViewportMenuLook<'_>,
) -> bool {
    shows_sectors(menu, look) && !state.sketch_classic_menu
}

fn shows_sectors(menu: &GuiViewportMenu, look: &ViewportMenuLook<'_>) -> bool {
    look.marking_menu_enabled && !menu.sectors.is_empty()
}

fn draw_sectors(
    ui: &Ui,
    state: &GuiCommandState,
    menu: &GuiViewportMenu,
    look: &ViewportMenuLook<'_>,
    actions: &mut Vec<GuiShellAction>,
) {
    if state.sketch_classic_menu {
        for sector in &menu.sectors {
            draw_row(ui, state, &sector.row, actions);
        }
    } else {
        draw_grid(ui, state, menu, look.icons, actions);
    }
    if !menu.rows.is_empty() {
        ui.separator();
    }
}

fn draw_grid(
    ui: &Ui,
    state: &GuiCommandState,
    menu: &GuiViewportMenu,
    icons: &GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    let style = state.marking_menu_display.style;
    let size = [cell_width(ui, menu, style), ROW_HEIGHT];
    for columns in GRID {
        draw_grid_row(ui, state, menu, columns, (icons, style, size), actions);
    }
}

fn draw_grid_row(
    ui: &Ui,
    state: &GuiCommandState,
    menu: &GuiViewportMenu,
    columns: [Option<u8>; 3],
    look: (&GuiRibbonIcons, MarkingMenuStyle, [f32; 2]),
    actions: &mut Vec<GuiShellAction>,
) {
    for (column, quadrant) in columns.into_iter().enumerate() {
        if column > 0 {
            ui.same_line();
        }
        match menu.sectors.iter().find(|s| Some(s.quadrant) == quadrant) {
            Some(s) => draw_sector(ui, state, &s.row, look, actions),
            None => ui.dummy(look.2),
        }
    }
}

/// All cells have one width, so that each command stays in its direction.
fn cell_width(ui: &Ui, menu: &GuiViewportMenu, style: MarkingMenuStyle) -> f32 {
    if style == MarkingMenuStyle::IconOnly {
        return ROW_HEIGHT;
    }
    let labels = menu.sectors.iter().map(|sector| &sector.row.label);
    let widest = labels.map(|label| ui.calc_text_size(label)[0]);
    widest.fold(0., f32::max) + 40.
}

fn draw_sector(
    ui: &Ui,
    state: &GuiCommandState,
    row: &GuiViewportMenuRow,
    (icons, style, size): (&GuiRibbonIcons, MarkingMenuStyle, [f32; 2]),
    actions: &mut Vec<GuiShellAction>,
) {
    let _disabled = ui.begin_disabled(!is_enabled(row, state));
    if draw_sector_button(ui, icons, row, style, size) {
        actions.push(row.action.clone());
        ui.close_current_popup();
    }
}

fn draw_sector_button(
    ui: &Ui,
    icons: &GuiRibbonIcons,
    row: &GuiViewportMenuRow,
    style: MarkingMenuStyle,
    size: [f32; 2],
) -> bool {
    let glyph =
        crate::icons::action_glyph(&row.action).filter(|_| style != MarkingMenuStyle::TextOnly);
    let shows_text = style != MarkingMenuStyle::IconOnly;
    let pressed = match glyph {
        Some(glyph) => icons.cell_button(ui, &row.label, glyph, size, shows_text),
        None => crate::widget_abi::button(ui, &row.label, size),
    };
    if !shows_text && ui.is_item_hovered() {
        ui.tip_text(&row.label);
    }
    pressed
}

fn is_enabled(row: &GuiViewportMenuRow, state: &GuiCommandState) -> bool {
    row.enabled && row.action.enabled(state)
}

fn draw_row(
    ui: &Ui,
    state: &GuiCommandState,
    row: &GuiViewportMenuRow,
    actions: &mut Vec<GuiShellAction>,
) {
    if !row.rows.is_empty() {
        return draw_group(ui, state, row, actions);
    }
    let enabled = is_enabled(row, state);
    let item = ui.menu_row_config(&row.label).selected(row.checked);
    if item.enabled(enabled).build() {
        actions.push(row.action.clone());
    }
}

/// A row that opens more rows beside it.
fn draw_group(
    ui: &Ui,
    state: &GuiCommandState,
    group: &GuiViewportMenuRow,
    actions: &mut Vec<GuiShellAction>,
) {
    let opened = ui.sub_menu_enabled(&group.label, group.enabled);
    if opened.is_some() {
        for row in &group.rows {
            draw_row(ui, state, row, actions);
        }
    }
}
