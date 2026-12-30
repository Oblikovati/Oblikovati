// SPDX-License-Identifier: GPL-2.0-only
//! The folder browser of the project wizard shows the folders of this computer (#4429).

use super::{ModalFrame, keep_open_selectable, record_btn, record_item};
use crate::GuiAccessibleRole as Role;
use crate::accessible_controls::AccessibleControls;
use crate::application::file_system::GuiFolders;
use imgui::{Key, Ui};
use std::path::Path;

const TITLE: &str = "Browse For Folder";
const INDENT: f32 = 18.;

/// An open folder, with the folders in it.
struct Level {
    path: String,
    children: Vec<String>,
}

pub(super) struct FolderTree {
    /// The names and the folders of the first rows.
    places: Vec<(String, String)>,
    /// The open folders, from a first row to the selected folder.
    open: Vec<Level>,
    selected: String,
    fault: Option<String>,
    is_new: bool,
}

impl FolderTree {
    /// Start with `selected` in the Folder field.
    pub(super) fn new(selected: &str, folders: &dyn GuiFolders) -> Self {
        Self {
            places: folders.system_locations(),
            open: Vec::new(),
            selected: selected.to_owned(),
            fault: None,
            is_new: true,
        }
    }

    pub(super) fn needs_frame(&self) -> bool {
        self.is_new
    }

    /// Draw the window; the answer is the accepted folder, or `None` in it after Cancel.
    pub(super) fn draw(&mut self, ui: &Ui, folders: &dyn GuiFolders) -> Option<Option<String>> {
        let frame = ModalFrame {
            title: TITLE,
            size: [420., 320.],
            is_new: std::mem::take(&mut self.is_new),
        };
        frame.draw(ui, || self.contents(ui, folders))
    }

    fn contents(&mut self, ui: &Ui, folders: &dyn GuiFolders) -> Option<Option<String>> {
        crate::accessibility::record_dialog(ui, TITLE);
        let footer = 3. * ui.frame_height_with_spacing() + 8.;
        let mut chosen = None;
        crate::widget_abi::scrolling_fields(ui, c"##project-folders", footer, || {
            chosen = self.tree(ui);
        });
        if let Some((depth, path)) = chosen {
            self.choose(depth, path, folders);
        }
        ui.separator();
        ui.plain_text(format!("Folder: {}", self.selected));
        if let Some(fault) = &self.fault {
            ui.plain_text(fault);
        }
        self.answer(ui)
    }

    /// Draw the rows; the answer is the depth and the path of the row that the user chose.
    fn tree(&self, ui: &Ui) -> Option<(usize, String)> {
        let mut chosen = None;
        for (name, path) in &self.places {
            chosen = self.row(ui, 0, (name, path)).or(chosen);
        }
        chosen
    }

    fn row(&self, ui: &Ui, depth: usize, (name, path): (&str, &str)) -> Option<(usize, String)> {
        let label = format!("{name}##{depth}-{path}");
        let is_chosen = keep_open_selectable(ui, &label, self.selected == path, 0.);
        record_item(ui, Role::TreeItem, name);
        let mut chosen = is_chosen.then(|| (depth, path.to_owned()));
        let Some(level) = self.open.get(depth).filter(|it| it.path == path) else {
            return chosen;
        };
        ui.indent_by(INDENT);
        for child in &level.children {
            let inner = Path::new(path).join(child).display().to_string();
            chosen = self.row(ui, depth + 1, (child, &inner)).or(chosen);
        }
        ui.unindent_by(INDENT);
        chosen
    }

    fn choose(&mut self, depth: usize, path: String, folders: &dyn GuiFolders) {
        self.open.truncate(depth);
        self.selected.clone_from(&path);
        let entries = folders.entries(&path);
        self.fault = entries.as_ref().err().cloned();
        let rows = entries.unwrap_or_default().into_iter();
        let inner = rows.filter(|it| it.is_folder && !it.name.starts_with('.'));
        let children = inner.map(|it| it.name).collect();
        self.open.push(Level { path, children });
    }

    fn answer(&self, ui: &Ui) -> Option<Option<String>> {
        // This window only reads the folders of the computer.
        let _ = record_btn(ui, "Make New Folder", false);
        ui.same_line();
        if record_btn(ui, "OK", self.fault.is_none()) {
            return Some(Some(self.selected.clone()));
        }
        ui.same_line();
        let is_cancelled = record_btn(ui, "Cancel", true);
        (is_cancelled || ui.is_key_pressed_no_repeat(Key::Escape)).then_some(None)
    }
}
