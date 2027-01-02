// SPDX-License-Identifier: GPL-2.0-only
//! Modify: a new value for a constraint or a new position for a joint without its whole window.
//! Drive uses the same values.

use super::{
    definition::{saved_draft, saved_limits, value_text},
    manipulator::{JointFrame, Manipulator},
};
use crate::runtime::DesktopRuntime;
use oblikovati_foundation::DocumentId;
use oblikovati_gui::{GuiConstraintKind, GuiJointKind, GuiModifyField, GuiModifyWindow};
use oblikovati_workspace::{
    DocumentFiles, RelationshipChange, RelationshipKey, RelationshipRecord,
};

/// One value of a relationship that moves its components.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Parameter {
    pub(super) caption: &'static str,
    pub(super) unit: &'static str,
    /// The place in the change of a joint: the gap, the slide, the turn.
    slot: usize,
    pub(super) value: f64,
    pub(super) limits: [Option<f64>; 2],
}

impl Parameter {
    /// The slide or the turn of a joint.
    pub(super) const fn is_motion(&self) -> bool {
        self.slot > 0
    }

    /// The user can give the end of a motion before its start, thus the smaller limit is not
    /// always the first one.
    pub(super) fn permits(&self, value: f64) -> bool {
        let [first, last] = self.limits;
        match (first, last) {
            (Some(first), Some(last)) => (first.min(last)..=first.max(last)).contains(&value),
            _ => first.is_none_or(|low| value >= low) && last.is_none_or(|high| value <= high),
        }
    }

    /// A motion between two limits stays there. With only one limit the user can go past it, and
    /// the joint keeps that limit (#4378).
    fn refuses(&self, value: f64) -> bool {
        let is_closed = self.limits.iter().all(Option::is_some);
        self.is_motion() && is_closed && !self.permits(value)
    }

    fn expected_range(&self, text: &str) -> String {
        let shown = |limit: Option<f64>| limit.map(|limit| value_text(limit, self.unit));
        let [first, last] = self
            .limits
            .map(|limit| shown(limit).unwrap_or("free".into()));
        let caption = self.caption;
        format!("{caption}: expected a position between {first} and {last}, got {text:?}")
    }
}

/// The gap first, then the turn and the slide that the joint has.
pub(super) fn parameters(record: &RelationshipRecord) -> Vec<Parameter> {
    let Ok(draft) = saved_draft(record) else {
        return Vec::new();
    };
    let Some((caption, unit, _)) = draft.kind.value() else {
        return Vec::new();
    };
    match record {
        RelationshipRecord::Constraint { info, .. } => {
            vec![constraint_parameter(caption, unit, info)]
        }
        RelationshipRecord::Joint { info, .. } => joint_parameters(draft.kind, caption, unit, info),
    }
}

fn joint_parameters(
    kind: GuiConstraintKind,
    caption: &'static str,
    unit: &'static str,
    info: &oblikovati_api::wire::JointInfo,
) -> Vec<Parameter> {
    let has_gap = kind != GuiConstraintKind::Joint(GuiJointKind::Ball);
    let gap = has_gap.then_some(motion_param(caption, unit, 0, info.gap, [None; 2]));
    gap.into_iter().chain(motions(kind, info)).collect()
}

fn constraint_parameter(
    caption: &'static str,
    unit: &'static str,
    info: &oblikovati_api::wire::AssemblyConstraintInfo,
) -> Parameter {
    let limits = info.limits.as_deref().cloned().unwrap_or_default();
    let bounds = [
        limits.has_min.then_some(limits.min),
        limits.has_max.then_some(limits.max),
    ];
    Parameter {
        caption,
        unit,
        slot: 0,
        value: info.value,
        limits: bounds,
    }
}

fn motions(
    kind: GuiConstraintKind,
    info: &oblikovati_api::wire::JointInfo,
) -> impl Iterator<Item = Parameter> {
    let (turns, slides) = match kind {
        GuiConstraintKind::Joint(kind) => kind.motions(),
        _ => (false, false),
    };
    let [turn_lim, slide_lim] = saved_limits(info);
    let turn = motion_param("Angular", "deg", 2, info.angular_position, turn_lim);
    let slide = motion_param("Linear", "mm", 1, info.linear_position, slide_lim);
    [turns.then_some(turn), slides.then_some(slide)]
        .into_iter()
        .flatten()
}

const fn motion_param(
    caption: &'static str,
    unit: &'static str,
    slot: usize,
    value: f64,
    limits: [Option<f64>; 2],
) -> Parameter {
    Parameter {
        caption,
        unit,
        slot,
        value,
        limits,
    }
}

pub(super) fn has_motion(record: &RelationshipRecord) -> bool {
    !parameters(record).is_empty()
}

/// The parameters that Drive can play: the value of a constraint, or the motions of a joint.
pub(super) fn drivable(record: &RelationshipRecord) -> Vec<Parameter> {
    let is_joint = matches!(record, RelationshipRecord::Joint { .. });
    let mut found = parameters(record);
    found.retain(|own| !is_joint || own.is_motion());
    found
}

pub(super) fn can_drive(record: &RelationshipRecord) -> bool {
    !drivable(record).is_empty()
}

/// The change that gives `values` to the parameters.
pub(super) fn change(key: RelationshipKey, values: &[(Parameter, f64)]) -> RelationshipChange {
    if let (RelationshipKey::Constraint(_), [(_, value)]) = (key, values) {
        return RelationshipChange::Value(key, *value);
    }
    let mut motion = [None; 3];
    for (parameter, value) in values {
        motion[parameter.slot] = Some(*value);
    }
    RelationshipChange::Move(key, motion)
}

/// The open Modify window.
#[derive(Clone, Debug)]
pub(in crate::runtime) struct Modify {
    pub(super) assembly: DocumentId,
    key: RelationshipKey,
    name: String,
    fields: Vec<(Parameter, String)>,
    change: Option<RelationshipChange>,
    refusal: String,
    wrong: Option<usize>,
    pub(super) manipulator: Manipulator,
    /// The last accepted manipulator before the user cleared a field to type a new value.
    rollback: Option<(usize, Manipulator)>,
}

impl Modify {
    fn open(
        assembly: DocumentId,
        key: RelationshipKey,
        name: String,
        fields: Vec<(Parameter, String)>,
    ) -> Self {
        Self {
            assembly,
            key,
            name,
            fields,
            change: None,
            refusal: String::new(),
            wrong: None,
            manipulator: Manipulator::default(),
            rollback: None,
        }
    }

    fn restore_manipulator(&mut self) {
        if let Some((_, saved)) = &self.rollback {
            self.manipulator = saved.clone();
        }
    }

    /// The view shows the last values that the joint can have; `values` has only the changed ones.
    fn show_values(&mut self, values: &[(Parameter, f64)], frame: Option<JointFrame>) {
        let new = |own: &Parameter| {
            let changed = values.iter().find(|(other, _)| other.slot == own.slot);
            changed.map_or(own.value, |(_, value)| *value)
        };
        let motion = |unit: &str| {
            let mut fields = self.fields.iter().map(|(own, _)| own);
            let own = fields.find(|own| own.is_motion() && own.unit == unit);
            own.map(new)
        };
        let (turn, slide) = (motion("deg"), motion("mm"));
        self.manipulator = Manipulator {
            frame,
            motions: (turn.is_some(), slide.is_some()),
            turn,
            slide,
            ..Manipulator::default()
        };
    }

    pub(super) fn shown(&self) -> GuiModifyWindow {
        let is_joint = matches!(self.key, RelationshipKey::Joint(_));
        let fields = self.fields.iter().enumerate();
        let fields = fields.map(|(index, (parameter, text))| GuiModifyField {
            caption: match is_joint {
                true => parameter.caption.into(),
                false => "Dimension".into(),
            },
            text: text.clone(),
            is_wrong: self.wrong == Some(index),
        });
        GuiModifyWindow {
            name: self.name.clone(),
            is_joint,
            fields: fields.collect(),
            can_accept: self.change.is_some(),
            refusal: self.refusal.clone(),
        }
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn open_modify(&mut self, key: RelationshipKey) -> Result<(), String> {
        let record = self.relationship_record(key)?;
        let assembly = self
            .workspace
            .active_document_id()
            .ok_or("Modify: expected an open assembly, got none")?;
        let fields = parameters(&record)
            .into_iter()
            .map(|own| (own, value_text(own.value, own.unit)))
            .collect();
        (self.frame.relationship, self.frame.motion.drive) = (None, None);
        self.frame.motion.modify = Some(Modify::open(
            assembly,
            key,
            saved_draft(&record)?.name,
            fields,
        ));
        self.solve_modify();
        Ok(())
    }

    pub(super) fn change_modify_field(&mut self, index: usize, text: &str) {
        if let Some(window) = self.frame.motion.modify.as_mut() {
            if window.rollback.as_ref().is_some_and(|(at, _)| *at != index) {
                window.rollback = None;
            }
            if text.trim().is_empty() && window.change.is_some() {
                window.rollback = Some((index, window.manipulator.clone()));
            }
            if let Some(field) = window.fields.get_mut(index) {
                text.clone_into(&mut field.1);
            }
        }
        self.solve_modify();
    }

    fn solve_modify(&mut self) {
        let Some(mut window) = self.frame.motion.modify.take() else {
            return;
        };
        (window.change, window.wrong) = (None, None);
        window.refusal.clear();
        self.evaluate_modify_window(&mut window);
        self.frame.motion.modify = Some(window);
    }

    fn evaluate_modify_window(&mut self, window: &mut Modify) {
        let values = match self.modified_values(window) {
            Ok(values) => values,
            Err((index, reason)) => {
                (window.wrong, window.refusal) = (Some(index), reason);
                return window.restore_manipulator();
            }
        };
        match self.try_motion(window.assembly, change(window.key, &values), false) {
            Ok(solved) => {
                window.change = Some(solved.change);
                window.show_values(&values, solved.frame);
            }
            Err(reason) => {
                window.refusal = reason;
                window.restore_manipulator();
            }
        }
    }

    /// Only the changed values, because an unused motion of a joint has no position. The solver
    /// gets the present value when nothing is different.
    fn modified_values(&self, window: &Modify) -> Result<Vec<(Parameter, f64)>, (usize, String)> {
        let mut values = Vec::new();
        for (index, (own, text)) in window.fields.iter().enumerate() {
            if let Some(val) = self.read_modify_field(window.assembly, index, own, text)? {
                values.push((*own, val));
            }
        }
        if values.is_empty() {
            values.extend(window.fields.first().map(|(own, _)| (*own, own.value)));
        }
        Ok(values)
    }

    fn read_modify_field(
        &self,
        assembly: DocumentId,
        index: usize,
        own: &Parameter,
        text: &str,
    ) -> Result<Option<f64>, (usize, String)> {
        let is_same = text == value_text(own.value, own.unit);
        let read = self.workspace.assembly_quantity(assembly, text, own.unit);
        let value =
            read.map_err(|c| (index, format!("The expression cannot be evaluated: {c}")))?;
        if !is_same && own.refuses(value) {
            return Err((index, own.expected_range(text)));
        }
        Ok((!is_same).then_some(value))
    }

    fn is_protected_rotational(&self, key: RelationshipKey) -> bool {
        matches!(
            self.relationship_record(key),
            Ok(RelationshipRecord::Joint { info, .. })
                if info.protected && info.type_ == "rotational"
        )
    }

    pub(super) fn accept_modify(&mut self) -> Result<(), String> {
        let Some(window) = &self.frame.motion.modify else {
            return Ok(());
        };
        let Some(change) = window.change.clone() else {
            return Err(format!("Modify {}: {}", window.name, window.refusal));
        };
        let (assembly, key) = (window.assembly, window.key);
        if self.is_protected_rotational(key) {
            let _ = self.close_motion_window();
            self.open_conflict_warning(assembly, change, None);
            return Ok(());
        }
        self.change_relationship("Modify", &change)?;
        let _ = self.close_motion_window();
        Ok(())
    }
}
