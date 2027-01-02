// SPDX-License-Identifier: GPL-2.0-only
//! Pure GUI view-model DTOs for Part Design Views and Model States (#4308).

use oblikovati_api::types::{
    FRONT_VIEW_ORIENTATION, ISO_TOP_RIGHT_VIEW_ORIENTATION, PART_ANNOTATION_SCALE_AUTO,
    PartAnnotationScale, PartDesignViewCamera, RIGHT_VIEW_ORIENTATION, TOP_VIEW_ORIENTATION,
    ViewOrientationTypeEnum,
};
use std::collections::BTreeMap;

/// Read-only browser representation of one part design view.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiPartDesignView {
    pub id: u64,
    pub name: String,
    pub built_in: bool,
    pub active: bool,
    pub locked: bool,
    pub published: bool,
    pub autosave_camera: bool,
    pub annotation_scale: PartAnnotationScale,
    pub standard_orientation: ViewOrientationTypeEnum,
    pub camera: Option<PartDesignViewCamera>,
}

impl GuiPartDesignView {
    /// Read the optional saved camera for menu enablement.
    pub fn camera(&self) -> Option<&PartDesignViewCamera> {
        self.camera.as_ref()
    }
}

impl oblikovati_api::contract::PartDesignView for GuiPartDesignView {
    fn id(&self) -> u64 {
        self.id
    }
    fn name(&self) -> String {
        self.name.clone()
    }
    fn built_in(&self) -> bool {
        self.built_in
    }
    fn primary(&self) -> bool {
        self.id == 1
    }
    fn active(&self) -> bool {
        self.active
    }
    fn locked(&self) -> bool {
        self.locked
    }
    fn published(&self) -> bool {
        self.published
    }
    fn autosave_camera(&self) -> bool {
        self.autosave_camera
    }
    fn annotation_scale(&self) -> PartAnnotationScale {
        self.annotation_scale.clone()
    }
    fn standard_orientation(&self) -> ViewOrientationTypeEnum {
        self.standard_orientation
    }
}

/// Read-only ordered collection of part design views for the model browser.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiPartDesignViews {
    pub views: Vec<GuiPartDesignView>,
}

const AUTO_ANNOTATION_SCALE: PartAnnotationScale = PartAnnotationScale {
    mode: PART_ANNOTATION_SCALE_AUTO,
    numerator: 0,
    denominator: 0,
};

fn built_in_design_view(
    id: u64,
    name: &str,
    standard_orientation: ViewOrientationTypeEnum,
) -> GuiPartDesignView {
    GuiPartDesignView {
        id,
        name: name.into(),
        built_in: true,
        active: id == 1,
        locked: false,
        published: true,
        autosave_camera: true,
        annotation_scale: AUTO_ANNOTATION_SCALE,
        standard_orientation,
        camera: None,
    }
}

impl Default for GuiPartDesignViews {
    fn default() -> Self {
        let defaults = [
            (1, "Primary", ViewOrientationTypeEnum(0)),
            (2, "Isometric", ISO_TOP_RIGHT_VIEW_ORIENTATION),
            (3, "Front", FRONT_VIEW_ORIENTATION),
            (4, "Top", TOP_VIEW_ORIENTATION),
            (5, "Right", RIGHT_VIEW_ORIENTATION),
        ];
        let views = defaults
            .into_iter()
            .map(|(id, name, orient)| built_in_design_view(id, name, orient))
            .collect();
        Self { views }
    }
}

impl GuiPartDesignViews {
    /// Returns all part design views in browser order.
    pub fn list(&self) -> &[GuiPartDesignView] {
        &self.views
    }

    /// Returns the currently active part design view, if any.
    pub fn active(&self) -> Option<&GuiPartDesignView> {
        self.views.iter().find(|view| view.active)
    }

    /// Looks up a part design view by its identifier.
    pub fn get(&self, id: u64) -> Result<&GuiPartDesignView, String> {
        self.views
            .iter()
            .find(|view| view.id == id)
            .ok_or_else(|| format!("part view ID {id}: expected an existing view"))
    }

    /// Validates that at least one design view exists, one is active, and all names are valid.
    pub fn validate(&self) -> Result<(), String> {
        if self.views.is_empty() {
            return Err("part views: expected at least one design view".into());
        }
        if self.active().is_none() {
            return Err("part views: expected an active design view".into());
        }
        for view in &self.views {
            if view.name.trim().is_empty() || view.name.contains('\0') {
                return Err(format!(
                    "part view {:?}: expected a nonempty name without NUL",
                    view.name
                ));
            }
        }
        Ok(())
    }
}

/// Edit scope for Part Model States.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiModelStateEditScope {
    #[default]
    ActiveMember,
    AllMembers,
}

/// One model-state row displayed in the model browser.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiModelStateMember {
    pub id: u64,
    pub name: String,
    pub primary: bool,
}

/// Browser snapshot of a document's model states and per-feature suppression overrides.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiModelStateMembers {
    pub members: Vec<GuiModelStateMember>,
    pub active_id: u64,
    pub edit_scope: GuiModelStateEditScope,
    pub suppression_overrides: BTreeMap<(u64, u64), bool>,
}

impl Default for GuiModelStateMembers {
    fn default() -> Self {
        Self {
            members: vec![GuiModelStateMember {
                id: 1,
                name: "Primary".into(),
                primary: true,
            }],
            active_id: 1,
            edit_scope: GuiModelStateEditScope::ActiveMember,
            suppression_overrides: BTreeMap::new(),
        }
    }
}

impl GuiModelStateMembers {
    /// Returns all model state members in browser order.
    pub fn list(&self) -> &[GuiModelStateMember] {
        &self.members
    }

    /// Returns the currently active model state member, if any.
    pub fn active(&self) -> Option<&GuiModelStateMember> {
        self.members.iter().find(|m| m.id == self.active_id)
    }

    /// Returns the current model state edit scope.
    pub fn edit_scope(&self) -> GuiModelStateEditScope {
        self.edit_scope
    }

    /// Validates that at least one model state exists, the active ID is valid, and all names are valid.
    pub fn validate(&self) -> Result<(), String> {
        if self.members.is_empty() {
            return Err("model states: expected at least one member".into());
        }
        if self.active().is_none() {
            return Err(format!(
                "active model state {}: expected an existing member",
                self.active_id
            ));
        }
        for member in &self.members {
            if member.name.trim().is_empty() || member.name.contains('\0') {
                return Err(format!(
                    "model state {:?}: expected a nonempty name without NUL",
                    member.name
                ));
            }
        }
        Ok(())
    }

    /// Inserts a new non-primary model state member with a unique non-zero ID and valid name.
    pub fn insert(&mut self, id: u64, name: &str) -> Result<(), String> {
        if id == 0 || name.trim().is_empty() || name.contains('\0') {
            return Err(format!(
                "model state ({id}, {name:?}): expected a non-zero id and valid name"
            ));
        }
        if self.members.iter().any(|m| m.id == id || m.name == name) {
            return Err(format!("model state {name:?}: duplicate id or name"));
        }
        self.members.push(GuiModelStateMember {
            id,
            name: name.to_owned(),
            primary: false,
        });
        Ok(())
    }

    /// Returns any explicit suppression override for `feature_id` under `member_id`.
    pub fn suppression_override(
        &self,
        member_id: u64,
        feature_id: u64,
    ) -> Result<Option<bool>, String> {
        if !self.members.iter().any(|m| m.id == member_id) {
            return Err(format!("model state {member_id}: unknown member"));
        }
        Ok(self
            .suppression_overrides
            .get(&(member_id, feature_id))
            .copied())
    }

    /// Returns the effective suppression state for `feature_id` under `member_id`.
    pub fn suppressed_for(
        &self,
        member_id: u64,
        feature_id: u64,
        authored: bool,
    ) -> Result<bool, String> {
        Ok(self
            .suppression_override(member_id, feature_id)?
            .unwrap_or(authored))
    }

    /// Records or clears a suppression override for `feature_id` under `member_id`.
    pub fn set_suppressed_for(
        &mut self,
        member_id: u64,
        feature_id: u64,
        authored: bool,
        suppressed: bool,
    ) -> Result<(), String> {
        if !self.members.iter().any(|m| m.id == member_id) {
            return Err(format!("model state {member_id}: unknown member"));
        }
        if suppressed == authored {
            self.suppression_overrides.remove(&(member_id, feature_id));
        } else {
            self.suppression_overrides
                .insert((member_id, feature_id), suppressed);
        }
        Ok(())
    }
}
