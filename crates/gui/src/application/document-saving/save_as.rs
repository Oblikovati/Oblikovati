// SPDX-License-Identifier: GPL-2.0-only
use super::folder_browser::{
    BROWSER_COLUMN_WIDTH, DialogEnd, DialogEscape, FileTypeList, FolderBrowser, center_dialog,
    dialog_buttons, file_name_field, file_type_field, full_path, native_file_type,
    proposed_file_name,
};
use crate::application::file_system::{GuiFolders, NativeFolders};
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;
use oblikovati_api::{
    types::DocumentType,
    wire::{CloseDocumentArgs, SaveDocumentAsArgs},
};
use std::rc::Rc;

const TITLE: &str = "Save As";
const IMAGE_CHOOSER: &str = "Select preview image";
const CONFIRM_REPLACE: &str = "Confirm Save As";
const NO_PREVIEW: &str = "No preview image";
const CAPTURED_ON_SAVE: &str = "Picture captured on save";
const PREVIEW_HEIGHT: f32 = 110.;

/// Where the preview picture would come from when the document is saved.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum PreviewSource {
    #[default]
    ActiveComponentIso,
    ActiveWindowOnSave,
    ActiveWindow,
    ImportFromFile,
}
impl PreviewSource {
    const ALL: [Self; 4] = [
        Self::ActiveComponentIso,
        Self::ActiveWindowOnSave,
        Self::ActiveWindow,
        Self::ImportFromFile,
    ];
    fn label(self) -> &'static str {
        match self {
            Self::ActiveComponentIso => "Active Component Iso View on Save",
            Self::ActiveWindowOnSave => "Active Window on Save",
            Self::ActiveWindow => "Active Window",
            Self::ImportFromFile => "Import From File",
        }
    }
}
struct SaveAsDraft {
    document: u64,
    close_after: bool,
    name: String,
    types: FileTypeList,
    file_type: usize,
    save_preview: bool,
    source: PreviewSource,
    image: Option<String>,
    image_name: String,
    image_file_type: usize,
    window_preview: Option<crate::GuiPreviewImage>,
    isometric_preview: Option<crate::GuiPreviewImage>,
    isometric_error: Option<String>,
    /// The path Save would replace, while its confirmation is open.
    replacing: Option<String>,
    images: FolderBrowser,
    image_escape: DialogEscape,
    escape: DialogEscape,
    opening: bool,
    preview_redraw: bool,
}
pub(crate) struct SaveAsDialog {
    folders: Rc<dyn GuiFolders>,
    browser: FolderBrowser,
    draft: Option<SaveAsDraft>,
}
impl Default for SaveAsDialog {
    fn default() -> Self {
        Self::with_folders(Rc::new(NativeFolders))
    }
}
impl SaveAsDialog {
    pub(crate) fn with_folders(folders: Rc<dyn GuiFolders>) -> Self {
        let mut browser = FolderBrowser::new(folders.clone());
        browser.folders_select_first = true;
        Self {
            browser,
            folders,
            draft: None,
        }
    }
    /// Open for a document, proposing its name; example: `dialog.request(7, "Part", None, false)`.
    pub(crate) fn request(
        &mut self,
        document: u64,
        name: &str,
        kind: Option<DocumentType>,
        close_after: bool,
    ) {
        let native = native_file_type(kind);
        self.browser.reset();
        self.draft = Some(SaveAsDraft {
            document,
            close_after,
            name: proposed_file_name(name, native.extension),
            types: FileTypeList::saving(native),
            file_type: 0,
            save_preview: true,
            source: PreviewSource::default(),
            image: None,
            image_name: String::new(),
            image_file_type: 0,
            window_preview: None,
            isometric_preview: None,
            isometric_error: None,
            replacing: None,
            images: FolderBrowser::new(self.folders.clone()),
            image_escape: DialogEscape::default(),
            escape: DialogEscape::default(),
            opening: true,
            preview_redraw: false,
        });
    }
    /// Show the image the owner captured for the active window.
    pub(crate) fn receive_window_preview(&mut self, image: crate::GuiPreviewImage) {
        if let Some(draft) = &mut self.draft {
            draft.window_preview = Some(image);
        }
    }
    pub(crate) fn receive_isometric_preview(
        &mut self,
        document: u64,
        image: crate::GuiPreviewImage,
    ) {
        if let Some(draft) = &mut self.draft
            && draft.document == document
        {
            draft.isometric_preview = Some(image);
            draft.isometric_error = None;
        }
    }
    pub(crate) fn reject_isometric_preview(&mut self, document: u64, cause: String) {
        if let Some(draft) = &mut self.draft
            && draft.document == document
        {
            draft.isometric_preview = None;
            draft.isometric_error = Some(cause);
        }
    }
    /// A frame must follow so the popup opens without waiting for an event.
    pub(crate) fn is_opening(&self) -> bool {
        self.draft.as_ref().is_some_and(|draft| {
            draft.opening
                || draft.preview_redraw
                || self.browser.selection_redraw
                || draft.images.selection_redraw
        })
    }
    pub(crate) fn is_open(&self) -> bool {
        self.draft.is_some()
    }
    pub(crate) fn validate(&self) -> Result<(), String> {
        let Some(draft) = &self.draft else {
            return Ok(());
        };
        if draft.name.contains('\0') || self.browser.folder.contains('\0') {
            return Err(format!(
                "save dialog name {:?}, folder {:?}: expected text without NUL",
                draft.name, self.browser.folder
            ));
        }
        Ok(())
    }
    /// Close a dialog whose document is gone; example: `dialog.synchronize(&state)`.
    fn synchronize(&mut self, state: &GuiCommandState) {
        let gone = self
            .draft
            .as_ref()
            .is_some_and(|draft| !state.documents.iter().any(|row| row.id == draft.document));
        if gone {
            self.draft = None;
        }
    }
    /// Draw the dialog; a returned end means it closed this frame.
    pub(crate) fn panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) -> Option<DialogEnd> {
        self.synchronize(state);
        let draft = self.draft.as_mut()?;
        if std::mem::take(&mut draft.opening) {
            if state.document == Some(draft.document)
                && state.browser.as_ref().is_some_and(|browser| {
                    browser.bodies.iter().any(|body| body.visible)
                        || browser
                            .occurrences
                            .iter()
                            .any(|occ| !occ.suppressed && !occ.hidden && !occ.virtual_)
                })
            {
                actions.push(GuiShellAction::CaptureIsometricPreview {
                    document: draft.document,
                });
            }
            ui.open_popup(TITLE);
        }
        center_dialog(ui, [1040., 480.]);
        let _dialog = ui.begin_modal_popup(TITLE)?;
        let end = self.contents(ui, state, actions);
        if end.is_some() {
            self.draft = None;
            ui.close_current_popup();
        }
        end
    }
    fn contents(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) -> Option<DialogEnd> {
        let draft = self.draft.as_mut()?;
        ui.columns(2, "save-as-layout", true);
        ui.set_column_width(0, BROWSER_COLUMN_WIDTH);
        let filter = draft.types.filter(draft.file_type);
        let chosen = self.browser.controls(ui, "Save in", filter);
        if let Some(name) = chosen {
            draft.name = name;
        }
        ui.next_column();
        preview_options(ui, draft, actions);
        ui.columns(1, "save-as-layout-end", false);
        ui.separator();
        let folders = self.folders.clone();
        footer(
            ui,
            state,
            &self.browser.folder,
            folders.as_ref(),
            draft,
            actions,
        )
    }
}
/// What the Save Preview Picture choice asks of this save; the Active Window's capture replaces
/// the workspace's last picture, and without the choice the file holds none.
fn kept_picture(draft: &SaveAsDraft) -> Option<GuiShellAction> {
    let picture = match (draft.save_preview, shown_preview(draft)) {
        (false, _) => None,
        (true, Some(image)) => Some(image.clone()),
        (true, None) => return None,
    };
    Some(GuiShellAction::KeepDocumentPicture {
        document: draft.document,
        picture,
    })
}
/// What the preview area shows.
fn preview_text(draft: &SaveAsDraft) -> &str {
    if !draft.save_preview {
        return NO_PREVIEW;
    }
    match (draft.source, &draft.image) {
        (PreviewSource::ImportFromFile, Some(image)) => image,
        (PreviewSource::ImportFromFile | PreviewSource::ActiveWindow, _) => NO_PREVIEW,
        (PreviewSource::ActiveComponentIso | PreviewSource::ActiveWindowOnSave, _) => {
            draft.isometric_error.as_deref().unwrap_or(CAPTURED_ON_SAVE)
        }
    }
}
fn shown_preview(draft: &SaveAsDraft) -> Option<&crate::GuiPreviewImage> {
    if !draft.save_preview {
        return None;
    }
    match draft.source {
        PreviewSource::ActiveWindow => draft.window_preview.as_ref(),
        PreviewSource::ActiveComponentIso | PreviewSource::ActiveWindowOnSave => {
            draft.isometric_preview.as_ref()
        }
        PreviewSource::ImportFromFile => None,
    }
}
/// A grid of filled cells: the GUI binds one font texture, and a preview needs no other.
pub(crate) fn draw_preview_image(ui: &Ui, image: &crate::GuiPreviewImage) {
    draw_preview_cells(ui, image, ui.cursor_screen_pos(), ui.content_region_avail());
}
const MAX_DRAW_CELLS: u32 = 64;

fn preview_draw_grid(width: u32, height: u32) -> [u32; 2] {
    let longest = width.max(height);
    if longest <= MAX_DRAW_CELLS {
        return [width, height];
    }
    [
        (u64::from(width) * u64::from(MAX_DRAW_CELLS) / u64::from(longest)).max(1) as u32,
        (u64::from(height) * u64::from(MAX_DRAW_CELLS) / u64::from(longest)).max(1) as u32,
    ]
}

fn sample_preview_rgba(
    image: &crate::GuiPreviewImage,
    col: u32,
    row: u32,
    grid: [u32; 2],
) -> [f32; 4] {
    let [src_w, src_h] = image.extent;
    let sx = ((2 * u64::from(col) + 1) * u64::from(src_w) / (2 * u64::from(grid[0]))) as usize;
    let sy = ((2 * u64::from(row) + 1) * u64::from(src_h) / (2 * u64::from(grid[1]))) as usize;
    let [r, g, b] = image.rgb[sy * src_w as usize + sx];
    [
        f32::from(r) / 255.,
        f32::from(g) / 255.,
        f32::from(b) / 255.,
        1.,
    ]
}

/// The same picture at a place and size of the caller's; example: a tile in a file list.
/// Caps ImGui cell rectangles to `MAX_DRAW_CELLS` on the long edge so HiDPI previews (#4288)
/// stay well within ImGui's 16-bit vertex index budget.
pub(crate) fn draw_preview_cells(
    ui: &Ui,
    image: &crate::GuiPreviewImage,
    origin: [f32; 2],
    size: [f32; 2],
) {
    let [src_w, src_h] = image.extent;
    if src_w == 0 || src_h == 0 || image.rgb.len() < (src_w as usize).saturating_mul(src_h as usize)
    {
        return;
    }
    let grid @ [cols, rows] = preview_draw_grid(src_w, src_h);
    let cell = (size[0] / cols as f32).min(size[1] / rows as f32);
    let list = ui.get_window_draw_list();
    for row in 0..rows {
        for col in 0..cols {
            let pos = [origin[0] + col as f32 * cell, origin[1] + row as f32 * cell];
            let rgba = sample_preview_rgba(image, col, row, grid);
            list.add_rect(pos, [pos[0] + cell, pos[1] + cell], rgba)
                .filled(true)
                .build();
        }
    }
}
fn preview_options(ui: &Ui, draft: &mut SaveAsDraft, actions: &mut Vec<GuiShellAction>) {
    let previous = (draft.save_preview, draft.source);
    ui.child_window("##save-preview")
        .size([0., PREVIEW_HEIGHT])
        .border(true)
        .build(|| match shown_preview(draft) {
            Some(image) => draw_preview_image(ui, image),
            None => {
                let text = preview_text(draft);
                ui.text_disabled(text);
                crate::accessibility::record_last_item(
                    ui,
                    crate::GuiAccessibleRole::StaticText,
                    text,
                    true,
                );
            }
        });
    crate::accessibility::checkbox(ui, "Save Preview Picture", &mut draft.save_preview, true);
    if draft.save_preview {
        source_choices(ui, draft, actions);
    } else {
        draft.images.selection_redraw = false;
    }
    draft.preview_redraw = previous != (draft.save_preview, draft.source);
}
fn source_choices(ui: &Ui, draft: &mut SaveAsDraft, actions: &mut Vec<GuiShellAction>) {
    for source in PreviewSource::ALL {
        if crate::accessibility::radio_button_bool(ui, source.label(), draft.source == source, true)
        {
            draft.source = source;
        }
        if source == draft.source {
            source_control(ui, draft, actions);
        }
    }
    image_chooser(ui, draft);
}
/// The action beside a source that needs one: a capture now, or an image to choose.
fn source_control(ui: &Ui, draft: &mut SaveAsDraft, actions: &mut Vec<GuiShellAction>) {
    match draft.source {
        PreviewSource::ActiveWindow => {
            ui.same_line();
            let clicked = crate::widget_abi::button(ui, "Capture", [0.; 2]);
            crate::accessibility::record_button(ui, "Capture", true);
            if clicked {
                actions.push(GuiShellAction::CaptureWindowPreview);
            }
        }
        PreviewSource::ImportFromFile => {
            ui.same_line();
            let clicked = crate::widget_abi::button(ui, "Browse...", [0.; 2]);
            crate::accessibility::record_button(ui, "Browse...", true);
            if clicked {
                draft.images.refresh();
                ui.open_popup(IMAGE_CHOOSER);
            }
        }
        PreviewSource::ActiveComponentIso | PreviewSource::ActiveWindowOnSave => {}
    }
}
fn image_chooser(ui: &Ui, draft: &mut SaveAsDraft) {
    center_dialog(ui, [860., 480.]);
    let Some(_chooser) = ui.begin_modal_popup(IMAGE_CHOOSER) else {
        draft.images.selection_redraw = false;
        return;
    };
    let types = FileTypeList::appearance_images();
    if let Some(name) = draft
        .images
        .controls(ui, "Look in", types.filter(draft.image_file_type))
    {
        draft.image_name = name;
    }
    let entered = file_name_field(ui, &mut draft.image_name);
    file_type_field(ui, &types, &mut draft.image_file_type);
    let can_open = !draft.image_name.is_empty();
    let end = dialog_buttons(ui, "Open", can_open, entered, &mut draft.image_escape);
    if end == Some(DialogEnd::Accepted) {
        draft.image = Some(full_path(&draft.images.folder, &draft.image_name));
    }
    if end.is_some() {
        draft.images.selection_redraw = false;
        ui.close_current_popup();
    }
}
fn footer(
    ui: &Ui,
    state: &GuiCommandState,
    folder: &str,
    folders: &dyn GuiFolders,
    draft: &mut SaveAsDraft,
    actions: &mut Vec<GuiShellAction>,
) -> Option<DialogEnd> {
    let entered = file_name_field(ui, &mut draft.name);
    file_type_field(ui, &draft.types, &mut draft.file_type);
    let path = full_path(folder, &draft.name);
    let action = GuiShellAction::SaveDocumentAs(SaveDocumentAsArgs {
        document: draft.document,
        new_full_document_name: path.clone(),
    });
    let can_save = !draft.name.is_empty() && action.dispatchable(state);
    let pressed = dialog_buttons(ui, "Save", can_save, entered, &mut draft.escape);
    let mut confirmed = replace_confirmation(ui, draft);
    if pressed == Some(DialogEnd::Accepted) {
        if folders.file_facts(&path).is_ok() {
            draft.replacing = Some(path);
            ui.open_popup(CONFIRM_REPLACE);
        } else {
            confirmed = true;
        }
    }
    if confirmed {
        actions.extend(kept_picture(draft));
        actions.push(action);
        actions.extend(
            draft
                .close_after
                .then_some(close_after_save(draft.document)),
        );
        return Some(DialogEnd::Accepted);
    }
    pressed.filter(|end| *end == DialogEnd::Cancelled)
}
/// A save must not replace a file silently; No returns to the dialog as it was.
fn replace_confirmation(ui: &Ui, draft: &mut SaveAsDraft) -> bool {
    let Some(_confirm) = ui.begin_modal_popup(CONFIRM_REPLACE) else {
        return false;
    };
    let path = draft.replacing.as_deref().unwrap_or_default();
    ui.text(format!("{path} already exists."));
    ui.text("Do you want to replace it?");
    let replace = crate::widget_abi::button(ui, "Yes", [80., 0.]);
    ui.same_line();
    let keep = crate::widget_abi::button(ui, "No", [80., 0.]);
    if replace || keep {
        draft.replacing = None;
        ui.close_current_popup();
    }
    replace
}
/// Unforced on purpose: if the save fails, the document is still modified and the owner keeps it.
fn close_after_save(id: u64) -> GuiShellAction {
    GuiShellAction::CloseDocument(CloseDocumentArgs { id, force: false })
}
#[cfg(test)]
#[path = "save_as/tests.rs"]
mod tests;
