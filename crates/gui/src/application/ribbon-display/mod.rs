// SPDX-License-Identifier: GPL-2.0-only
//! How much of the ribbon stays open, and the temporary panel that shows what a mode hides.
use crate::ribbon::RibbonTab;
use crate::ribbon_panels::RibbonPanel;
use imgui::Ui;
use std::collections::BTreeSet;
mod appearance_menu;
mod context_bounds;
mod display_control;
use context_bounds::submenu_row_pressed;
pub(crate) use display_control::DENSITY_CONTROL_WIDTH;
mod docking_menu;
mod menus;
mod panel_selector;
pub(crate) use panel_selector::PANEL_SELECTOR_WIDTH;
const CYCLE: [RibbonDisplay; 4] = [
    RibbonDisplay::Full,
    RibbonDisplay::PanelButtons,
    RibbonDisplay::PanelTitles,
    RibbonDisplay::Tabs,
];
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum RibbonDisplay {
    #[default]
    Full,
    PanelButtons,
    PanelTitles,
    Tabs,
}
impl RibbonDisplay {
    /// The band height this mode leaves the workspace; example: `mode.band_height()`.
    pub(crate) fn band_height(self) -> f32 {
        match self {
            Self::Full => 158.,
            Self::PanelButtons => 122.,
            Self::PanelTitles => 102.,
            Self::Tabs => 80.,
        }
    }
    /// The size of a group's button; only a compact mode has them.
    pub(crate) fn group_button(self) -> Option<[f32; 2]> {
        match self {
            Self::PanelButtons => Some([108., 36.]),
            Self::PanelTitles => Some([108., 18.]),
            Self::Full | Self::Tabs => None,
        }
    }
    fn menu_label(self) -> Option<&'static str> {
        match self {
            Self::Tabs => Some("Minimize to Tabs"),
            Self::PanelTitles => Some("Minimize to Panel Titles"),
            Self::PanelButtons => Some("Minimize to Panel Buttons"),
            Self::Full => None,
        }
    }
}
/// Where the ribbon sits around the workspace.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum RibbonPlacement {
    #[default]
    Top,
    Left,
    Right,
    Floating,
}
/// Where a side ribbon's temporary panel opens: beside the group button that asked for it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SideAnchor {
    pub x: f32,
    pub y: f32,
    /// The panel ends at `x` rather than starting there, on a right-docked ribbon.
    pub ends_at_x: bool,
}
const CONTEXT_MENU: &str = "##ribbon-context";
const SHOW_PANELS: &str = "##show-panels";
const DOCKING_POSITIONS: [(&str, RibbonPlacement); 3] = [
    ("Top", RibbonPlacement::Top),
    ("Left", RibbonPlacement::Left),
    ("Right", RibbonPlacement::Right),
];
/// What the temporary panel below the ribbon shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TemporaryPanel {
    Group(RibbonPanel),
    WholeTab,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct MinimizedMode(Option<RibbonDisplay>);
impl Default for MinimizedMode {
    fn default() -> Self {
        Self(Some(RibbonDisplay::Tabs))
    }
}
#[derive(Debug, Default)]
struct RibbonDisplayInternal {
    /// `None` cycles through every mode; a choice alternates between it and the full ribbon.
    minimized: MinimizedMode,
    control_press: crate::popup_press::PopupPress<()>,
    menu_press: crate::popup_press::PopupPress<()>,
    selector_press: crate::popup_press::PopupPress<RibbonPlacement>,
    pending_keyboard_group: Option<RibbonPanel>,
    tab_release_consumed: bool,
    context_requested: bool,
    context_title: Option<RibbonPanel>,
    retain_appearance_on_escape: bool,
    context_relocated: Option<(RibbonTab, RibbonPanel)>,
    context_expansion: Option<(RibbonTab, RibbonPanel)>,
    context_command: Option<&'static str>,
    context_had_submenu: bool,
    context_bounds: Option<[[f32; 2]; 2]>,
    submenu_bounds: Option<[[f32; 2]; 2]>,
    docking_selected: bool,
    docking_open: bool,
    docking_hover_blocked: bool,
    customize_requested: bool,
    reset_requested: bool,
    /// A choice in Show Panels ends the whole menu, as a choice in any other row does.
    close_context_menu: bool,
    close_unpinned_expansion: bool,
    selector_keyboard_started: bool,
    selector_focused_panel: Option<RibbonPanel>,
    display_menu_cursor: Option<usize>,
}
#[derive(Debug)]
pub(crate) struct RibbonDisplayState {
    pub mode: RibbonDisplay,
    pub appearance: crate::ribbon_command_layout::RibbonAppearance,
    pub temporary: Option<TemporaryPanel>,
    pub temporary_focus: bool,
    pub temporary_escape_consumed: bool,
    pub keep_temporary_on_click: bool,
    pub temporary_anchor: f32,
    pub placement: RibbonPlacement,
    pub side_anchor: Option<SideAnchor>,
    pub(crate) selector_open: bool,
    pub(crate) selector_pointer_inside: bool,
    pub(crate) selector_trigger: Option<[[f32; 2]; 2]>,
    pub(crate) selector_escape: bool,
    /// Panels a user has hidden, per tab; they stay listed in Show Panels.
    pub hidden_panels: BTreeSet<(RibbonTab, RibbonPanel)>,
    pub show_panel_titles: bool,
    internal: RibbonDisplayInternal,
}
const DEFAULT_HIDDEN_PANELS: &[(RibbonTab, RibbonPanel)] = &[
    (RibbonTab::Model, RibbonPanel::PartPrimitives),
    (RibbonTab::Model, RibbonPanel::Parameters),
    (RibbonTab::Model, RibbonPanel::PartPlastic),
    (RibbonTab::Model, RibbonPanel::ToolMeasure),
    (RibbonTab::Model, RibbonPanel::Insert),
    (RibbonTab::Model, RibbonPanel::PartHarness),
    (RibbonTab::Model, RibbonPanel::PartFactory),
    (RibbonTab::Sketch, RibbonPanel::Layout),
    (RibbonTab::Sketch, RibbonPanel::Parameters),
    (RibbonTab::Tools, RibbonPanel::ToolTutorials),
    (RibbonTab::Tools, RibbonPanel::UserCommands),
];
impl Default for RibbonDisplayState {
    fn default() -> Self {
        Self {
            mode: RibbonDisplay::Full,
            appearance: Default::default(),
            temporary: None,
            temporary_focus: false,
            temporary_escape_consumed: false,
            keep_temporary_on_click: false,
            temporary_anchor: 8.,
            placement: RibbonPlacement::default(),
            side_anchor: None,
            selector_open: false,
            selector_pointer_inside: false,
            selector_trigger: None,
            selector_escape: false,
            hidden_panels: DEFAULT_HIDDEN_PANELS.iter().copied().collect(),
            show_panel_titles: true,
            internal: Default::default(),
        }
    }
}
impl RibbonDisplayState {
    pub(crate) fn retain_appearance_on_escape(&self) -> bool {
        self.internal.retain_appearance_on_escape
    }
    pub(crate) fn clear_workspace_temporary(&mut self) {
        self.temporary = None;
        self.temporary_focus = false;
        self.side_anchor = None;
        self.keep_temporary_on_click = false;
    }
    /// Expand a new tab after an open compact panel; for example, Create to Annotate (#3856).
    pub(crate) fn switch_from_open_compact_panel(&mut self) {
        // A full ribbon also opens a panel that has no room below its button (#4429).
        let minimized = self.mode == RibbonDisplay::PanelButtons;
        if (minimized || self.mode == RibbonDisplay::Full)
            && matches!(self.temporary, Some(TemporaryPanel::Group(_)))
        {
            self.temporary = None;
            self.mode = RibbonDisplay::Full;
        }
    }
    /// A wider window gives a panel its place on the ribbon again, thus its window closes.
    pub(crate) fn close_panel_with_room(&mut self, panel: RibbonPanel) {
        let is_open = self.temporary == Some(TemporaryPanel::Group(panel));
        if self.mode == RibbonDisplay::Full && is_open {
            self.temporary = None;
        }
    }
    pub(crate) fn open_temporary(&mut self, panel: TemporaryPanel) {
        if self.temporary != Some(panel) {
            self.temporary_focus = true;
        }
        self.temporary = Some(panel);
    }
    pub(crate) fn request_keyboard_group(&mut self, panel: RibbonPanel) {
        self.internal.pending_keyboard_group = Some(panel);
    }
    pub(crate) fn take_keyboard_group(&mut self, panel: RibbonPanel) -> bool {
        if self.internal.pending_keyboard_group != Some(panel) {
            return false;
        }
        self.internal.pending_keyboard_group = None;
        true
    }
    /// What the display control will do next, for its tooltip.
    fn control_tooltip(&self) -> &'static str {
        let mut next = RibbonDisplayState {
            mode: self.mode,
            ..Default::default()
        };
        next.internal.minimized = self.internal.minimized;
        next.advance();
        next.mode.menu_label().unwrap_or("Show Full Ribbon")
    }
    /// Move the ribbon; a temporary panel opened for the old place closes.
    pub(crate) fn place(&mut self, placement: RibbonPlacement) {
        self.placement = placement;
        self.internal.docking_selected = true;
        self.temporary = None;
        self.side_anchor = None;
    }
    fn toggle_panel(&mut self, tab: RibbonTab, panel: RibbonPanel) {
        if !self.hidden_panels.remove(&(tab, panel)) {
            self.hidden_panels.insert((tab, panel));
            if self.temporary == Some(TemporaryPanel::Group(panel)) {
                self.temporary = None;
                self.side_anchor = None;
            }
        }
    }
    pub(crate) fn sync_tools_user_commands(&mut self, had: bool, has: bool) {
        if has != had {
            let key = (RibbonTab::Tools, RibbonPanel::UserCommands);
            if has {
                self.hidden_panels.remove(&key);
            } else {
                self.hidden_panels.insert(key);
            }
        }
    }
    pub(crate) fn interface_export<'a>(
        &'a self,
        quick_access: &'a crate::application::quick_access_toolbar::QuickAccessToolbar,
        workspace: &'a crate::application::workspace_layout::WorkspaceLayout,
    ) -> crate::application::ribbon_customization::interface_export::InterfaceExport<'a> {
        crate::application::ribbon_customization::interface_export::InterfaceExport {
            ribbon: self,
            quick_access,
            marking_menu_enabled: workspace.marking_menu_enabled,
            mini_toolbar_visible: workspace.selection_toolbar_visible,
        }
    }
    pub(crate) fn take_customization_request(&mut self) -> bool {
        std::mem::take(&mut self.internal.customize_requested)
    }
    /// Open ribbon reset confirmation; example: `display.request_reset()`.
    pub(crate) fn request_reset(&mut self) {
        self.internal.reset_requested = true;
    }
    /// Consume a reset request; example: `display.take_reset_request()`.
    pub(crate) fn take_reset_request(&mut self) -> bool {
        std::mem::take(&mut self.internal.reset_requested)
    }
    /// A double click on the active tab acts like the display control. Its own release must not
    /// then open the whole-tab panel that a plain tab click opens in tabs-only mode.
    pub(crate) fn advance_from_tab(&mut self) {
        self.advance();
        self.internal.tab_release_consumed = true;
    }
    /// Whether this tab release opens the whole-tab panel; example: in tabs-only mode.
    pub(crate) fn take_tab_release(&mut self) -> bool {
        !std::mem::take(&mut self.internal.tab_release_consumed) && self.mode == RibbonDisplay::Tabs
    }
    fn advance(&mut self) {
        self.temporary = None;
        self.mode = match self.internal.minimized.0 {
            None => {
                let at = CYCLE
                    .iter()
                    .position(|mode| *mode == self.mode)
                    .unwrap_or(0);
                CYCLE[(at + 1) % CYCLE.len()]
            }
            Some(choice) if self.mode == choice => RibbonDisplay::Full,
            Some(choice) => choice,
        };
    }
    fn choose(&mut self, choice: RibbonDisplay) {
        self.temporary = None;
        self.internal.minimized.0 = Some(choice);
        self.mode = choice;
    }
    fn cycle_through_all(&mut self) {
        self.internal.minimized.0 = None;
    }
    /// The selector dismisses on press, so the item beneath it must receive that press too.
    pub(crate) fn selector_pointer_press(&self, ui: &Ui) -> bool {
        Self::selector_pointer_press_when(ui, self.selector_open)
    }
    /// Check the prior selector state before ImGui closes it on this press.
    /// Example: `RibbonDisplayState::selector_pointer_press_when(ui, was_open)`.
    pub(crate) fn selector_pointer_press_when(ui: &Ui, selector_open: bool) -> bool {
        if !selector_open || !ui.is_mouse_clicked(imgui::MouseButton::Left) {
            return false;
        }
        let [left, top] = ui.item_rect_min();
        let [right, bottom] = ui.item_rect_max();
        let [x, y] = ui.io().mouse_pos;
        (left..=right).contains(&x) && (top..=bottom).contains(&y)
    }
    fn display_menu_keyboard(&mut self, ui: &Ui) -> Option<usize> {
        let cur = &mut self.internal.display_menu_cursor;
        if ui.is_mouse_clicked(imgui::MouseButton::Left) {
            *cur = None;
        }
        if ui.is_key_pressed_no_repeat(imgui::Key::DownArrow) {
            *cur = Some(cur.map_or(0, |index| (index + 1).min(3)));
        } else if ui.is_key_pressed_no_repeat(imgui::Key::UpArrow) {
            *cur = Some(cur.map_or(3, |index| index.saturating_sub(1)));
        }
        let enter = ui.is_key_pressed_no_repeat(imgui::Key::Enter)
            || ui.is_key_pressed_no_repeat(imgui::Key::KeypadEnter);
        enter.then_some(*cur).flatten()
    }
}
#[cfg(test)]
mod tests;
