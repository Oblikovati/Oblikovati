// SPDX-License-Identifier: GPL-2.0-only
//! Drive and in-place Modify mini-toolbar operations for Assembly Joints.
use super::{ActiveJointConflictDraft, ActiveJointDriveDraft, ActiveJointModifyDraft};
use oblikovati_gui::{GuiAssemblyJointAction, GuiJointConflictKind};
use oblikovati_model::assembly_constraint::{
    AssemblyConstraintUnit, DriveIncrementMode, DriveRepetitionMode,
};
use oblikovati_model::assembly_joint::{
    AssemblyJointType, JointDriveParameter, format_joint_deg, format_joint_mm,
    parse_joint_expression,
};

impl_desktop_owner! {
    pub(super) fn dispatch_joint_drive_or_modify(
        &mut self,
        document: u64,
        action: GuiAssemblyJointAction,
    ) -> Result<bool, String> {
        match action {
            GuiAssemblyJointAction::OpenDrive(id) => self.open_joint_drive(document, id),
            GuiAssemblyJointAction::DriveSelectParameter(param) => self.drive_select_parameter(
                document,
                crate::runtime::gui_dto_bridge::joint_drive_param_from_gui(param),
            ),
            GuiAssemblyJointAction::DriveSetStart(text) => self.drive_set_start(text),
            GuiAssemblyJointAction::DriveSetEnd(text) => self.drive_set_end(text),
            GuiAssemblyJointAction::DriveSetExpanded(expanded) => {
                if let Some(d) = self.create_features.assembly_joint.drive.as_mut() {
                    d.expanded = expanded;
                }
                Ok(false)
            }
            GuiAssemblyJointAction::DriveSetIncrementMode(mode) => {
                if let Some(d) = self.create_features.assembly_joint.drive.as_mut() {
                    d.increment_mode =
                        crate::runtime::gui_dto_bridge::drive_increment_from_gui(mode);
                }
                Ok(false)
            }
            GuiAssemblyJointAction::DriveSetRepetitionMode(mode) => {
                if let Some(d) = self.create_features.assembly_joint.drive.as_mut() {
                    d.repetition_mode =
                        crate::runtime::gui_dto_bridge::drive_repetition_from_gui(mode);
                }
                Ok(false)
            }
            GuiAssemblyJointAction::DrivePlayForward => self.drive_play(document, true),
            GuiAssemblyJointAction::DrivePlayBackward => self.drive_play(document, false),
            GuiAssemblyJointAction::DriveAccept => self.joint_drive_accept(document),
            GuiAssemblyJointAction::DriveCancel => {
                self.restore_joint_preview_transforms(document)?;
                self.create_features.assembly_joint.drive = None;
                self.set_ready_notice();
                Ok(false)
            }
            GuiAssemblyJointAction::OpenModify(id) => self.open_joint_modify(document, id),
            GuiAssemblyJointAction::ModifySetGap(text) => self.modify_set_gap(document, text),
            GuiAssemblyJointAction::ModifySetAngular(text) => {
                self.modify_set_angular(document, text)
            }
            GuiAssemblyJointAction::ModifySetLinear(text) => self.modify_set_linear(document, text),
            GuiAssemblyJointAction::ModifySetOptionsOpen(open) => {
                if let Some(m) = self.create_features.assembly_joint.modify.as_mut() {
                    m.options_menu_open = open;
                }
                Ok(false)
            }
            GuiAssemblyJointAction::ModifyAccept => self.joint_modify_accept(document),
            GuiAssemblyJointAction::ModifyCancel => {
                self.restore_joint_preview_transforms(document)?;
                self.create_features.assembly_joint.modify = None;
                self.set_ready_notice();
                Ok(false)
            }
            _ => Ok(false),
        }
    }

    fn open_joint_drive(&mut self, document: u64, id: u64) -> Result<bool, String> {
        let Some(recipe) = self.find_joint_recipe(document, id)? else {
            return Ok(false);
        };
        let jt = AssemblyJointType::from_kind(recipe.kind).unwrap_or(AssemblyJointType::Rigid);
        if !jt.supports_drive() {
            return Ok(false);
        }
        let available = match jt {
            AssemblyJointType::Rotational => vec![JointDriveParameter::Angular],
            AssemblyJointType::Slider => vec![JointDriveParameter::Linear],
            AssemblyJointType::Cylindrical => {
                vec![JointDriveParameter::Angular, JointDriveParameter::Linear]
            }
            _ => return Ok(false),
        };
        let param = available[0];
        self.backup_joint_preview_transforms(document)?;
        let draft = self.build_drive_draft(&recipe, jt, available, param);
        self.create_features.assembly_joint.drive = Some(draft);
        Ok(false)
    }

    fn build_drive_draft(
        &self,
        recipe: &oblikovati_model::assembly::AssemblyRelationshipRecipe,
        joint_type: AssemblyJointType,
        available_parameters: Vec<JointDriveParameter>,
        param: JointDriveParameter,
    ) -> ActiveJointDriveDraft {
        let lim = recipe
            .joint
            .as_ref()
            .map(|j| j.limits.clone())
            .unwrap_or_default();
        let mem = self
            .create_features
            .assembly_joint
            .drive_memory
            .get(&recipe.id);
        let (start, end, current) = match param {
            JointDriveParameter::Angular => {
                let curr = lim.angular_current_deg;
                let s = mem.and_then(|m| m.angular_start_deg).unwrap_or(curr);
                let e = mem.and_then(|m| m.angular_end_deg).unwrap_or_else(|| {
                    if lim.angular_end_enabled && (lim.angular_end_deg - s).abs() > 1e-6 {
                        lim.angular_end_deg
                    } else {
                        s + 10.0
                    }
                });
                (s, e, curr)
            }
            JointDriveParameter::Linear => {
                let curr = lim.linear_current_mm;
                let s = mem.and_then(|m| m.linear_start_mm).unwrap_or(curr);
                let e = mem.and_then(|m| m.linear_end_mm).unwrap_or_else(|| {
                    if lim.linear_end_enabled
                        && (curr.abs() > 1e-6 || lim.linear_end_mm < curr - 1e-6)
                    {
                        lim.linear_end_mm
                    } else {
                        s + 10.0
                    }
                });
                (s, e, curr)
            }
        };
        let fmt = |v: f64| match param {
            JointDriveParameter::Angular => format_joint_deg(v),
            JointDriveParameter::Linear => format_joint_mm(v),
        };
        ActiveJointDriveDraft {
            relationship_id: recipe.id,
            relationship_name: recipe.name.clone(),
            joint_type,
            available_parameters,
            selected_parameter: param,
            start_value: start,
            end_value: end,
            start_text: fmt(start),
            end_text: fmt(end),
            position_value: current,
            pause_delay_text: "0.000 s".into(),
            minimize_during_recording: true,
            expanded: false,
            drive_adaptivity: false,
            collision_detection: false,
            increment_mode: DriveIncrementMode::AmountOfValue,
            increment_value_text: fmt(1.0),
            increment_steps_text: "10".into(),
            repetition_mode: DriveRepetitionMode::StartEnd,
            repetition_value_text: "1".into(),
            avi_rate_text: "10".into(),
        }
    }

    fn drive_select_parameter(
        &mut self,
        document: u64,
        param: JointDriveParameter,
    ) -> Result<bool, String> {
        let Some((id, jt, avail)) = self.create_features.assembly_joint.drive.as_ref().map(|d| {
            (
                d.relationship_id,
                d.joint_type,
                d.available_parameters.clone(),
            )
        }) else {
            return Ok(false);
        };
        let Some(recipe) = self.find_joint_recipe(document, id)? else {
            return Ok(false);
        };
        let draft = self.build_drive_draft(&recipe, jt, avail, param);
        self.create_features.assembly_joint.drive = Some(draft);
        Ok(false)
    }

    fn drive_set_start(&mut self, text: String) -> Result<bool, String> {
        let Some(d) = self.create_features.assembly_joint.drive.as_mut() else {
            return Ok(false);
        };
        d.start_text = text.clone();
        if let Ok(v) = parse_joint_expression(&text, d.selected_parameter.unit()) {
            d.start_value = v;
            let id = d.relationship_id;
            let param = d.selected_parameter;
            let mem = self
                .create_features
                .assembly_joint
                .drive_memory
                .entry(id)
                .or_default();
            match param {
                JointDriveParameter::Angular => mem.angular_start_deg = Some(v),
                JointDriveParameter::Linear => mem.linear_start_mm = Some(v),
            }
        }
        Ok(false)
    }

    fn drive_set_end(&mut self, text: String) -> Result<bool, String> {
        let Some(d) = self.create_features.assembly_joint.drive.as_mut() else {
            return Ok(false);
        };
        d.end_text = text.clone();
        if let Ok(v) = parse_joint_expression(&text, d.selected_parameter.unit()) {
            d.end_value = v;
            let id = d.relationship_id;
            let param = d.selected_parameter;
            let mem = self
                .create_features
                .assembly_joint
                .drive_memory
                .entry(id)
                .or_default();
            match param {
                JointDriveParameter::Angular => mem.angular_end_deg = Some(v),
                JointDriveParameter::Linear => mem.linear_end_mm = Some(v),
            }
        }
        Ok(false)
    }

    fn drive_play(&mut self, document: u64, forward: bool) -> Result<bool, String> {
        let (rel_id, param, target) = {
            let Some(d) = self.create_features.assembly_joint.drive.as_mut() else {
                return Ok(false);
            };
            let target = if forward {
                d.start_value.max(d.end_value)
            } else {
                d.start_value.min(d.end_value)
            };
            d.position_value = target;
            (d.relationship_id, d.selected_parameter, target)
        };
        if let Some(mut recipe) = self.find_joint_recipe(document, rel_id)? {
            let j = recipe.joint.get_or_insert_with(Default::default);
            match param {
                JointDriveParameter::Angular => j.limits.angular_current_deg = target,
                JointDriveParameter::Linear => j.limits.linear_current_mm = target,
            }
            self.preview_joint_recipe(document, &recipe)?;
        }
        Ok(false)
    }

    fn joint_drive_accept(&mut self, document: u64) -> Result<bool, String> {
        let Some(d) = self.create_features.assembly_joint.drive.take() else {
            return Ok(false);
        };
        self.restore_joint_preview_transforms(document)?;
        let pos = d.position_value;
        let param = d.selected_parameter;
        self.mutate_joint_recipe(document, d.relationship_id, "Drive Joint", |rel| {
            let j = rel.joint.get_or_insert_with(Default::default);
            match param {
                JointDriveParameter::Angular => {
                    if !j.limits.is_angular_within_limits(pos) {
                        j.limits.angular_start_enabled = false;
                        j.limits.angular_end_enabled = false;
                        j.limits.angular_start_deg = 0.0;
                        j.limits.angular_end_deg = 0.0;
                    }
                    j.limits.angular_current_deg = pos;
                }
                JointDriveParameter::Linear => {
                    j.limits.linear_current_mm = pos;
                }
            }
        })?;
        self.set_ready_notice();
        Ok(true)
    }

    fn open_joint_modify(&mut self, document: u64, id: u64) -> Result<bool, String> {
        let Some(recipe) = self.find_joint_recipe(document, id)? else {
            return Ok(false);
        };
        let jt = AssemblyJointType::from_kind(recipe.kind).unwrap_or(AssemblyJointType::Rigid);
        if !jt.supports_modify() {
            return Ok(false);
        }
        let lim = recipe
            .joint
            .as_ref()
            .map(|j| j.limits.clone())
            .unwrap_or_default();
        self.backup_joint_preview_transforms(document)?;
        self.create_features.assembly_joint.modify = Some(ActiveJointModifyDraft {
            relationship_id: id,
            joint_type: jt,
            gap_text: format_joint_mm(recipe.offset),
            gap_value: recipe.offset,
            gap_invalid: false,
            angular_text: format_joint_deg(lim.angular_current_deg),
            angular_value: lim.angular_current_deg,
            angular_invalid: false,
            linear_text: format_joint_mm(lim.linear_current_mm),
            linear_value: lim.linear_current_mm,
            linear_invalid: false,
            options_menu_open: false,
            pin_position: false,
            auto_fade: false,
            viewport_angular_annotation: Some(format_joint_deg(lim.angular_current_deg)),
            viewport_linear_annotation: Some(format_joint_mm(lim.linear_current_mm)),
            limits: lim,
        });
        Ok(false)
    }

    fn modify_set_gap(&mut self, document: u64, text: String) -> Result<bool, String> {
        let Some(m) = self.create_features.assembly_joint.modify.as_mut() else {
            return Ok(false);
        };
        m.gap_text = text.clone();
        match parse_joint_expression(&text, AssemblyConstraintUnit::Millimeters) {
            Ok(v) => {
                m.gap_value = v;
                m.gap_invalid = false;
                m.viewport_linear_annotation = Some(format_joint_mm(v));
                let id = m.relationship_id;
                self.preview_modify(document, id, Some(v), None, None)?;
            }
            Err(_) => m.gap_invalid = true,
        }
        Ok(false)
    }

    fn modify_set_angular(&mut self, document: u64, text: String) -> Result<bool, String> {
        let Some(m) = self.create_features.assembly_joint.modify.as_mut() else {
            return Ok(false);
        };
        m.angular_text = text.clone();
        match parse_joint_expression(&text, AssemblyConstraintUnit::Degrees) {
            Ok(v) if m.limits.is_angular_within_limits(v) => {
                m.angular_value = v;
                m.angular_invalid = false;
                m.viewport_angular_annotation = Some(format_joint_deg(v));
                let id = m.relationship_id;
                self.preview_modify(document, id, None, Some(v), None)?;
            }
            _ => m.angular_invalid = true,
        }
        Ok(false)
    }

    fn modify_set_linear(&mut self, document: u64, text: String) -> Result<bool, String> {
        let Some(m) = self.create_features.assembly_joint.modify.as_mut() else {
            return Ok(false);
        };
        m.linear_text = text.clone();
        match parse_joint_expression(&text, AssemblyConstraintUnit::Millimeters) {
            Ok(v) => {
                m.linear_value = v;
                m.linear_invalid = false;
                m.viewport_linear_annotation = Some(format_joint_mm(v));
                let id = m.relationship_id;
                self.preview_modify(document, id, None, None, Some(v))?;
            }
            Err(_) => m.linear_invalid = true,
        }
        Ok(false)
    }

    fn preview_modify(
        &mut self,
        document: u64,
        id: u64,
        gap: Option<f64>,
        ang: Option<f64>,
        lin: Option<f64>,
    ) -> Result<(), String> {
        if let Some(mut recipe) = self.find_joint_recipe(document, id)? {
            if let Some(g) = gap {
                recipe.offset = g;
            }
            let j = recipe.joint.get_or_insert_with(Default::default);
            if let Some(a) = ang {
                j.limits.angular_current_deg = a;
            }
            if let Some(l) = lin {
                j.limits.linear_current_mm = l;
            }
            self.preview_joint_recipe(document, &recipe)?;
        }
        Ok(())
    }

    fn joint_modify_accept(&mut self, document: u64) -> Result<bool, String> {
        let Some(m) = self.create_features.assembly_joint.modify.clone() else {
            return Ok(false);
        };
        if m.gap_invalid || m.angular_invalid || m.linear_invalid {
            return Ok(false);
        }
        let Some(recipe) = self.find_joint_recipe(document, m.relationship_id)? else {
            return Ok(false);
        };
        let is_protected_rotational_conflict = m.joint_type == AssemblyJointType::Rotational
            && recipe.joint.as_ref().is_some_and(|j| j.protected)
            && m.limits.angular_start_enabled
            && m.limits.angular_end_enabled;
        if is_protected_rotational_conflict {
            self.create_features.assembly_joint.conflict = Some(ActiveJointConflictDraft {
                kind: GuiJointConflictKind::PlaceOrEdit,
                message: "The assembly cannot be solved because the new relationship conflicts with existing assembly relationships.".into(),
                pending_recipe: None,
                close_after_commit: true,
                from_modify: true,
                target_id: Some(m.relationship_id),
            });
            return Ok(false);
        }
        self.create_features.assembly_joint.modify = None;
        self.restore_joint_preview_transforms(document)?;
        self.mutate_joint_recipe(document, m.relationship_id, "Modify Joint", |rel| {
            if matches!(
                m.joint_type,
                AssemblyJointType::Rigid | AssemblyJointType::Planar
            ) {
                rel.offset = m.gap_value;
            }
            let j = rel.joint.get_or_insert_with(Default::default);
            if matches!(
                m.joint_type,
                AssemblyJointType::Rotational | AssemblyJointType::Cylindrical
            ) {
                j.limits.angular_current_deg = m.angular_value;
            }
            if matches!(
                m.joint_type,
                AssemblyJointType::Slider | AssemblyJointType::Cylindrical
            ) {
                j.limits.linear_current_mm = m.linear_value;
            }
        })?;
        self.set_ready_notice();
        Ok(true)
    }
}
