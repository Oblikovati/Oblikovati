// SPDX-License-Identifier: GPL-2.0-only
//! Commands that delete the picked surfaces and curves, the whole model, or the empty layers of a
//! part (#4405). Each one is one undo step.

use super::browser::DELETE;
use crate::runtime::{DesktopRuntime, construction_plane::PROTECTED};
use oblikovati_api::wire::{
    BodyCollectionInfo, BodyInfo, CollectionsListResult, METHOD_COLLECTIONS_LIST,
};
use oblikovati_command_core::{GeometryKind, ModelItem};
use oblikovati_foundation::{DatumFeatureId, DocumentSketchId};
use oblikovati_gui::{DELETE_ACTIVE_TITLE, DELETE_MODEL_TITLE, GuiSheetNotice, notice_command};
use oblikovati_viewport::{ViewportEvent, ViewportInput, ViewportPhysicalKey};
use oblikovati_workspace::DocumentFiles;
use std::collections::BTreeSet;

const MODEL: &str = "Edit.DeleteModel";
const NULL_NODES: &str = "Edit.DeleteNullNodes";
pub(super) const NOTHING: &str = "Nothing to delete";

/// The features to delete, the last one first, and how many objects stay because of a locked layer.
#[derive(Debug, Default, PartialEq)]
pub(super) struct Doomed {
    pub(super) features: Vec<DatumFeatureId>,
    pub(super) locked: usize,
}

/// The user picked the full surface or the full curve `body`, and not only a part of it. A solid
/// belongs to a chain of features, thus these commands do not take it.
pub(super) fn is_whole(body: &BodyInfo, items: &[String]) -> bool {
    let takes = |item: &&String| match ModelItem::of(item) {
        ModelItem::Geometry(it) => match it.kind {
            GeometryKind::Edge => body.faces == 0,
            GeometryKind::Face => body.faces == 1,
            _ => true,
        },
        _ => true,
    };
    let whole: Vec<String> = items.iter().filter(takes).cloned().collect();
    !body.solid && super::body_visibility::is_picked(body, &whole)
}

/// Only the layer knows its bodies: the list of the bodies does not name the layer.
pub(super) fn has_body(layer: &BodyCollectionInfo, body: &BodyInfo) -> bool {
    let mut keys = layer.body_keys.iter().flatten();
    keys.any(|key| key.eq_ignore_ascii_case(&body.key))
}

pub(super) fn is_locked(body: &BodyInfo, layers: &[BodyCollectionInfo]) -> bool {
    let mut locked = layers.iter().filter(|layer| layer.reference_lock);
    locked.any(|layer| has_body(layer, body))
}

/// The IDs of the layers without one of the `bodies`. A locked layer stays.
pub(super) fn empty_layers(layers: Vec<BodyCollectionInfo>, bodies: &[BodyInfo]) -> Vec<String> {
    let is_empty = |layer: &BodyCollectionInfo| !bodies.iter().any(|it| has_body(layer, it));
    let layers = layers
        .into_iter()
        .filter(|it| !it.reference_lock && is_empty(it));
    layers.map(|layer| layer.id).collect()
}

/// The features of `bodies` that are not on a locked layer.
pub(super) fn doomed(
    bodies: &[BodyInfo],
    layers: &[BodyCollectionInfo],
    order: &[DatumFeatureId],
) -> Doomed {
    let (locked, free): (Vec<_>, Vec<_>) = bodies.iter().partition(|body| is_locked(body, layers));
    let owners = |bodies: &[&BodyInfo]| -> BTreeSet<u64> {
        bodies.iter().map(|body| body.feature_id).collect()
    };
    let (kept, mut gone) = (owners(&locked), owners(&free));
    gone.retain(|feature| !kept.contains(feature));
    let last_first = order.iter().rev().copied();
    Doomed {
        features: last_first.filter(|it| gone.contains(&it.0)).collect(),
        locked: kept.len(),
    }
}

pub(super) fn report(deleted: usize, locked: usize) -> String {
    match locked {
        0 => format!("{deleted} objects deleted"),
        _ => format!("{deleted} objects deleted ({locked} skipped: locked)"),
    }
}

fn is_delete_key(event: &ViewportEvent) -> bool {
    matches!(
        event,
        ViewportEvent::Input(ViewportInput::PhysicalKey {
            key: ViewportPhysicalKey::Delete,
            pressed: true,
            ..
        })
    )
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Run a command of this module; `false` when `command` is another command.
    pub(super) fn try_scene_delete_command(&mut self, command: &str) -> Result<bool, String> {
        match command {
            MODEL => self.ask_delete_model()?,
            NULL_NODES => self.delete_empty_layers()?,
            _ if Some(command) == notice_command(DELETE_ACTIVE_TITLE) => {
                self.delete_active(DELETE)?
            }
            _ if Some(command) == notice_command(DELETE_MODEL_TITLE) => self.delete_model()?,
            _ => return Ok(false),
        }
        Ok(true)
    }

    /// The Delete key asks about the picked surfaces and curves; `false` leaves the key to the
    /// other consumers.
    pub(in crate::runtime) fn delete_key_takes_objects(&mut self, event: &ViewportEvent) -> bool {
        if !is_delete_key(event) || self.delete_key_is_busy() {
            return false;
        }
        let has_marks = self.delete_picked_marks();
        match self.doomed_picks() {
            Ok(picks) if picks == Doomed::default() => {
                return has_marks || self.refuse_default_planes();
            }
            Ok(picks) if picks.features.is_empty() => {
                self.status_message = report(0, picks.locked);
            }
            Ok(_) => self.ask_deletion(DELETE_ACTIVE_TITLE, "Delete active?"),
            Err(cause) => self.status_message = cause,
        }
        true
    }

    /// Locators and cameras go without a question. `true` when there were some, or a refusal.
    fn delete_picked_marks(&mut self) -> bool {
        let locators = self.delete_picked_locators();
        let marks = locators.and_then(|done| Ok(self.delete_picked_cameras()? || done));
        marks.unwrap_or_else(|cause| {
            self.status_message = cause;
            true
        })
    }

    /// A text field, a menu or a sketch uses the Delete key.
    fn delete_key_is_busy(&self) -> bool {
        let is_text = self.frame.want_text_input || self.frame.popup_open;
        is_text || self.frame.in_sketch || !self.is_active_part()
    }

    /// The planes of the origin stay, and the user gets the reason.
    fn refuse_default_planes(&mut self) -> bool {
        let mut items = self.selected_model_items().iter();
        let has_plane = items.any(|item| item.starts_with("origin/plane/"));
        if has_plane {
            self.status_message = PROTECTED.into();
        }
        has_plane
    }

    pub(super) fn ask_deletion(&mut self, title: &'static str, text: &str) {
        self.frame.sheet_notice = Some(GuiSheetNotice {
            title,
            text: text.into(),
            answer: "OK",
        });
        self.status_message = text.into();
    }

    fn doomed_picks(&mut self) -> Result<Doomed, String> {
        let items = self.picked_items()?;
        if items.is_empty() {
            return Ok(Doomed::default());
        }
        let mut bodies = self.listed_bodies()?;
        bodies.retain(|body| is_whole(body, &items));
        Ok(doomed(
            &bodies,
            &self.listed_layers()?,
            &self.feature_order(),
        ))
    }

    /// The features as the browser lists them: a feature comes after its inputs.
    pub(super) fn feature_order(&self) -> Vec<DatumFeatureId> {
        let rows = self.frame.projection.browser_features().iter();
        rows.map(|row| row.id).collect()
    }

    /// `step` is the name of the undo step.
    pub(super) fn delete_active(&mut self, step: &str) -> Result<(), String> {
        let picks = self.doomed_picks()?;
        self.delete_doomed(step, &picks, Vec::new())
    }

    fn ask_delete_model(&mut self) -> Result<(), String> {
        let browser = self.frame.projection.browser();
        let is_empty = browser.is_none_or(|it| it.features.is_empty() && it.sketches.is_empty());
        if is_empty || !self.is_active_part() {
            self.status_message = NOTHING.into();
            return Ok(());
        }
        self.ask_deletion(DELETE_MODEL_TITLE, "Delete model?");
        Ok(())
    }

    /// The lights, the cameras, the appearances and the layers stay.
    fn delete_model(&mut self) -> Result<(), String> {
        let layers = self.listed_layers()?;
        let mut locked = self.listed_bodies()?;
        locked.retain(|body| is_locked(body, &layers));
        let kept: BTreeSet<u64> = locked.iter().map(|body| body.feature_id).collect();
        let order = self.feature_order().into_iter().rev();
        let doomed = Doomed {
            features: order.filter(|it| !kept.contains(&it.0)).collect(),
            locked: kept.len(),
        };
        let browser = self.frame.projection.browser();
        let sketches = browser.map(|it| it.sketches.iter().map(|row| row.id).collect());
        self.delete_doomed(DELETE, &doomed, sketches.unwrap_or_default())
    }

    fn delete_doomed(
        &mut self,
        step: &str,
        doomed: &Doomed,
        sketches: Vec<DocumentSketchId>,
    ) -> Result<(), String> {
        let deleted = doomed.features.len() + sketches.len();
        self.dismiss_all_domain_panels(true);
        self.clear_picked_items()?;
        if deleted > 0 {
            self.delete_browser_items(step, &sketches, &doomed.features)?;
        }
        self.status_message = report(deleted, doomed.locked);
        Ok(())
    }

    pub(in crate::runtime) fn listed_layers(&mut self) -> Result<Vec<BodyCollectionInfo>, String> {
        let reply: CollectionsListResult = self.listed(METHOD_COLLECTIONS_LIST)?;
        Ok(reply.collections.unwrap_or_default())
    }

    /// A layer without bodies and a folder without layers are empty nodes. A locked layer stays.
    fn delete_empty_layers(&mut self) -> Result<(), String> {
        self.status_message = match self.delete_unused_rows("Delete Null Nodes")? {
            0 => NOTHING.into(),
            count => format!("{count} null nodes deleted"),
        };
        Ok(())
    }
}

#[cfg(test)]
#[path = "scene_delete_tests.rs"]
pub(super) mod tests;
