// SPDX-License-Identifier: GPL-2.0-only
//! The Material Browser: the materials of the document above those of the libraries (#4429).

use super::super::text_fit;
use super::asset_display::{MenuParts, RowDisplay, category_tree, counted, display_menu};
use super::browser::record_doc_region_height;
use super::browser_rows::title;
use super::material_editor::edit_row_button;
use super::material_rows::{MaterialRow, library_name, of_document, of_library};
use super::material_types::GuiMaterialAction;
use crate::accessible_controls::AccessibleControls;
use crate::declarative::accessible_values::record_last_value;
use crate::dockable_lifecycle::{DockRegistry, DockableState};
use crate::dockable_window::DockableWindow;
use crate::{GuiAccessibleRole, GuiAssetLibrary, GuiCommandState, GuiModelBrowser};
use crate::{GuiPartAssetKind, GuiShellAction};
use imgui::{ListClipper, MouseButton, Ui};

const WINDOW: &str = "Material Browser";
const POSITION: [f32; 2] = [20., 130.];
const SIZE: [f32; 2] = [370., 620.];
const ROW_MENU: &str = "##material-menu";
const NO_PART: &str = "Open a part to see its materials";
/// The columns of the document region and of the library region.
const COLUMNS: [&str; 2] = ["Name   Category", "Name   Library   Category"];
const DOCUMENT_MENU: MenuParts = MenuParts {
    has_usage: true,
    has_kind: false,
};
const LIBRARY_MENU: MenuParts = MenuParts {
    has_usage: false,
    has_kind: false,
};
const SEARCH_ROOM: usize = 128;
const NO_COLOR: [u8; 3] = [128; 3];
const LIBRARIES: [GuiAssetLibrary; 2] = [GuiAssetLibrary::Shipped, GuiAssetLibrary::Project];

/// What the user wants from the owner of the window.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum MaterialRequest {
    Close,
    Assign(String),
    /// Edit the material with this identity and this name.
    Edit(String),
}

#[derive(Default)]
pub(super) struct MaterialBrowserUi {
    dock: DockableState,
    is_open: bool,
    search: String,
    /// The document region and the library region.
    displays: [RowDisplay; 2],
    library: usize,
    category: String,
    selected: String,
}

impl DockableWindow for MaterialBrowserUi {}

impl MaterialBrowserUi {
    pub(super) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        registry.register::<Self>(WINDOW, &self.dock)
    }

    pub(super) fn set_open(&mut self, is_open: bool) {
        self.is_open = is_open;
        self.dock.set_open(is_open);
    }

    /// Draw the window; the answer is a material to edit.
    pub(super) fn draw(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if !self.is_open {
            return;
        }
        Self::fit_dockable(ui, WINDOW, POSITION, SIZE);
        let (mut stays, mut asked) = (true, None);
        Self::dockable_window(ui, WINDOW, &mut stays).build(|| asked = self.body(ui, state));
        let asked = asked.or((!stays).then_some(MaterialRequest::Close));
        actions.extend(asked.and_then(|asked| self.answer(state, asked)));
    }

    /// The action of the host for a request of the window.
    fn answer(
        &mut self,
        state: &GuiCommandState,
        asked: MaterialRequest,
    ) -> Option<GuiShellAction> {
        match asked {
            MaterialRequest::Edit(id) => {
                Some(GuiShellAction::Material(GuiMaterialAction::Open(id)))
            }
            MaterialRequest::Close => {
                self.set_open(false);
                Some(GuiShellAction::RunCommand("Tool.Cancel".into()))
            }
            MaterialRequest::Assign(id) => assignment(state, id),
        }
    }

    fn body(&mut self, ui: &Ui, state: &GuiCommandState) -> Option<MaterialRequest> {
        self.search_row(ui);
        let is_closed = ui.push_button("Close Browser");
        let Some(part) = &state.browser else {
            ui.muted_text(NO_PART);
            return is_closed.then_some(MaterialRequest::Close);
        };
        let can_assign = state.orientation_selection_available;
        let asked = self.document_region(ui, part, can_assign);
        let asked = asked.or(self.library_region(ui, part, can_assign));
        is_closed.then_some(MaterialRequest::Close).or(asked)
    }

    fn search_row(&mut self, ui: &Ui) {
        let clear = text_fit::button_width(ui, "Clear");
        ui.set_next_item_width(text_fit::field_width(ui, 210., clear));
        // The field drops the letters of one frame that have no room in the buffer.
        self.search.reserve(SEARCH_ROOM);
        let field = ui.input_text("##search-materials", &mut self.search);
        field.hint("Search").build();
        ui.tell_field("Search Materials", &self.search);
        ui.same_line();
        if ui.sign_button("Clear##clear-materials", "Clear search", [0.; 2]) {
            self.search.clear();
        }
    }

    fn document_region(
        &mut self,
        ui: &Ui,
        part: &GuiModelBrowser,
        can_assign: bool,
    ) -> Option<MaterialRequest> {
        let full = 0.45 * ui.content_region_avail()[1];
        let rows = of_document(part, &self.displays[0], &self.search);
        title(ui, "Document Materials", rows.len(), &self.search);
        display_menu(ui, "Document Display", &mut self.displays[0], DOCUMENT_MENU);
        let height = record_doc_region_height(ui, rows.len() <= 1, full);
        let region = crate::widget_abi::scroll_region(ui, "##document-materials", [0., height]);
        if !region.visible {
            return None;
        }
        self.rows(ui, &rows, (0, can_assign))
    }

    fn library_region(
        &mut self,
        ui: &Ui,
        part: &GuiModelBrowser,
        can_assign: bool,
    ) -> Option<MaterialRequest> {
        let library = library_name(LIBRARIES[self.library]);
        let mut rows = of_library(part, &self.displays[1], library, &self.search);
        let groups = counted(rows.iter().map(MaterialRow::category));
        rows.retain(|row| self.category.is_empty() || row.category() == self.category);
        title(ui, "Library Materials", rows.len(), &self.search);
        display_menu(ui, "Library Display", &mut self.displays[1], LIBRARY_MENU);
        self.library_list(ui, library, &groups);
        let region = crate::widget_abi::scroll_region(ui, "##library-materials", [0., 0.]);
        let rows = region.visible.then_some(rows)?;
        self.rows(ui, &rows, (1, can_assign))
    }

    fn library_list(&mut self, ui: &Ui, library: &str, groups: &[(String, usize)]) {
        ui.set_next_item_width(text_fit::field_width(ui, 180., 0.));
        let names = LIBRARIES.map(library_name);
        let list = ui.drop_list("##material-library", library).name("Library");
        if list.choose(&mut self.library, &names) {
            self.category.clear();
        }
        let is_search = !self.search.trim().is_empty();
        category_tree(ui, (library, is_search), &mut self.category, groups);
    }

    /// A library can have hundreds of rows, thus only those that show are drawn.
    fn rows(
        &mut self,
        ui: &Ui,
        rows: &[MaterialRow<'_>],
        (region, can_assign): (usize, bool),
    ) -> Option<MaterialRequest> {
        ui.muted_text(COLUMNS[region]);
        let mut asked = None;
        let count = i32::try_from(rows.len()).unwrap_or(i32::MAX);
        for index in ListClipper::new(count).begin(ui).iter() {
            let row = &rows[index as usize];
            let _scope = ui.push_id(&row.choice.id);
            asked = asked.or(self.one_row(ui, row, region));
            asked = asked.or(row_menu(ui, row, can_assign));
        }
        asked
    }

    /// A selected row of the document has the button that opens its editor.
    fn one_row(
        &mut self,
        ui: &Ui,
        row: &MaterialRow<'_>,
        region: usize,
    ) -> Option<MaterialRequest> {
        let is_library = region == 1;
        // The editor changes only a material that the document owns.
        let is_selected = !is_library && self.selected == row.choice.id;
        let can_edit = is_selected && row.choice.document;
        let side = self.displays[region].picture_side(ui);
        if material_row(ui, row, &facts(row, is_library), (side, is_selected)) {
            self.selected.clone_from(&row.choice.id);
        }
        (can_edit && edit_row_button(ui)).then(|| edit_of(row))
    }
}

fn edit_of(row: &MaterialRow<'_>) -> MaterialRequest {
    MaterialRequest::Edit(row.choice.id.clone())
}

fn assignment(state: &GuiCommandState, id: String) -> Option<GuiShellAction> {
    state
        .document
        .map(|document| GuiShellAction::AssignPartAsset {
            document,
            kind: GuiPartAssetKind::Material,
            id,
        })
}

fn facts(row: &MaterialRow<'_>, is_library: bool) -> String {
    match is_library {
        true => format!("{}, {}", row.library(), row.category()),
        false => row.category().to_owned(),
    }
}

/// One line: the color of the material, its name, and its facts.
fn material_row(
    ui: &Ui,
    row: &MaterialRow<'_>,
    facts: &str,
    (side, is_selected): (f32, bool),
) -> bool {
    let ([left, top], origin) = (ui.cursor_pos(), ui.cursor_screen_pos());
    let height = side.max(ui.text_line_height());
    let pressed = row_choice(ui, row, facts, (height, is_selected));
    let next = ui.cursor_pos();
    swatch(ui, origin, side, row.choice.swatch.unwrap_or(NO_COLOR));
    let middle = top + 0.5 * (height - ui.text_line_height());
    ui.set_cursor_pos([left + side + 6., middle]);
    let text = format!("{}  ({facts})", row.choice.name);
    ui.plain_text(text_fit::elided(ui, &text, ui.content_region_avail()[0]));
    ui.set_cursor_pos(next);
    pressed
}

/// The choice has the name for a reader of the screen, thus its own text is clear.
fn row_choice(
    ui: &Ui,
    row: &MaterialRow<'_>,
    facts: &str,
    (height, is_selected): (f32, bool),
) -> bool {
    let choice = ui.choice_row_config(format!("{}##material", row.choice.name));
    let clear = ui.push_style_color(imgui::StyleColor::Text, [0.; 4]);
    let pressed = choice.selected(is_selected).size([0., height]).build();
    drop(clear);
    if ui.is_item_hovered() && ui.is_mouse_clicked(MouseButton::Right) {
        ui.open_popup(ROW_MENU);
    }
    let role = GuiAccessibleRole::ListItem;
    record_last_value(ui, role, &row.choice.name, facts, true);
    pressed
}

fn swatch(ui: &Ui, [left, top]: [f32; 2], side: f32, [r, g, b]: [u8; 3]) {
    if side > 0. {
        let color = imgui::ImColor32::from_rgb(r, g, b);
        let end = [left + side, top + side];
        crate::widget_abi::filled_rect(ui, [left, top], end, color);
    }
}

fn row_menu(ui: &Ui, row: &MaterialRow<'_>, can_assign: bool) -> Option<MaterialRequest> {
    let _menu = ui.popup_menu(ROW_MENU)?;
    let assign = ui.menu_row_config("Assign to Selection");
    let is_assigned = assign.enabled(can_assign).build();
    let is_edit = ui
        .menu_row_config("Edit")
        .enabled(row.choice.document)
        .build();
    // The host has no call for these changes of a library.
    for action in ["Rename", "Delete", "Add to"] {
        ui.menu_row_config(action).enabled(false).build();
    }
    let assign = || MaterialRequest::Assign(row.choice.id.clone());
    is_assigned
        .then(assign)
        .or_else(|| is_edit.then(|| edit_of(row)))
}
