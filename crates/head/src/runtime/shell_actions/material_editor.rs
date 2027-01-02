// SPDX-License-Identifier: GPL-2.0-only
//! The host side of the Material Editor: the values of one material of the active document, and
//! the change of them as one undo step (#4429).

mod look;
mod physics;

use super::DesktopRuntime;
use oblikovati_foundation::DocumentId;
use oblikovati_gui::{GuiMaterial, GuiMaterialAction as Ask, GuiMaterialEditor};
use oblikovati_workspace::DocumentFiles;
use physics::ExtendedPhysics;
use serde::de::DeserializeOwned;
use std::sync::Arc;

/// The physical values beside the record. The type of the information belongs to a crate that the
/// host does not use, thus a function cannot name it.
macro_rules! extended_physics {
    ($more:expr) => {
        ExtendedPhysics {
            shear_modulus: &mut $more.shear_modulus,
            damping_coefficient: &mut $more.damping_coefficient,
            thermally_treated: &mut $more.thermally_treated,
            conductivity: &mut $more.thermal_conductivity_xyz,
        }
    };
}

macro_rules! stored_texts {
    ($more:expr) => {
        [
            &mut $more.description,
            &mut $more.comments,
            &mut $more.keywords,
            &mut $more.manufacturer,
            &mut $more.model,
            &mut $more.cost,
            &mut $more.url,
            &mut $more.keynote,
            &mut $more.mark,
        ]
    };
}

/// The open editor and the state of the document that it shows.
#[derive(Clone, Debug)]
pub(in crate::runtime) struct OpenMaterial {
    id: String,
    seen: (DocumentId, u64),
    pub(in crate::runtime) shown: Arc<GuiMaterialEditor>,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Do one request of the editor; a refusal shows in the editor and in the status bar.
    pub(super) fn material_action(&mut self, action: &Ask) -> Result<(), String> {
        match action {
            Ask::Open(id) => self.open_material(id),
            Ask::Apply(material) => self.store_material(material),
            Ask::Accept(material) => {
                self.store_material(material)?;
                self.frame.material_editor = None;
                Ok(())
            }
            Ask::Close => {
                self.frame.material_editor = None;
                Ok(())
            }
        }
    }

    fn open_material(&mut self, id: &str) -> Result<(), String> {
        let editor = GuiMaterialEditor {
            material: self.read_material(id)?,
            refusal: String::new(),
        };
        self.show_material(id, editor);
        Ok(())
    }

    fn show_material(&mut self, id: &str, editor: GuiMaterialEditor) {
        self.frame.material_editor = self.material_state().map(|seen| OpenMaterial {
            id: id.to_owned(),
            seen,
            shown: Arc::new(editor),
        });
    }

    fn material_state(&self) -> Option<(DocumentId, u64)> {
        let document = self.workspace.active_document()?;
        Some((document.id(), document.generation()))
    }

    fn read_material(&self, id: &str) -> Result<GuiMaterial, String> {
        let mut owned = self.workspace.owned_material(id).ok_or_else(|| {
            format!("material {id:?}: expected a material that the active document owns")
        })?;
        let (info, more) = &mut owned;
        let mut material = GuiMaterial {
            id: id.to_owned(),
            name: info.display_name.clone(),
            material_type: more.material_type.label().to_owned(),
            appearance: look::of(&self.workspace, &info.appearance_id),
            physical: physics::read(info, &extended_physics!(more)),
            ..Default::default()
        };
        let shown = identity_texts(&mut material).into_iter();
        for (shown, stored) in shown.zip(stored_texts!(more)) {
            shown.clone_from(stored);
        }
        Ok(material)
    }

    /// Store the values, and show what the document has now or why it refused them.
    fn store_material(&mut self, wanted: &GuiMaterial) -> Result<(), String> {
        let stored = self.write_material(wanted);
        if let Err(cause) = &stored {
            self.refuse_material(cause);
            return stored;
        }
        self.sync_display_from_workspace()?;
        self.open_material(&wanted.id)
    }

    fn refuse_material(&mut self, cause: &str) {
        if let Some(open) = self.frame.material_editor.as_mut() {
            Arc::make_mut(&mut open.shown).refusal = cause.to_owned();
        }
    }

    fn write_material(&mut self, wanted: &GuiMaterial) -> Result<(), String> {
        require_name(wanted)?;
        let before = self.read_material(&wanted.id)?.physical;
        let kind = kind_from_label(&wanted.material_type)?;
        let mut wanted = wanted.clone();
        let id = wanted.id.clone();
        self.workspace.edit_owned_material(&id, |info, more| {
            more.material_type = kind;
            info.display_name.clone_from(&wanted.name);
            let shown = identity_texts(&mut wanted).into_iter();
            for (shown, stored) in shown.zip(stored_texts!(more)) {
                stored.clone_from(shown);
            }
            physics::store(info, extended_physics!(more), &before, &wanted.physical);
        })
    }

    /// Follow a change of the document, for example Undo. The editor closes when its material or
    /// its document is not there any more.
    pub(in crate::runtime) fn refresh_material_editor(&mut self) {
        let Some(open) = self.frame.material_editor.as_ref() else {
            return;
        };
        let now = self.material_state();
        if now == Some(open.seen) {
            return;
        }
        let id = open.id.clone();
        let is_same_document = now.is_some_and(|(document, _)| document == open.seen.0);
        if !is_same_document || self.open_material(&id).is_err() {
            self.frame.material_editor = None;
        }
    }
}

fn require_name(wanted: &GuiMaterial) -> Result<(), String> {
    let (id, name) = (&wanted.id, &wanted.name);
    match name.trim().is_empty() {
        true => Err(format!(
            "name {name:?} of material {id:?}: expected at least one visible character"
        )),
        false => Ok(()),
    }
}

/// The texts of the Identity tab after the name, in the order of `stored_texts`.
fn identity_texts(material: &mut GuiMaterial) -> [&mut String; 9] {
    [
        &mut material.description,
        &mut material.comments,
        &mut material.keywords,
        &mut material.manufacturer,
        &mut material.model,
        &mut material.cost,
        &mut material.url,
        &mut material.keynote,
        &mut material.mark,
    ]
}

/// The type with this label. The document stores "Paint/Coating" as `paintCoating`.
fn kind_from_label<T: DeserializeOwned>(label: &str) -> Result<T, String> {
    let letters: String = label.chars().filter(|it| it.is_alphanumeric()).collect();
    let mut rest = letters.chars();
    let first = rest.next().map(|it| it.to_ascii_lowercase());
    let stored: String = first.into_iter().chain(rest).collect();
    serde_json::from_value(stored.into())
        .map_err(|cause| format!("material type {label:?}: expected a known type: {cause}"))
}

#[cfg(test)]
#[path = "material_editor_tests.rs"]
mod tests;
