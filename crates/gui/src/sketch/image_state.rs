// SPDX-License-Identifier: GPL-2.0-only
//! Public GUI state and action types for 2D Sketch Image workflows.
use crate::declarative::view_models::sketch::GuiSketchImageOrientation as SketchImageOrientation;
use oblikovati_foundation::{DocumentSketchId, SketchLocalEntityId as SketchEntityId};

/// File-type filter advertised in the Sketch Image Open dialog.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum GuiSketchImageFilter {
    #[default]
    AllImageFiles,
    Bitmap,
    Gif,
    Jpeg,
    Png,
    Workbook,
    Document,
    AllFiles,
}

impl GuiSketchImageFilter {
    pub const ALL: &'static [Self] = &[
        Self::AllImageFiles,
        Self::Bitmap,
        Self::Gif,
        Self::Jpeg,
        Self::Png,
        Self::Workbook,
        Self::Document,
        Self::AllFiles,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::AllImageFiles => "All Image Files (*.bmp;*.gif;*.jpg;*.jpeg;*.png)",
            Self::Bitmap => "Bitmap Files (*.bmp)",
            Self::Gif => "GIF Files (*.gif)",
            Self::Jpeg => "JPEG Files (*.jpg;*.jpeg)",
            Self::Png => "PNG Files (*.png)",
            Self::Workbook => "Excel Workbooks (*.xls;*.xlsx)",
            Self::Document => "Word Documents (*.doc;*.docx)",
            Self::AllFiles => "All Files (*.*)",
        }
    }

    pub fn matches_extension(self, name: &str) -> bool {
        let lower = name.to_ascii_lowercase();
        match self {
            Self::AllImageFiles => {
                lower.ends_with(".bmp")
                    || lower.ends_with(".gif")
                    || lower.ends_with(".jpg")
                    || lower.ends_with(".jpeg")
                    || lower.ends_with(".png")
            }
            Self::Bitmap => lower.ends_with(".bmp"),
            Self::Gif => lower.ends_with(".gif"),
            Self::Jpeg => lower.ends_with(".jpg") || lower.ends_with(".jpeg"),
            Self::Png => lower.ends_with(".png"),
            Self::Workbook => lower.ends_with(".xls") || lower.ends_with(".xlsx"),
            Self::Document => lower.ends_with(".doc") || lower.ends_with(".docx"),
            Self::AllFiles => true,
        }
    }
}

/// Which of the four 2x2 Orientation buttons in Image Properties was clicked.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GuiSketchImageOrientationAction {
    UpperLeft,
    UpperRight,
    LowerLeft,
    LowerRight,
}

/// Actions dispatched by Sketch Image controls, dialogs, and browser rows.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum GuiSketchImageAction {
    Start,
    NavigateDirectory(String),
    SelectFile(String),
    SetLink(bool),
    SetFilter(GuiSketchImageFilter),
    SetFilterListOpen(bool),
    EscapeChooser,
    CancelChooser,
    ConfirmChooser,
    AcknowledgeWarning,
    SelectBrowser {
        sketch: DocumentSketchId,
        image: SketchEntityId,
    },
    ToggleVisibility {
        sketch: DocumentSketchId,
        image: SketchEntityId,
    },
    UpdateLinked {
        sketch: DocumentSketchId,
        image: SketchEntityId,
    },
    Delete {
        sketch: DocumentSketchId,
        image: SketchEntityId,
    },
    OpenProperties {
        sketch: DocumentSketchId,
        image: SketchEntityId,
    },
    ApplyOrientation(GuiSketchImageOrientationAction),
    SetUseMask(bool),
    OpenChromaKey,
    ExpandCustomColors,
    SelectChromaKey([u8; 3]),
    AcceptChromaKey,
    CancelChromaKey,
    ClosePropertiesOk,
    ClosePropertiesEscape,
    ResolveLinkSkip,
    ResolveLinkCancel,
}

/// One row displayed in the Sketch Image Open file chooser.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GuiSketchImageChooserEntry {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
}

/// Active Sketch Image Open dialog state.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct GuiSketchImageChooserState {
    pub directory: String,
    pub entries: Vec<GuiSketchImageChooserEntry>,
    pub filename: String,
    pub link: bool,
    pub filter: GuiSketchImageFilter,
    pub filter_list_open: bool,
    pub preview_dimensions: Option<[u32; 2]>,
}

/// Active Color (`Set Chroma Key`) dialog state.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GuiSketchImageChromaDialog {
    pub selected_rgb: [u8; 3],
    pub hsl: [u16; 3],
    pub custom_expanded: bool,
}

/// Active Image Properties dialog state.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GuiSketchImagePropertiesState {
    pub sketch: DocumentSketchId,
    pub image: SketchEntityId,
    pub use_mask: bool,
    pub chroma_key: [u8; 3],
    pub orientation: SketchImageOrientation,
    pub chroma_dialog: Option<GuiSketchImageChromaDialog>,
}

/// Active Resolve Link dialog state when reopening a document with a missing linked image.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GuiSketchImageResolveLink {
    pub missing_file: String,
    pub missing_path: String,
    pub document_path: String,
}

/// Projected screen-space overlay for one placed sketch image.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiSketchImageOverlayItem {
    pub sketch: DocumentSketchId,
    pub id: SketchEntityId,
    pub name: String,
    /// `[bottom_left, bottom_right, top_right, top_left]` in framebuffer pixels.
    pub screen_corners: [[f32; 2]; 4],
    pub visible: bool,
    pub selected: bool,
    pub use_mask: bool,
    pub chroma_key: Option<[u8; 3]>,
    pub texture_key: Option<crate::GuiTextureKey>,
}

/// Projected violet placement outline while placing an image.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiSketchImagePlacementPreview {
    pub screen_corners: [[f32; 2]; 4],
}

/// Browser row projection for one placed sketch image.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GuiBrowserSketchImage {
    pub sketch: DocumentSketchId,
    pub id: SketchEntityId,
    pub name: String,
    pub ordinal: u32,
    pub linked: bool,
    pub visible: bool,
}

/// Aggregate Sketch Image UI state carried on `GuiCommandState`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GuiSketchImageState {
    pub chooser: Option<GuiSketchImageChooserState>,
    pub warning_modal: Option<String>,
    pub placement_active: bool,
    pub placement_preview: Option<GuiSketchImagePlacementPreview>,
    pub properties: Option<GuiSketchImagePropertiesState>,
    pub resolve_link: Option<GuiSketchImageResolveLink>,
    pub overlays: Vec<GuiSketchImageOverlayItem>,
}

pub(crate) fn action_enabled(
    state: &crate::GuiCommandState,
    action: &GuiSketchImageAction,
) -> bool {
    match action {
        GuiSketchImageAction::Start => {
            state.authoring == crate::GuiAuthoringContext::Sketch && !state.transaction_open
        }
        GuiSketchImageAction::ResolveLinkSkip | GuiSketchImageAction::ResolveLinkCancel => {
            state.sketch_image.resolve_link.is_some()
        }
        _ => state.document.is_some(),
    }
}
