// SPDX-License-Identifier: GPL-2.0-only
//! What the tools for shaders do with the appearances of a document: merge them, make one from a
//! color, and read the one that a body shows (#4405).

use crate::{appearance_editing::canonical_body_reference, workspace::Workspace};
use oblikovati_assets::{AppearanceDraft, DocumentAssets};
use oblikovati_command_core::{AppearanceEditing, SurfaceInformation, SurfaceValue};
use oblikovati_storage::DocumentFiles;

/// The field for the color in each form of this kind.
const COLOR_FIELD: &str = "color";
const COLORED_KIND: &str = "Generic";

fn add_colored(assets: &mut DocumentAssets, name: &str, color: [u8; 3]) -> Result<String, String> {
    let id = assets.create_appearance(COLORED_KIND)?;
    let mut draft = AppearanceDraft::open(assets, &id)?;
    draft.change(None, COLOR_FIELD, SurfaceValue::Color(color))?;
    draft.set_information(SurfaceInformation {
        name: name.into(),
        ..draft.information().clone()
    });
    draft.apply(assets)?;
    Ok(id)
}

impl<F: DocumentFiles> Workspace<F> {
    /// Give each use of the `others` to the appearance `keep` and delete the `others`, as one
    /// undo step.
    ///
    /// # Example
    /// ```
    /// let mut ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default());
    /// assert!(ws.merge_appearances("red", &["green".into()]).is_err(), "no document is open");
    /// ```
    pub fn merge_appearances(&mut self, keep: &str, others: &[String]) -> Result<(), String> {
        let change = |assets: &mut DocumentAssets| {
            let mut others = others.iter();
            others.try_for_each(|other| assets.merge_appearances(keep, other))
        };
        self.state.change_appearances("Merge Appearances", change)?;
        let open = self.appearance_edit().map(|(open, _)| open);
        if open.is_some_and(|open| others.iter().any(|other| other == open)) {
            self.close_appearance_edit();
        }
        Ok(())
    }

    /// Add an appearance with this color to the active document as one undo step; the answer is
    /// its identity.
    ///
    /// # Example
    /// ```
    /// let mut ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default());
    /// assert!(ws.create_colored_appearance("Red", [255, 0, 0]).is_err(), "no document is open");
    /// ```
    pub fn create_colored_appearance(
        &mut self,
        name: &str,
        color: [u8; 3],
    ) -> Result<String, String> {
        let change = |assets: &mut DocumentAssets| add_colored(assets, name, color);
        self.state.change_appearances("Create Appearance", change)
    }

    /// The appearance of a body of the active document: its own, or else the one of the part.
    ///
    /// # Example
    /// ```
    /// let ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default());
    /// assert_eq!(ws.body_appearance_ids("00"), [None, None]);
    /// ```
    pub fn body_appearance_ids(&self, body_key: &str) -> [Option<&str>; 2] {
        let assets = self.active_document().and_then(|it| it.assets());
        let body = canonical_body_reference(body_key).ok();
        let (Some(assets), Some(body)) = (assets, body) else {
            return [None, None];
        };
        let given = &assets.assignments;
        let own = given.body_appearance_id(&body);
        [own, given.effective_appearance_id(&body)]
    }
}
