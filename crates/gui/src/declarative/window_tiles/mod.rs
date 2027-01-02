// SPDX-License-Identifier: GPL-2.0-only
//! Several document windows at one time in the document area: Arrange, Horizontal Tile, Vertical
//! Tile, and Restore All (#4422).
//!
//! The window in front keeps the live view, which the renderer draws below the GUI. A drawing
//! behind it draws its sheet here, and a model behind it shows a picture that the host renders.
use crate::application::document_creation::workspaces::WorkspaceArea;
use crate::application::document_tabs::windows::{TabRow, activation, is_active_window, tab_rows};
use crate::declarative::drawing_sheet::{SheetView, centered_text};
use crate::{GuiAtlas, GuiCommandState, GuiShellAction, GuiTextureKey, GuiTextureResources};
use imgui::{Condition, StyleColor, Ui, WindowFlags};
use std::collections::BTreeMap;

mod layout;
use layout::{CAPTION_HEIGHT, content, frames};

/// The type that the wire rows give to a drawing.
const DRAWING_TYPE: &str = "drawing";
const CAPTION_PADDING: [f32; 2] = [8., 5.];

/// How the open document windows share the document area.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiWindowArrangement {
    /// The window in front fills the area.
    #[default]
    Restored,
    /// The windows are one behind the other, with all captions in view.
    Cascade,
    /// The windows are one above the other.
    HorizontalTile,
    /// The windows are side by side.
    VerticalTile,
    /// The four views of the document in front, in two rows.
    FourView,
}

impl GuiWindowArrangement {
    /// The rows of the window menus, in their order.
    pub(crate) const ROWS: [(&'static str, Self); 4] = [
        ("Arrange", Self::Cascade),
        ("Horizontal Tile", Self::HorizontalTile),
        ("Vertical Tile", Self::VerticalTile),
        ("Restore All", Self::Restored),
    ];
}

/// One document window with its part of the frame, for the host that moves and renders its view.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiWindowTile {
    pub window: u64,
    pub document: u64,
    /// `[left, top, right, bottom]` in framebuffer pixels.
    pub region: [u32; 4],
    /// The window is behind the one in front, and its model is in view: the host gives its picture.
    pub needs_picture: bool,
}

struct PlacedWindow {
    window: u64,
    document: u64,
    name: String,
    frame: WorkspaceArea,
    front: bool,
    drawing: bool,
    /// What a click on this window asks for; nothing for the window in front.
    activation: Option<GuiShellAction>,
}

/// The arrangement of the windows, and what the windows behind the front one show.
#[derive(Default)]
pub(crate) struct WindowTiles {
    arrangement: GuiWindowArrangement,
    placed: Vec<PlacedWindow>,
    outer: Option<WorkspaceArea>,
    pictures: BTreeMap<u64, GuiAtlas>,
    sheets: BTreeMap<u64, SheetView>,
}

impl WindowTiles {
    /// Divide `area`, and return the part for the window in front.
    /// Example: `tiles.place(area, &state, &detached, home_active)` before the document draws.
    pub(crate) fn place(
        &mut self,
        area: WorkspaceArea,
        state: &GuiCommandState,
        detached: &[u64],
        home_active: bool,
    ) -> WorkspaceArea {
        self.outer = Some(area);
        self.placed = if home_active {
            Vec::new()
        } else {
            placed_windows(self.arrangement, area, shown_rows(state, detached), state)
        };
        self.forget_closed(state);
        let front = self.placed.iter().find(|tile| tile.front);
        front.map_or(area, |tile| content(tile.frame))
    }

    fn forget_closed(&mut self, state: &GuiCommandState) {
        let open: Vec<u64> = tab_rows(state).iter().map(|tab| tab.window).collect();
        self.pictures.retain(|window, _| open.contains(window));
        self.sheets.retain(|window, _| open.contains(window));
    }

    /// Take the arrangements out of the actions of this frame: only the GUI needs them.
    pub(crate) fn take_arrangement(&mut self, actions: &mut Vec<GuiShellAction>) {
        actions.retain(|action| match action {
            GuiShellAction::ArrangeWindows(arrangement) => {
                self.arrangement = *arrangement;
                false
            }
            _ => true,
        });
    }

    /// The windows of this frame for the host; empty while one window fills the area.
    pub(crate) fn output(&self, scale: [f32; 2], extent: [u32; 2]) -> Vec<GuiWindowTile> {
        let in_view = self.arrangement != GuiWindowArrangement::Cascade;
        let tiles = self.placed.iter().filter_map(|tile| {
            Some(GuiWindowTile {
                window: tile.window,
                document: tile.document,
                region: content(tile.frame).framebuffer_region(scale, extent)?,
                needs_picture: in_view && !tile.front && !tile.drawing,
            })
        });
        tiles.collect()
    }

    pub(crate) fn receive_picture(&mut self, window: u64, picture: GuiAtlas) {
        self.pictures.insert(window, picture);
    }

    /// Bind the picture of each window behind the front one to this frame.
    pub(crate) fn frame_resources(
        &self,
        base: GuiTextureResources,
    ) -> Result<GuiTextureResources, String> {
        let mut all = base;
        for (index, tile) in self.placed.iter().enumerate() {
            if let Some(picture) = self.pictures.get(&tile.window) {
                all = all.with_color(picture_key(index)?, picture.clone())?;
            }
        }
        Ok(all)
    }

    /// Draw the captions and the windows behind the front one.
    /// Example: `tiles.panel(ui, &state, &mut actions)` once in each frame.
    pub(crate) fn panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let placed = std::mem::take(&mut self.placed);
        if self.arrangement == GuiWindowArrangement::Cascade {
            self.cascade(ui, &placed, actions);
        } else {
            self.side_by_side(ui, &placed, state, actions);
        }
        self.placed = placed;
    }

    fn side_by_side(
        &mut self,
        ui: &Ui,
        placed: &[PlacedWindow],
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        for (index, tile) in placed.iter().enumerate() {
            caption_window(ui, tile, actions);
            if !tile.front {
                self.back_window(ui, (index, tile), state, actions);
            }
        }
    }

    /// The covered windows: without them the live view would show around the front window.
    ///
    /// Their title bars are part of one window. A window for each would have no certain order,
    /// because Dear ImGui puts a new background window behind the older ones.
    fn cascade(&self, ui: &Ui, placed: &[PlacedWindow], actions: &mut Vec<GuiShellAction>) {
        let (Some(outer), Some(front)) = (self.outer, placed.last()) else {
            return;
        };
        let [above, beside] = around(outer, front.frame);
        tile_window(ui, "##cascade-beside", beside, || outlines(ui, placed));
        tile_window(ui, "##cascade-above", above, || {
            outlines(ui, placed);
            for tile in placed.iter().filter(|tile| !tile.front) {
                caption(ui, tile, actions);
            }
        });
        caption_window(ui, front, actions);
    }

    fn back_window(
        &mut self,
        ui: &Ui,
        (index, tile): (usize, &PlacedWindow),
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let area = content(tile.frame);
        tile_window(ui, &format!("##tile-{}", tile.window), area, || {
            if tile.drawing {
                self.sheet(ui, (tile, area), state);
            } else {
                self.picture(ui, index, (tile, area));
            }
            if ui.is_window_hovered() && ui.is_mouse_clicked(imgui::MouseButton::Left) {
                actions.extend(tile.activation.clone());
            }
        });
    }

    /// The first click only brings the drawing to the front, thus the sheet reports no action.
    fn sheet(
        &mut self,
        ui: &Ui,
        (tile, area): (&PlacedWindow, WorkspaceArea),
        state: &GuiCommandState,
    ) {
        let sheet = self.sheets.entry(tile.window).or_default();
        sheet.show(ui, (area, tile.document), state, &mut Vec::new());
    }

    fn picture(&self, ui: &Ui, index: usize, (tile, area): (&PlacedWindow, WorkspaceArea)) {
        let key = picture_key(index).ok();
        let key = key.filter(|_| self.pictures.contains_key(&tile.window));
        let Some(key) = key else {
            return centered_text(ui, area, "The view is not ready.");
        };
        let [low, high] = corners(area);
        crate::widget_abi::image(ui, key.raw(), [high[0] - low[0], high[1] - low[1]]);
        let name = format!("View of {}", tile.name);
        let role = crate::GuiAccessibleRole::StaticText;
        crate::accessibility::record_last_item(ui, role, &name, true);
    }
}

/// The parts of `outer` above and to the left of the front window of a cascade.
fn around(outer: WorkspaceArea, front: WorkspaceArea) -> [WorkspaceArea; 2] {
    let above = WorkspaceArea {
        bottom: front.top,
        ..outer
    };
    let beside = WorkspaceArea {
        top: front.top,
        right: front.left,
        ..outer
    };
    [above, beside]
}

/// The key after the one of the tab preview, downward: the icons count upward from 2.
fn picture_key(index: usize) -> Result<GuiTextureKey, String> {
    GuiTextureKey::from_raw(GuiTextureKey::TAB_PREVIEW.raw() - 1 - index)
}

/// A drawing in its own native window takes no part of the document area.
fn shown_rows<'a>(state: &'a GuiCommandState, detached: &[u64]) -> Vec<TabRow<'a>> {
    let rows = tab_rows(state).into_iter();
    rows.filter(|tab| !detached.contains(&tab.row.id)).collect()
}

fn placed_windows(
    arrangement: GuiWindowArrangement,
    area: WorkspaceArea,
    mut rows: Vec<TabRow<'_>>,
    state: &GuiCommandState,
) -> Vec<PlacedWindow> {
    let has_front = rows.iter().any(|tab| is_active_window(state, tab));
    if arrangement == GuiWindowArrangement::Restored || rows.len() < 2 || !has_front {
        return Vec::new();
    }
    arrange_rows(arrangement, &mut rows, state);
    let frames = frames(arrangement, area, rows.len());
    let placed = rows.iter().zip(frames);
    placed
        .map(|(tab, frame)| placed_window(state, tab, frame))
        .collect()
}

/// Four View has only the document in front, and a cascade ends with the window in front.
fn arrange_rows(
    arrangement: GuiWindowArrangement,
    rows: &mut Vec<TabRow<'_>>,
    state: &GuiCommandState,
) {
    match arrangement {
        GuiWindowArrangement::FourView => rows.retain(|tab| Some(tab.row.id) == state.document),
        GuiWindowArrangement::Cascade => rows.sort_by_key(|tab| is_active_window(state, tab)),
        _ => {}
    }
}

fn placed_window(state: &GuiCommandState, tab: &TabRow<'_>, frame: WorkspaceArea) -> PlacedWindow {
    PlacedWindow {
        window: tab.window,
        document: tab.row.id,
        name: window_caption(state, tab),
        frame,
        front: is_active_window(state, tab),
        drawing: tab.row.type_ == DRAWING_TYPE,
        activation: activation(state, tab),
    }
}

/// A view with a name of its own, such as Top, shows it after the name of the window.
fn window_caption(state: &GuiCommandState, tab: &TabRow<'_>) -> String {
    match state.window_views.get(&tab.window) {
        Some(view) => format!("{} ({view})", tab.name),
        None => tab.name.clone(),
    }
}

fn corners(area: WorkspaceArea) -> [[f32; 2]; 2] {
    [[area.left, area.top], [area.right, area.bottom]]
}

fn outlines(ui: &Ui, placed: &[PlacedWindow]) {
    let color = ui.style_color(StyleColor::Border);
    let list = ui.get_window_draw_list();
    for tile in placed {
        let [low, high] = corners(tile.frame);
        list.add_rect(low, high, color).build();
    }
}

fn title_bar(tile: &PlacedWindow) -> WorkspaceArea {
    WorkspaceArea {
        bottom: tile.frame.top + CAPTION_HEIGHT,
        ..tile.frame
    }
}

fn caption_window(ui: &Ui, tile: &PlacedWindow, actions: &mut Vec<GuiShellAction>) {
    let name = format!("##tile-caption-{}", tile.window);
    tile_window(ui, &name, title_bar(tile), || caption(ui, tile, actions));
}

/// The title bar of one window. A click brings the window to the front.
fn caption(ui: &Ui, tile: &PlacedWindow, actions: &mut Vec<GuiShellAction>) {
    let [low, high] = corners(title_bar(tile));
    paint_caption(ui, tile, [low, high]);
    ui.set_cursor_screen_pos(low);
    crate::widget_abi::dummy(ui, [high[0] - low[0], high[1] - low[1]]);
    // The menus have a row with the plain name, thus the title bar has a name of its own.
    let name = format!("Window {}", tile.name);
    let role = crate::GuiAccessibleRole::Button;
    crate::accessibility::record_last_item_checked(ui, role, &name, true, Some(tile.front));
    let pressed = ui.is_mouse_clicked(imgui::MouseButton::Left);
    if pressed && ui.is_window_hovered() && ui.is_mouse_hovering_rect(low, high) {
        actions.extend(tile.activation.clone());
    }
}

fn paint_caption(ui: &Ui, tile: &PlacedWindow, [low, high]: [[f32; 2]; 2]) {
    let color = if tile.front {
        StyleColor::TitleBgActive
    } else {
        StyleColor::TitleBg
    };
    let list = ui.get_window_draw_list();
    let bar = list.add_rect(low, high, ui.style_color(color));
    bar.filled(true).build();
    let at = [0, 1].map(|axis| low[axis] + CAPTION_PADDING[axis]);
    let text = ui.style_color(StyleColor::Text);
    crate::widget_abi::literal_text(ui, at, text, &tile.name);
}

/// A fixed part of the document area that stays behind the panels.
fn tile_window(ui: &Ui, name: &str, area: WorkspaceArea, contents: impl FnOnce()) {
    let [low, high] = corners(area);
    let size = [high[0] - low[0], high[1] - low[1]];
    if size[0] <= 0. || size[1] <= 0. {
        return;
    }
    let _padding = ui.push_style_var(imgui::StyleVar::WindowPadding([0.; 2]));
    let _border = ui.push_style_var(imgui::StyleVar::WindowBorderSize(0.));
    let _minimum = ui.push_style_var(imgui::StyleVar::WindowMinSize([1.; 2]));
    crate::widget_abi::window_geometry(ui, low, size, Condition::Always);
    ui.window(name).flags(tile_flags()).build(contents);
}

fn tile_flags() -> WindowFlags {
    WindowFlags::NO_DECORATION
        | WindowFlags::NO_MOVE
        | WindowFlags::NO_DOCKING
        | WindowFlags::NO_SAVED_SETTINGS
        | WindowFlags::NO_SCROLL_WITH_MOUSE
        | WindowFlags::NO_FOCUS_ON_APPEARING
        | WindowFlags::NO_BRING_TO_FRONT_ON_FOCUS
}

#[cfg(test)]
mod tests;
