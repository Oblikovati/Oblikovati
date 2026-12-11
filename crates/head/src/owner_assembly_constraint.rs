// SPDX-License-Identifier: GPL-2.0-only
//! DesktopOwner state machine for Place Constraint / Edit Constraint, Drive, Modify, Conflict, and Recover.
use oblikovati_gui::{
    GuiAssemblyConstraintMode, GuiConflictKind, GuiConstraintDialogSnapshot, GuiRecoverStage,
    GuiRecoverTreatment,
};
use oblikovati_model::assembly::{AssemblyRelationshipKind, AssemblyRelationshipRecipe};
use oblikovati_model::assembly_constraint::{
    AssemblyConstraintRef, AssemblyConstraintTab, AssemblyConstraintUnit, AssemblyDriveSettings,
    AssemblyRelationshipLimits, AssemblyWorkPlane, LimitViolationField, constraint_unit,
    format_constraint_value, is_reference_accepted, parse_constraint_expression,
    validate_limits_with_focus,
};
use std::collections::BTreeMap;

#[derive(Clone, Debug)]
pub(super) struct ActiveConstraintDraft {
    pub(super) mode: GuiAssemblyConstraintMode,
    pub(super) tab: AssemblyConstraintTab,
    pub(super) type_index: u8,
    pub(super) solution: u8,
    pub(super) active_selector: u8,
    pub(super) multiselect: bool,
    pub(super) first_ref: Option<AssemblyConstraintRef>,
    pub(super) second_refs: Vec<AssemblyConstraintRef>,
    pub(super) third_ref: Option<AssemblyConstraintRef>,
    pub(super) value_text: String,
    pub(super) value_invalid: bool,
    pub(super) name_text: String,
    pub(super) suppress: bool,
    pub(super) preview: bool,
    pub(super) use_resting: bool,
    pub(super) max_enabled: bool,
    pub(super) max_text: String,
    pub(super) max_invalid: bool,
    pub(super) min_enabled: bool,
    pub(super) min_text: String,
    pub(super) min_invalid: bool,
    pub(super) last_edited_limit: Option<LimitViolationField>,
    pub(super) warning: Option<String>,
    pub(super) warning_focus: Option<LimitViolationField>,
    pub(super) initial_suppressed: bool,
}

#[derive(Clone, Debug)]
pub(super) struct ActiveDriveDraft {
    pub(super) relationship_id: u64,
    pub(super) relationship_name: String,
    pub(super) kind: AssemblyRelationshipKind,
    pub(super) unit: AssemblyConstraintUnit,
    pub(super) settings: AssemblyDriveSettings,
    pub(super) start_text: String,
    pub(super) end_text: String,
    pub(super) pause_delay_text: String,
    pub(super) initial_value: f64,
    pub(super) position: f64,
    pub(super) expanded: bool,
    pub(super) has_limits: bool,
    pub(super) warning: Option<String>,
}

#[derive(Clone, Debug)]
pub(super) struct ActiveModifyDraft {
    pub(super) relationship_id: u64,
    pub(super) unit: AssemblyConstraintUnit,
    pub(super) value_text: String,
    pub(super) invalid: bool,
    pub(super) warning: Option<String>,
}

#[derive(Clone, Debug)]
pub(super) struct ActiveConflictDraft {
    pub(super) kind: GuiConflictKind,
    pub(super) message: String,
    pub(super) unsuppress_id: Option<u64>,
    pub(super) pending_recipes: Vec<AssemblyRelationshipRecipe>,
}

#[derive(Clone, Debug)]
pub(super) struct ActiveRecoverDraft {
    pub(super) relationship_id: u64,
    pub(super) relationship_name: String,
    pub(super) occurrences: Vec<String>,
    pub(super) stage: GuiRecoverStage,
    pub(super) problem_highlighted: bool,
    pub(super) treatment: GuiRecoverTreatment,
}

#[derive(Default)]
pub(in crate::owner) struct AssemblyConstraintOwnerState {
    pub(super) document: Option<u64>,
    pub(super) session_expanded: bool,
    pub(super) next_relationship_id: u64,
    pub(super) dialog: Option<ActiveConstraintDraft>,
    pub(super) drive: Option<ActiveDriveDraft>,
    pub(super) modify: Option<ActiveModifyDraft>,
    pub(super) conflict: Option<ActiveConflictDraft>,
    pub(super) recover: Option<ActiveRecoverDraft>,
    pub(super) work_planes: Vec<AssemblyWorkPlane>,
    pub(super) drive_history: BTreeMap<u64, AssemblyDriveSettings>,
    pub(super) expanded_occurrences: Vec<String>,
    pub(super) selected_relationship: Option<(u64, Option<String>)>,
    pub(super) preview_transforms: BTreeMap<String, [f64; 16]>,
}

impl ActiveConstraintDraft {
    pub(super) fn new_place() -> Self {
        Self {
            mode: GuiAssemblyConstraintMode::Place,
            tab: AssemblyConstraintTab::Assembly,
            type_index: 0,
            solution: 0,
            active_selector: 0,
            multiselect: false,
            first_ref: None,
            second_refs: Vec::new(),
            third_ref: None,
            value_text: "0.000 mm".into(),
            value_invalid: false,
            name_text: String::new(),
            suppress: false,
            preview: true,
            use_resting: false,
            max_enabled: false,
            max_text: "0.000 mm".into(),
            max_invalid: false,
            min_enabled: false,
            min_text: "0.000 mm".into(),
            min_invalid: false,
            last_edited_limit: None,
            warning: None,
            warning_focus: None,
            initial_suppressed: false,
        }
    }

    pub(super) fn from_recipe(recipe: &AssemblyRelationshipRecipe) -> Self {
        let (tab, type_index) = recipe.kind.dialog_tab_and_type();
        let unit = constraint_unit(tab, type_index);
        let value_text = format_constraint_value(recipe.offset, unit);
        let max_text = format_constraint_value(recipe.limits.max_value, unit);
        let min_text = format_constraint_value(recipe.limits.min_value, unit);
        let first_ref = recipe.references.first().cloned();
        let second_refs = recipe.references.get(1).cloned().into_iter().collect();
        let third_ref = recipe.references.get(2).cloned();
        let solution = if recipe.kind == AssemblyRelationshipKind::Flush {
            1
        } else {
            recipe.solution
        };
        Self {
            mode: GuiAssemblyConstraintMode::Edit(recipe.id),
            tab,
            type_index,
            solution,
            active_selector: 0,
            multiselect: false,
            first_ref,
            second_refs,
            third_ref,
            value_text,
            value_invalid: false,
            name_text: recipe.name.clone(),
            suppress: recipe.suppressed,
            preview: true,
            use_resting: recipe.limits.use_resting,
            max_enabled: recipe.limits.max_enabled,
            max_text,
            max_invalid: false,
            min_enabled: recipe.limits.min_enabled,
            min_text,
            min_invalid: false,
            last_edited_limit: None,
            warning: None,
            warning_focus: None,
            initial_suppressed: recipe.suppressed,
        }
    }

    pub(super) fn unit(&self) -> AssemblyConstraintUnit {
        constraint_unit(self.tab, self.type_index)
    }

    pub(super) fn needs_third(&self) -> bool {
        (self.tab == AssemblyConstraintTab::Assembly && self.type_index == 4)
            || (self.tab == AssemblyConstraintTab::Assembly
                && self.type_index == 1
                && self.solution == 2)
    }

    pub(super) fn selections_complete(&self) -> bool {
        self.first_ref.is_some()
            && !self.second_refs.is_empty()
            && (!self.needs_third() || self.third_ref.is_some())
    }

    pub(super) fn status_prompt(&self) -> String {
        if self.multiselect && self.active_selector == 1 && !self.second_refs.is_empty() {
            return "Select more geometry (Ctrl- or Shift-click to deselect)".into();
        }
        match self.active_selector {
            0 => "Select first geometry to constrain".into(),
            1 => "Select second geometry to constrain".into(),
            2 if self.tab == AssemblyConstraintTab::Assembly && self.type_index == 4 => {
                "Select symmetry plane".into()
            }
            2 => "Select reference vector".into(),
            _ => "Select geometry to constrain".into(),
        }
    }

    pub(super) fn relationship_kind(&self) -> AssemblyRelationshipKind {
        match (self.tab, self.type_index) {
            (AssemblyConstraintTab::Assembly, 0) => {
                if self.solution == 1 {
                    AssemblyRelationshipKind::Flush
                } else {
                    AssemblyRelationshipKind::Mate
                }
            }
            (AssemblyConstraintTab::Assembly, 1) => AssemblyRelationshipKind::Angle,
            (AssemblyConstraintTab::Assembly, 2) => AssemblyRelationshipKind::Tangent,
            (AssemblyConstraintTab::Assembly, 3) => AssemblyRelationshipKind::Insert,
            (AssemblyConstraintTab::Assembly, 4) => AssemblyRelationshipKind::Symmetry,
            (AssemblyConstraintTab::Motion, 0) => AssemblyRelationshipKind::Rotation,
            (AssemblyConstraintTab::Motion, 1) => AssemblyRelationshipKind::RotationTranslation,
            (AssemblyConstraintTab::Transitional, _) => AssemblyRelationshipKind::Transitional,
            _ => AssemblyRelationshipKind::Flush,
        }
    }

    pub(super) fn reset_for_type(&mut self, tab: AssemblyConstraintTab, type_index: u8) {
        self.tab = tab;
        self.type_index = type_index;
        self.solution = 0;
        self.active_selector = 0;
        self.first_ref = None;
        self.second_refs.clear();
        self.third_ref = None;
        self.value_invalid = false;
        self.max_invalid = false;
        self.min_invalid = false;
        self.warning = None;
        let unit = self.unit();
        let default_val = match (tab, type_index) {
            (AssemblyConstraintTab::Motion, 0 | 1) => 1.0,
            _ => 0.0,
        };
        self.value_text = format_constraint_value(default_val, unit);
        self.max_text = format_constraint_value(0.0, unit);
        self.min_text = format_constraint_value(0.0, unit);
    }

    pub(super) fn refresh_resting_validity(&mut self) {
        self.value_invalid = false;
        if !self.use_resting {
            return;
        }
        let unit = self.unit();
        let Ok(val) = parse_constraint_expression(&self.value_text, unit) else {
            self.value_invalid = true;
            return;
        };
        let min_v = parse_constraint_expression(&self.min_text, unit).unwrap_or(0.0);
        let max_v = parse_constraint_expression(&self.max_text, unit).unwrap_or(0.0);
        if (self.min_enabled && val < min_v) || (self.max_enabled && val > max_v) {
            self.value_invalid = true;
        }
    }

    pub(super) fn to_snapshot(&self, expanded: bool) -> GuiConstraintDialogSnapshot {
        let complete = self.selections_complete();
        let unit = self.unit();
        let angle_preview_label = (self.tab == AssemblyConstraintTab::Assembly
            && self.type_index == 1
            && complete
            && self.preview
            && !self.suppress)
            .then(|| self.value_text.clone());
        GuiConstraintDialogSnapshot {
            mode: self.mode,
            tab: crate::runtime::gui_dto_bridge::constraint_tab_to_gui(self.tab),
            type_index: self.type_index,
            solution: self.solution,
            active_selector: self.active_selector,
            multiselect: self.multiselect,
            first_ref: self
                .first_ref
                .clone()
                .map(crate::runtime::gui_dto_bridge::constraint_ref_to_gui),
            second_refs: self
                .second_refs
                .iter()
                .cloned()
                .map(crate::runtime::gui_dto_bridge::constraint_ref_to_gui)
                .collect(),
            third_ref: self
                .third_ref
                .clone()
                .map(crate::runtime::gui_dto_bridge::constraint_ref_to_gui),
            value_text: self.value_text.clone(),
            value_invalid: self.value_invalid,
            name_text: self.name_text.clone(),
            suppress: self.suppress,
            preview: self.preview,
            expanded,
            use_resting: self.use_resting,
            max_enabled: self.max_enabled,
            max_text: self.max_text.clone(),
            max_invalid: self.max_invalid,
            min_enabled: self.min_enabled,
            min_text: self.min_text.clone(),
            min_invalid: self.min_invalid,
            ok_enabled: complete,
            apply_enabled: complete && matches!(self.mode, GuiAssemblyConstraintMode::Place),
            status_prompt: self.status_prompt(),
            unit: crate::runtime::gui_dto_bridge::constraint_unit_to_gui(unit),
            preview_active: complete && self.preview && !self.suppress,
            translucent_preview: self.multiselect && self.second_refs.len() >= 2,
            angle_preview_label,
            warning: self.warning.clone(),
            warning_focus: self
                .warning_focus
                .map(crate::runtime::gui_dto_bridge::limit_violation_to_gui),
        }
    }

    pub(super) fn validate_and_parse(
        &mut self,
    ) -> Result<(f64, AssemblyRelationshipLimits), String> {
        let unit = self.unit();
        let value = if unit == AssemblyConstraintUnit::None {
            0.0
        } else {
            parse_constraint_expression(&self.value_text, unit).map_err(|_| {
                self.value_invalid = true;
                self.warning = Some("The expression cannot be evaluated.".into());
                self.warning_focus = Some(LimitViolationField::Value);
                "invalid value".to_owned()
            })?
        };
        let limits_active = match (self.tab, self.type_index) {
            (AssemblyConstraintTab::Assembly, 0 | 2 | 3) => true,
            (AssemblyConstraintTab::Assembly, 1) => self.solution != 0,
            _ => false,
        };
        let mut limits = AssemblyRelationshipLimits::default();
        if limits_active {
            let max_value = parse_constraint_expression(&self.max_text, unit).unwrap_or(0.0);
            let min_value = parse_constraint_expression(&self.min_text, unit).unwrap_or(0.0);
            limits = AssemblyRelationshipLimits {
                use_resting: self.use_resting,
                max_enabled: self.max_enabled,
                max_value,
                min_enabled: self.min_enabled,
                min_value,
            };
            if let Err(field) = validate_limits_with_focus(value, &limits, self.last_edited_limit) {
                self.value_invalid = field == LimitViolationField::Value;
                self.min_invalid = field == LimitViolationField::Minimum;
                self.max_invalid = field == LimitViolationField::Maximum;
                self.warning = Some("The expression evaluates outside the expected range.".into());
                self.warning_focus = Some(field);
                return Err("out of range".into());
            }
        }
        self.value_invalid = false;
        self.min_invalid = false;
        self.max_invalid = false;
        self.warning = None;
        self.warning_focus = None;
        Ok((value, limits))
    }

    pub(super) fn pick_reference(&mut self, candidate: AssemblyConstraintRef) -> bool {
        let suppressed_edit =
            matches!(self.mode, GuiAssemblyConstraintMode::Edit(_)) && self.initial_suppressed;
        if !is_reference_accepted(
            self.tab,
            self.type_index,
            self.solution,
            self.active_selector,
            self.first_ref.as_ref(),
            &candidate,
            suppressed_edit,
        ) {
            return false;
        }
        match self.active_selector {
            0 => {
                self.first_ref = Some(candidate);
                self.active_selector = 1;
            }
            1 => {
                if self.multiselect {
                    self.second_refs.push(candidate);
                } else {
                    self.second_refs = vec![candidate];
                    if self.needs_third() {
                        self.active_selector = 2;
                    }
                }
            }
            2 => {
                self.third_ref = Some(candidate);
            }
            _ => return false,
        }
        true
    }
}
