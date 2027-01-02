// SPDX-License-Identifier: GPL-2.0-only
//! The session of the Appearance Browser and of its editors (#4429). The workspace keeps the open
//! edit; this session keeps what the windows show of it.

use super::DesktopRuntime;
use oblikovati_command_core::{
    AppearanceEditing, AppearanceRow, PreviewLight, PreviewScene, SurfaceInformation,
    SurfacePicture, SurfaceValue,
};
use oblikovati_foundation::DocumentId;
use oblikovati_gui::{
    GuiAppearanceAction as Action, GuiAppearanceBrowser, GuiAppearanceEditor, GuiAppearanceWindows,
    GuiSaveAnswer, GuiTextureEditor,
};
use oblikovati_workspace::{DocumentFiles, Workspace};
use std::{collections::BTreeMap, sync::Arc};

/// The GUI draws a picture with at most this many cells on a side.
const PICTURE_SIDE: u32 = 64;

/// An image slot that waits for a picture file.
#[derive(Clone, Debug)]
struct PictureWish {
    slot: String,
    /// An effect asked for the picture, thus its texture opens after the choice.
    opens_texture: bool,
}

/// What the windows for appearances show.
#[derive(Debug, Default)]
pub(super) struct AppearanceSession {
    has_browser: bool,
    /// The user selected another appearance, thus the open edit waits without a window.
    is_parked: bool,
    selected: String,
    scene: PreviewScene,
    light: PreviewLight,
    texture: Option<String>,
    wish: Option<PictureWish>,
    /// The request that waits for the answer to "Save Edits".
    waiting: Option<Action>,
    refusal: String,
    rows: Arc<Vec<AppearanceRow>>,
    library: Arc<Vec<AppearanceRow>>,
    face_uses: BTreeMap<String, usize>,
    /// The document that the rows and the windows show.
    seen: Option<(DocumentId, u64)>,
    is_stale: bool,
    pub(super) shown: Option<Arc<GuiAppearanceWindows>>,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Do one request of the windows. A refusal shows in the editor and in the status bar.
    pub(super) fn appearance_action(&mut self, action: &Action) {
        self.frame.appearance.is_stale = true;
        self.frame.appearance.refusal.clear();
        let done = if self.must_ask_before(action) {
            self.frame.appearance.waiting = Some(action.clone());
            Ok(())
        } else {
            self.run_appearance_action(action)
        };
        if let Err(cause) = done {
            self.status_message = format!("Appearance: {cause}");
            self.frame.appearance.refusal = cause;
        }
    }

    /// True when `action` ends an edit that has changes.
    fn must_ask_before(&self, action: &Action) -> bool {
        let Some((id, edit)) = self.workspace.appearance_edit() else {
            return false;
        };
        let ends = match action {
            Action::Close
            | Action::Create(_)
            | Action::Duplicate { .. }
            | Action::Rename { .. } => true,
            Action::Edit(other) => self.frame.appearance.is_parked || other != id,
            _ => false,
        };
        ends && edit.is_changed()
    }

    fn run_appearance_action(&mut self, action: &Action) -> Result<(), String> {
        let session = &mut self.frame.appearance;
        match action {
            Action::OpenBrowser => session.has_browser = true,
            Action::CloseBrowser => session.has_browser = false,
            Action::Select(id) => self.select_appearance(id),
            Action::SetScene(scene) => session.scene = *scene,
            Action::SetLight(light) => session.light = *light,
            Action::OpenTexture(slot) => session.texture = Some(slot.clone()),
            Action::CloseTexture => session.texture = None,
            Action::CancelPicture => session.wish = None,
            Action::ChoosePicture(slot) => session.choose_picture(slot),
            Action::Close | Action::Cancel => self.end_appearance_edit(),
            other => return self.change_appearance(other),
        }
        Ok(())
    }

    /// The requests that change the document or the open edit.
    fn change_appearance(&mut self, action: &Action) -> Result<(), String> {
        match action {
            Action::Create(kind) => self.create_and_edit_appearance(kind),
            Action::Duplicate { id, as_generic } => {
                self.copy_appearance(id.as_deref(), *as_generic)
            }
            Action::Edit(id) => self.edit_appearance(id),
            Action::Rename { id, name } => self.rename_appearance(id, name),
            Action::Assign(id) => self.assign_document_appearance(id),
            Action::Change { slot, field, value } => {
                self.change_surface(slot.as_deref(), field, value.clone())
            }
            Action::SetInformation(info) => self.set_appearance_information(info),
            Action::PickPicture(name, picture) => self.pick_picture(name, picture),
            Action::Apply => self.apply_appearance(),
            Action::Accept => self.accept_appearance(),
            Action::AnswerSave(answer) => self.answer_save(*answer),
            _ => self.move_appearance(action),
        }
    }

    /// The requests that put an appearance into a collection or remove it.
    fn move_appearance(&mut self, action: &Action) -> Result<(), String> {
        match action {
            Action::Delete(id) => self.delete_appearance(id),
            Action::AddToDocument(id) => self.workspace.add_library_appearance(id),
            Action::AddToProject(id) => self.workspace.add_appearance_to_project(id),
            _ => Ok(()),
        }
    }

    /// The editor of the appearance closes with it, also when it has open changes.
    fn delete_appearance(&mut self, id: &str) -> Result<(), String> {
        let is_open = self
            .workspace
            .appearance_edit()
            .is_some_and(|it| it.0 == id);
        self.workspace.delete_appearance(id)?;
        if is_open {
            self.end_appearance_edit();
        }
        Ok(())
    }

    fn create_and_edit_appearance(&mut self, kind: &str) -> Result<(), String> {
        let id = self.workspace.create_appearance(kind)?;
        self.edit_appearance(&id)
    }

    fn set_appearance_information(&mut self, info: &SurfaceInformation) -> Result<(), String> {
        self.workspace
            .appearance_edit_mut()?
            .set_information(info.clone());
        Ok(())
    }

    fn accept_appearance(&mut self) -> Result<(), String> {
        self.apply_appearance()?;
        self.end_appearance_edit();
        Ok(())
    }

    /// Another appearance hides the editor. Its changes stay until the user opens it again.
    fn select_appearance(&mut self, id: &str) {
        self.frame.appearance.selected = id.to_owned();
        let edit = self.workspace.appearance_edit();
        let Some((open, edit)) = edit.filter(|(open, _)| *open != id) else {
            return;
        };
        if self.frame.appearance.is_parked && open != id {
            return;
        }
        if edit.is_changed() {
            self.frame.appearance.park();
        } else {
            self.end_appearance_edit();
        }
    }

    fn edit_appearance(&mut self, id: &str) -> Result<(), String> {
        let open = self.workspace.appearance_edit().map(|(open, _)| open);
        if open == Some(id) && !self.frame.appearance.is_parked {
            return Ok(());
        }
        self.workspace.open_appearance_edit(id)?;
        let edit = self.workspace.appearance_edit();
        let scene = edit.map(|(_, edit)| edit.scene()).unwrap_or_default();
        self.frame.appearance.begin(id, scene);
        Ok(())
    }

    /// The workspace has one open edit, thus the edit of the window opens again after the change.
    fn rename_appearance(&mut self, id: &str, name: &str) -> Result<(), String> {
        let open = self.workspace.appearance_edit();
        let open = open.map(|(open, _)| open.to_owned());
        self.workspace.open_appearance_edit(id)?;
        let renamed = self.apply_appearance_name(name);
        match open {
            Some(open) => self.workspace.open_appearance_edit(&open)?,
            None => self.workspace.close_appearance_edit(),
        }
        renamed
    }

    fn apply_appearance_name(&mut self, name: &str) -> Result<(), String> {
        let edit = self.workspace.appearance_edit_mut()?;
        let information = SurfaceInformation {
            name: name.to_owned(),
            ..edit.information().clone()
        };
        edit.set_information(information);
        self.apply_appearance()
    }

    fn copy_appearance(&mut self, id: Option<&str>, as_generic: bool) -> Result<(), String> {
        let open = self.workspace.appearance_edit();
        let id = id.or(open.map(|(id, _)| id)).map(str::to_owned);
        let id = id.ok_or("Duplicate: expected an open appearance, got none")?;
        let copy = self.workspace.duplicate_appearance(&id, as_generic)?;
        self.edit_appearance(&copy)
    }

    /// A change that needs a picture opens the file chooser. A computed texture opens its editor.
    fn change_surface(
        &mut self,
        slot: Option<&str>,
        field: &str,
        value: SurfaceValue,
    ) -> Result<(), String> {
        let is_computed = matches!(value, SurfaceValue::Texture(_));
        let edit = self.workspace.appearance_edit_mut()?;
        let wanted = edit.change(slot, field, value)?;
        let session = &mut self.frame.appearance;
        if is_computed {
            session.texture = Some(field.to_owned());
        }
        session.wish = wanted.map(|slot| PictureWish {
            slot,
            opens_texture: true,
        });
        Ok(())
    }

    fn pick_picture(&mut self, name: &str, picture: &SurfacePicture) -> Result<(), String> {
        let wish = self.frame.appearance.wish.take();
        let wish = wish.ok_or("Image: expected an image slot that waits for a picture")?;
        let value = SurfaceValue::Picture(name.to_owned(), picture.clone());
        let edit = self.workspace.appearance_edit_mut()?;
        edit.change(None, &wish.slot, value)?;
        if wish.opens_texture {
            self.frame.appearance.texture = Some(wish.slot);
        }
        Ok(())
    }

    fn apply_appearance(&mut self) -> Result<(), String> {
        self.workspace.apply_appearance_edit()?;
        self.sync_display_from_workspace().map(|_| ())
    }

    /// Yes applies the changes and No drops them; then the request that waits continues.
    fn answer_save(&mut self, answer: GuiSaveAnswer) -> Result<(), String> {
        let waiting = self.frame.appearance.waiting.take();
        match answer {
            GuiSaveAnswer::Cancel => return Ok(()),
            GuiSaveAnswer::Yes => self.apply_appearance()?,
            GuiSaveAnswer::No => self.end_appearance_edit(),
        }
        waiting.map_or(Ok(()), |action| self.run_appearance_action(&action))
    }

    fn end_appearance_edit(&mut self) {
        self.workspace.close_appearance_edit();
        let session = &mut self.frame.appearance;
        session.is_parked = false;
        session.texture = None;
        session.wish = None;
    }

    /// Make the content of the windows again after a request or after a change of the document.
    pub(super) fn refresh_appearance_windows(&mut self) {
        let document = self.workspace.active_document();
        let now = document.map(|document| (document.id(), document.generation()));
        let session = &mut self.frame.appearance;
        if session.seen == now && !session.is_stale {
            return;
        }
        if session.has_browser {
            match self.workspace.document_appearances() {
                Ok(rows) => session.rows = Arc::new(rows),
                Err(cause) => session.refusal = cause,
            }
            session.face_uses = face_uses(&self.workspace);
            // A new project or a change of its library brings other appearances.
            session.library = Arc::new(self.workspace.library_appearances());
        }
        session.seen = now;
        session.is_stale = false;
        session.shown = session.windows(&self.workspace).map(Arc::new);
    }
}

impl AppearanceSession {
    fn choose_picture(&mut self, slot: &str) {
        self.wish = Some(PictureWish {
            slot: slot.to_owned(),
            opens_texture: slot != "image",
        });
    }

    fn begin(&mut self, id: &str, scene: PreviewScene) {
        self.selected = id.to_owned();
        self.scene = scene;
        self.light = PreviewLight::default();
        self.is_parked = false;
        self.texture = None;
        self.wish = None;
    }

    fn park(&mut self) {
        self.is_parked = true;
        self.texture = None;
        self.wish = None;
    }

    fn windows<F: DocumentFiles>(&self, workspace: &Workspace<F>) -> Option<GuiAppearanceWindows> {
        let edit = workspace
            .appearance_edit()
            .map(|(_, e)| e)
            .filter(|_| !self.is_parked || self.waiting.is_some());
        if !self.has_browser && edit.is_none() {
            return None;
        }
        let question = self.waiting.as_ref().and(edit);
        let editor = edit.filter(|_| !self.is_parked).map(|e| self.editor(e));
        Some(GuiAppearanceWindows {
            kinds: appearance_kind_names::<F>(),
            browser: self.browser_window(),
            editor,
            question: question.map_or(String::new(), |e| e.information().name.clone()),
            refusal: self.refusal.clone(),
        })
    }

    fn browser_window(&self) -> Option<GuiAppearanceBrowser> {
        self.has_browser.then(|| GuiAppearanceBrowser {
            document: self.rows.clone(),
            library: self.library.clone(),
            selected: self.selected.clone(),
            face_uses: self.face_uses.clone(),
        })
    }

    fn editor(&self, edit: &dyn AppearanceEditing) -> GuiAppearanceEditor {
        GuiAppearanceEditor {
            kind: edit.family().to_owned(),
            source: "Document".into(),
            information: edit.information().clone(),
            sections: edit.form(None),
            preview: edit.preview(self.scene, self.light, PICTURE_SIDE),
            scene: self.scene,
            light: self.light,
            is_changed: edit.is_changed(),
            texture: self.texture_editor(edit),
            wants_picture: self.wish.is_some(),
        }
    }

    /// The editor closes by itself when its slot has no texture any more.
    fn texture_editor(&self, edit: &dyn AppearanceEditing) -> Option<GuiTextureEditor> {
        let slot = self.texture.as_deref()?;
        let (sample, size_mm) = edit.texture(slot, PICTURE_SIDE)?;
        Some(GuiTextureEditor {
            slot: slot.to_owned(),
            name: edit.texture_name(slot)?,
            sections: edit.form(Some(slot)),
            sample,
            size_mm,
        })
    }
}

/// The number of faces with their own appearance, for each appearance of the active document.
fn face_uses<F: DocumentFiles>(workspace: &Workspace<F>) -> BTreeMap<String, usize> {
    let assets = workspace.active_document().and_then(|it| it.assets());
    let mut uses = BTreeMap::new();
    for (_, id) in assets
        .into_iter()
        .flat_map(|it| it.assignments.face_appearances())
    {
        *uses.entry(id.to_owned()).or_default() += 1;
    }
    uses
}

fn appearance_kind_names<F: DocumentFiles>() -> Vec<String> {
    Workspace::<F>::appearance_kinds()
        .into_iter()
        .map(str::to_owned)
        .collect()
}
