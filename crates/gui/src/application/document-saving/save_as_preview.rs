// SPDX-License-Identifier: GPL-2.0-only
//! Preview image options and image-file picker for the Save As dialog.
use super::super::folder_browser::{
    DialogEnd, FileTypeList, center_dialog, dialog_buttons, file_name_field, file_type_field,
    full_path,
};
use super::SaveAsDraft;
use crate::GuiShellAction;
use crate::accessible_controls::AccessibleControls;
use crate::declarative::preview_picture::draw_preview_image;
use imgui::Ui;

const IMAGE_CHOOSER: &str = "Select preview image";
pub(super) const NO_PREVIEW: &str = "No preview image";
pub(super) const CAPTURED_ON_SAVE: &str = "Picture captured on save";
pub(super) const NO_PICTURES: &str = "This version does not save a picture in the file.";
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
    pub(super) const ALL: [Self; 4] = [
        Self::ActiveComponentIso,
        Self::ActiveWindowOnSave,
        Self::ActiveWindow,
        Self::ImportFromFile,
    ];
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::ActiveComponentIso => "Active Component Iso View on Save",
            Self::ActiveWindowOnSave => "Active Window on Save",
            Self::ActiveWindow => "Active Window",
            Self::ImportFromFile => "Import From File",
        }
    }
}

/// What the Save Preview Picture choice asks of this save; the Active Window's capture replaces
/// the workspace's last picture, and without the choice the file holds none.
pub(super) fn kept_picture(draft: &SaveAsDraft) -> Option<GuiShellAction> {
    if !draft.pictures {
        return None;
    }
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
pub(super) fn preview_text(draft: &SaveAsDraft) -> &str {
    if !draft.pictures {
        return NO_PICTURES;
    }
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

pub(super) fn shown_preview(draft: &SaveAsDraft) -> Option<&crate::GuiPreviewImage> {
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

pub(super) fn preview_options(ui: &Ui, draft: &mut SaveAsDraft, actions: &mut Vec<GuiShellAction>) {
    let previous = (draft.save_preview, draft.source);
    ui.child_window("##save-preview")
        .size([0., PREVIEW_HEIGHT])
        .border(true)
        .build(|| draw_preview_pane(ui, draft));
    crate::accessibility::checkbox(
        ui,
        "Save Preview Picture",
        &mut draft.save_preview,
        draft.pictures,
    );
    if draft.save_preview {
        source_choices(ui, draft, actions);
    } else {
        draft.images.selection_redraw = false;
    }
    draft.preview_redraw = previous != (draft.save_preview, draft.source);
}

fn draw_preview_pane(ui: &Ui, draft: &SaveAsDraft) {
    match shown_preview(draft) {
        Some(image) => draw_preview_image(ui, image),
        None => {
            let text = preview_text(draft);
            ui.muted_text(text);
            let role = crate::GuiAccessibleRole::StaticText;
            crate::accessibility::record_last_item(ui, role, text, true);
        }
    }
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
        PreviewSource::ActiveWindow if inline_button(ui, "Capture") => {
            actions.push(GuiShellAction::CaptureWindowPreview);
        }
        PreviewSource::ImportFromFile if inline_button(ui, "Browse...") => {
            draft.images.refresh();
            ui.open_popup(IMAGE_CHOOSER);
        }
        _ => {}
    }
}

fn inline_button(ui: &Ui, label: &str) -> bool {
    ui.same_line();
    let clicked = crate::widget_abi::button(ui, label, [0.; 2]);
    crate::accessibility::record_button(ui, label, true);
    clicked
}

fn image_chooser(ui: &Ui, draft: &mut SaveAsDraft) {
    center_dialog(ui, [860., 480.]);
    let Some(_chooser) = ui.modal_dialog(IMAGE_CHOOSER) else {
        draft.images.selection_redraw = false;
        return;
    };
    if let Some(end) = draw_image_chooser_body(ui, draft) {
        if end == DialogEnd::Accepted {
            draft.image = Some(full_path(&draft.images.folder, &draft.image_name));
        }
        draft.images.selection_redraw = false;
        ui.close_current_popup();
    }
}

fn draw_image_chooser_body(ui: &Ui, draft: &mut SaveAsDraft) -> Option<DialogEnd> {
    let types = FileTypeList::appearance_images();
    let filter = types.filter(draft.image_file_type);
    if let Some(name) = draft.images.controls(ui, "Look in", filter) {
        draft.image_name = name;
    }
    let entered = file_name_field(ui, &mut draft.image_name);
    file_type_field(ui, &types, &mut draft.image_file_type);
    let can_open = !draft.image_name.is_empty();
    dialog_buttons(ui, "Open", can_open, entered, &mut draft.image_escape)
}
