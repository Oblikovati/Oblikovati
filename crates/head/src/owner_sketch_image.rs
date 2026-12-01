// SPDX-License-Identifier: GPL-2.0-only
//! Desktop owner workflow for 2D Sketch Image chooser, placement, browser actions, and overlays.
use super::super::*;
use crate::sketch_image_decode::{
    DecodedSketchImage, decode_image_file, encode_base64, rgb_to_win_hsl,
};
use crate::{HeadSketchEdit, HeadWindow, sketch_tool::SketchToolState};
use oblikovati_gui::{
    GuiSketchImageAction, GuiSketchImageChooserEntry, GuiSketchImageChooserState,
    GuiSketchImageFilter, GuiSketchImagePropertiesState, GuiSketchImageResolveLink,
};
use oblikovati_model::document_sketch::{DocumentSketchId, SketchImage};
use oblikovati_model::sketch::SketchEntityId;
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportKey, ViewportPhysicalKey,
};
use std::path::Path;

#[path = "owner_sketch_image_overlay.rs"]
mod overlay;
#[path = "owner_sketch_image_props.rs"]
pub(crate) mod props;

/// Active placement mode after confirming a valid image in the Open chooser.
pub(crate) struct SketchImagePlacementState {
    pub edit: HeadSketchEdit,
    pub generation: u64,
    pub reference: String,
    pub linked: bool,
    pub decoded: DecodedSketchImage,
    pub embedded_bytes_base64: String,
    pub pointer: Option<[f64; 2]>,
}

/// Persistent transient UI state for Sketch Image dialogs inside `SketchCommandMemory`.
#[derive(Default)]
pub(crate) struct SketchImageSession {
    pub chooser: Option<GuiSketchImageChooserState>,
    pub warning_modal: Option<String>,
    pub properties: Option<GuiSketchImagePropertiesState>,
    pub resolve_link: Option<GuiSketchImageResolveLink>,
    pub last_directory: Option<String>,
}

fn read_directory_entries(dir: &Path) -> Vec<GuiSketchImageChooserEntry> {
    let Ok(read_dir) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut entries: Vec<GuiSketchImageChooserEntry> = read_dir
        .filter_map(|item| item.ok())
        .map(|entry| {
            let path = entry.path();
            let is_dir = path.is_dir();
            let name = entry.file_name().to_string_lossy().into_owned();
            GuiSketchImageChooserEntry {
                name,
                path: path.display().to_string(),
                is_dir,
            }
        })
        .collect();
    entries.sort_by(|a, b| b.is_dir.cmp(&a.is_dir).then_with(|| a.name.cmp(&b.name)));
    entries
}

fn is_cancel_event(event: ViewportEvent) -> bool {
    matches!(
        event,
        ViewportEvent::Input(ViewportInput::Key {
            key: ViewportKey::Cancel,
            pressed: true,
        }) | ViewportEvent::Input(ViewportInput::PhysicalKey {
            key: ViewportPhysicalKey::Escape,
            pressed: true,
            ..
        })
    )
}

fn placement_pointer(event: ViewportEvent) -> Option<([i32; 2], bool)> {
    match event {
        ViewportEvent::Input(ViewportInput::Motion { position, .. }) => Some((position, false)),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Left,
            pressed: true,
            position,
            modifiers,
        }) if !modifiers.alt && !modifiers.super_key => Some((position, true)),
        _ => None,
    }
}

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(in crate::owner) fn sketch_image_command(
        &mut self,
        action: GuiSketchImageAction,
    ) -> Result<bool, String> {
        match action {
            GuiSketchImageAction::Start => self.start_sketch_image_chooser(),
            GuiSketchImageAction::NavigateDirectory(dir) => self.navigate_image_chooser(&dir),
            GuiSketchImageAction::SelectFile(name) => self.select_image_chooser_file(&name),
            GuiSketchImageAction::SetLink(link) => {
                if let Some(chooser) = self.sketch_memory.image.chooser.as_mut() {
                    chooser.link = link;
                    return Ok(true);
                }
                Ok(false)
            }
            GuiSketchImageAction::SetFilter(filter) => {
                if let Some(chooser) = self.sketch_memory.image.chooser.as_mut() {
                    chooser.filter = filter;
                    chooser.filter_list_open = false;
                    return Ok(true);
                }
                Ok(false)
            }
            GuiSketchImageAction::SetFilterListOpen(open) => {
                if let Some(chooser) = self.sketch_memory.image.chooser.as_mut() {
                    chooser.filter_list_open = open;
                    return Ok(true);
                }
                Ok(false)
            }
            GuiSketchImageAction::EscapeChooser => self.escape_image_chooser(),
            GuiSketchImageAction::CancelChooser => self.cancel_image_chooser(),
            GuiSketchImageAction::ConfirmChooser => self.confirm_image_chooser(),
            GuiSketchImageAction::AcknowledgeWarning => {
                self.sketch_memory.image.warning_modal = None;
                self.placement_notice("Ready".into());
                Ok(true)
            }
            GuiSketchImageAction::SelectBrowser { sketch, image } => {
                self.select_browser_image(sketch, image)
            }
            GuiSketchImageAction::ToggleVisibility { sketch, image } => {
                self.toggle_image_visibility(sketch, image)
            }
            GuiSketchImageAction::UpdateLinked { sketch, image } => {
                self.update_linked_image(sketch, image)
            }
            GuiSketchImageAction::Delete { sketch, image } => {
                self.delete_sketch_image(sketch, image)
            }
            GuiSketchImageAction::OpenProperties { sketch, image } => {
                self.open_image_properties(sketch, image)
            }
            GuiSketchImageAction::ApplyOrientation(orient) => self.apply_image_orientation(orient),
            GuiSketchImageAction::SetUseMask(mask) => self.set_image_use_mask(mask),
            GuiSketchImageAction::OpenChromaKey => self.open_chroma_key(),
            GuiSketchImageAction::ExpandCustomColors => {
                if let Some(props) = self.sketch_memory.image.properties.as_mut()
                    && let Some(chroma) = props.chroma_dialog.as_mut()
                {
                    chroma.custom_expanded = true;
                    return Ok(true);
                }
                Ok(false)
            }
            GuiSketchImageAction::SelectChromaKey(rgb) => {
                if let Some(props) = self.sketch_memory.image.properties.as_mut()
                    && let Some(chroma) = props.chroma_dialog.as_mut()
                {
                    chroma.selected_rgb = rgb;
                    chroma.hsl = rgb_to_win_hsl(rgb);
                    return Ok(true);
                }
                Ok(false)
            }
            GuiSketchImageAction::AcceptChromaKey => self.accept_chroma_key(),
            GuiSketchImageAction::CancelChromaKey => {
                if let Some(props) = self.sketch_memory.image.properties.as_mut() {
                    props.chroma_dialog = None;
                    return Ok(true);
                }
                Ok(false)
            }
            GuiSketchImageAction::ClosePropertiesOk
            | GuiSketchImageAction::ClosePropertiesEscape => {
                self.sketch_memory.image.properties = None;
                Ok(true)
            }
            GuiSketchImageAction::ResolveLinkSkip | GuiSketchImageAction::ResolveLinkCancel => {
                self.sketch_memory.image.resolve_link = None;
                Ok(true)
            }
        }
    }

    fn start_sketch_image_chooser(&mut self) -> Result<bool, String> {
        let (_edit, _generation) = self.capture_sketch_tool_context()?;
        self.retire_sketch_tool()?;
        let dir = self
            .sketch_memory
            .image
            .last_directory
            .clone()
            .unwrap_or_else(|| {
                std::env::current_dir()
                    .map(|p| p.display().to_string())
                    .unwrap_or_else(|_| ".".into())
            });
        let entries = read_directory_entries(Path::new(&dir));
        self.sketch_memory.image.chooser = Some(GuiSketchImageChooserState {
            directory: dir,
            entries,
            filename: String::new(),
            link: false,
            filter: GuiSketchImageFilter::AllImageFiles,
            filter_list_open: false,
            preview_dimensions: None,
        });
        self.sketch_memory.image.warning_modal = None;
        Ok(true)
    }

    fn navigate_image_chooser(&mut self, dir: &str) -> Result<bool, String> {
        let Some(chooser) = self.sketch_memory.image.chooser.as_mut() else {
            return Ok(false);
        };
        let path = Path::new(dir);
        chooser.directory = dir.to_string();
        chooser.entries = read_directory_entries(path);
        chooser.filename.clear();
        chooser.preview_dimensions = None;
        self.sketch_memory.image.last_directory = Some(dir.to_string());
        Ok(true)
    }

    fn select_image_chooser_file(&mut self, name: &str) -> Result<bool, String> {
        let Some(chooser) = self.sketch_memory.image.chooser.as_mut() else {
            return Ok(false);
        };
        let path = Path::new(name);
        if path.is_absolute()
            && let Some(parent) = path.parent()
            && let Some(fname) = path.file_name().and_then(|n| n.to_str())
        {
            let dir = parent.display().to_string();
            chooser.directory = dir.clone();
            chooser.entries = read_directory_entries(parent);
            chooser.filename = fname.to_string();
            self.sketch_memory.image.last_directory = Some(dir);
        } else {
            chooser.filename = name.to_string();
        }
        let full = Path::new(&chooser.directory).join(&chooser.filename);
        chooser.preview_dimensions = decode_image_file(&full)
            .ok()
            .map(|(d, _)| [d.width, d.height]);
        Ok(true)
    }

    fn escape_image_chooser(&mut self) -> Result<bool, String> {
        let Some(chooser) = self.sketch_memory.image.chooser.as_mut() else {
            return Ok(false);
        };
        if chooser.filter_list_open {
            chooser.filter_list_open = false;
            return Ok(true);
        }
        self.cancel_image_chooser()
    }

    fn cancel_image_chooser(&mut self) -> Result<bool, String> {
        self.sketch_memory.image.chooser = None;
        self.placement_notice("Ready".into());
        Ok(true)
    }

    fn confirm_image_chooser(&mut self) -> Result<bool, String> {
        let Some(chooser) = self.sketch_memory.image.chooser.clone() else {
            return Ok(false);
        };
        let full_path = if Path::new(&chooser.filename).is_absolute() {
            std::path::PathBuf::from(&chooser.filename)
        } else {
            Path::new(&chooser.directory).join(&chooser.filename)
        };
        let (decoded, raw_bytes) = match decode_image_file(&full_path) {
            Ok(pair) => pair,
            Err(message) => {
                self.sketch_memory.image.chooser = None;
                self.sketch_memory.image.warning_modal = Some(message);
                return Ok(true);
            }
        };
        let (edit, generation) = self.capture_sketch_tool_context()?;
        self.sketch_memory.image.chooser = None;
        self.sketch_tool = Some(SketchToolState::Image(Box::new(
            SketchImagePlacementState {
                edit,
                generation,
                reference: full_path.display().to_string(),
                linked: chooser.link,
                decoded,
                embedded_bytes_base64: encode_base64(&raw_bytes),
                pointer: Some([0.0, 0.0]),
            },
        )));
        self.placement_notice("Select Sketch Point".into());
        Ok(true)
    }

    fn select_browser_image(
        &mut self,
        sketch: DocumentSketchId,
        image: SketchEntityId,
    ) -> Result<bool, String> {
        let document = self
            .files
            .workspace()
            .active_document()
            .ok_or_else(|| "select image: expected an active document".to_string())?;
        let edit = self
            .active_sketch_edit()
            .filter(|e| e.document == document && e.sketch == sketch);
        if let Some(edit) = edit {
            self.store_sketch_click(
                edit,
                Some(image),
                oblikovati_session::selection::SelectionClickMode::Replace,
            )?;
        }
        Ok(true)
    }

    fn toggle_image_visibility(
        &mut self,
        sketch: DocumentSketchId,
        image: SketchEntityId,
    ) -> Result<bool, String> {
        let document = self
            .files
            .workspace()
            .active_document()
            .ok_or_else(|| "image visibility: expected an active document".to_string())?;
        self.files
            .commands(document)
            .map_err(|e| e.to_string())?
            .run("Image Visibility", |snapshot, _| {
                snapshot
                    .sketches
                    .update_image(sketch, image, |img| {
                        img.visible = !img.visible;
                    })
                    .map_err(|e| e.to_string())
            })
            .map_err(|e| e.to_string())?;
        Ok(true)
    }

    fn delete_sketch_image(
        &mut self,
        sketch: DocumentSketchId,
        image: SketchEntityId,
    ) -> Result<bool, String> {
        let document = self
            .files
            .workspace()
            .active_document()
            .ok_or_else(|| "delete image: expected an active document".to_string())?;
        self.files
            .commands(document)
            .map_err(|e| e.to_string())?
            .run("Delete Image", |snapshot, _| {
                snapshot
                    .sketches
                    .remove_image(sketch, image)
                    .map(|_| ())
                    .map_err(|e| e.to_string())
            })
            .map_err(|e| e.to_string())?;
        Ok(true)
    }

    /// Process pointer motion, click placement, and Escape while Image placement is active.
    pub(in crate::owner) fn process_sketch_image_placement(
        &mut self,
        mut tool: Box<SketchImagePlacementState>,
        event: ViewportEvent,
        window: &dyn HeadWindow,
    ) -> bool {
        if is_cancel_event(event) {
            self.placement_notice("Ready".into());
            return true;
        }
        let Some((position, click)) = placement_pointer(event) else {
            self.sketch_tool = Some(SketchToolState::Image(tool));
            return false;
        };
        if window.navigation_active() {
            self.sketch_tool = Some(SketchToolState::Image(tool));
            return false;
        }
        let Ok(Some(world)) = window.sketch_point(position, tool.edit.plane) else {
            self.sketch_tool = Some(SketchToolState::Image(tool));
            return false;
        };
        tool.pointer = Some(world);
        if click {
            let result = self.commit_sketch_image_placement(&mut tool, world);
            if let Err(cause) = result {
                self.command_notice = Some(DesktopCommandNotice::AuthoringFailed { cause });
            }
        }
        self.sketch_tool = Some(SketchToolState::Image(tool));
        true
    }

    fn commit_sketch_image_placement(
        &mut self,
        tool: &mut SketchImagePlacementState,
        anchor: [f64; 2],
    ) -> Result<(), String> {
        let [width, height] = tool.decoded.physical_size_cm;
        let reference = tool.reference.clone();
        let linked = tool.linked;
        let b64 = tool.embedded_bytes_base64.clone();
        self.files
            .commands(tool.edit.document)
            .map_err(|e| e.to_string())?
            .run("Insert Image", |snapshot, ids| {
                let id = ids.allocate_sketch_entity().map_err(|e| e.to_string())?;
                let mut img = SketchImage::new(id, reference, anchor, width, height, 0.0, 1.0);
                img.linked = linked;
                img.embedded_bytes_base64 = Some(b64);
                snapshot
                    .sketches
                    .add_image(tool.edit.sketch, img)
                    .map_err(|e| e.to_string())
            })
            .map_err(|e| e.to_string())?;
        tool.generation = self
            .files
            .workspace()
            .session(tool.edit.document)
            .map_err(|e| e.to_string())?
            .generation();
        self.placement_notice("Select Sketch Point".into());
        Ok(())
    }
}
