// SPDX-License-Identifier: GPL-2.0-only
//! Drive: move the components of one relationship through a range. The assembly changes only when
//! the user accepts a position, thus Cancel has nothing to take back.

use super::{
    definition::{saved_draft, value_text},
    id_of,
    manipulator::JointFrame,
    modify::{Modify, Parameter, change, drivable},
};
use crate::runtime::DesktopRuntime;
use oblikovati_foundation::DocumentId;
use oblikovati_gui::{
    GuiCommandState, GuiDriveInputs, GuiDrivePlay, GuiDriveWindow, GuiFrameOutput, GuiMotionAction,
    GuiMotionWindow, GuiRelationshipId,
};
use oblikovati_workspace::{DocumentFiles, RelationshipChange, RelationshipKey};
use std::collections::{BTreeMap, VecDeque};

/// A longer drive is a wrong increment and not a wanted motion.
const MOST_STEPS: f64 = 10_000.0;
/// The time of one step; a drive without a pause is then still visible.
const STEP_SECONDS: f64 = 0.05;
const UNSOLVED_DRIVE: &str = "The assembly cannot solve at or near this point. \
    Check drive parameters and adaptivity settings.";

/// The open window that moves components, and the inputs of the earlier drives.
#[derive(Default)]
pub(in crate::runtime) struct Motion {
    pub(super) drive: Option<Drive>,
    pub(super) modify: Option<Modify>,
    inputs: BTreeMap<(DocumentId, GuiRelationshipId), EarlierInputs>,
}

/// The inputs of the last drive of one relationship, and the caption of its parameter. A joint
/// with a new type can have other motions, and then the inputs have the wrong unit.
struct EarlierInputs {
    caption: &'static str,
    inputs: GuiDriveInputs,
}

impl EarlierInputs {
    /// The inputs for the same motion; nothing when the relationship does not have it now.
    fn for_parameters(&self, found: &[Parameter]) -> Option<GuiDriveInputs> {
        let parameter = found.iter().position(|own| own.caption == self.caption)?;
        Some(GuiDriveInputs {
            parameter,
            ..self.inputs.clone()
        })
    }
}

impl Motion {
    /// No window is open; the next drive starts with the same inputs.
    pub(super) fn closed(self) -> Self {
        Self {
            inputs: self.inputs,
            ..Self::default()
        }
    }
}

#[derive(Default)]
struct DriveTiming {
    waited: f64,
    last_step: Option<std::time::Instant>,
    pause: f64,
}

/// The open Drive window.
pub(super) struct Drive {
    assembly: DocumentId,
    key: RelationshipKey,
    name: String,
    parameters: Vec<Parameter>,
    inputs: GuiDriveInputs,
    position: f64,
    /// The positions that the play still has to show.
    queue: VecDeque<f64>,
    timing: DriveTiming,
    /// A moved component is in another one at the shown position.
    collides: bool,
    change: Option<RelationshipChange>,
    refusal: String,
}

/// The range of a drive as numbers.
struct Range {
    start: f64,
    end: f64,
    step: f64,
    count: usize,
}

impl Range {
    /// The range, or what it must have.
    fn checked([start, end]: [f64; 2], step: f64, count: f64) -> Result<Self, &'static str> {
        let total = (end - start).abs() / step * count;
        if start == end || !(step > 0.0 && (1.0..=MOST_STEPS).contains(&count.max(total))) {
            return Err("expected a start, an end, an increment, and a count for 1 to 10000 steps");
        }
        Ok(Self {
            start,
            end,
            step,
            count: count.round().max(1.0) as usize,
        })
    }
}

impl Drive {
    /// A drive that did not move a component yet.
    fn at_rest(
        (assembly, key, name): (DocumentId, RelationshipKey, String),
        parameters: Vec<Parameter>,
        inputs: GuiDriveInputs,
    ) -> Self {
        Self {
            assembly,
            key,
            name,
            parameters,
            inputs,
            position: 0.0,
            queue: VecDeque::new(),
            timing: DriveTiming::default(),
            collides: false,
            change: None,
            refusal: String::new(),
        }
    }

    fn parameter(&self) -> Parameter {
        self.parameters[self.inputs.parameter.min(self.parameters.len() - 1)]
    }

    fn shown(&self) -> GuiDriveWindow {
        let names = self.parameters.iter().map(|own| own.caption.to_owned());
        GuiDriveWindow {
            name: self.name.clone(),
            is_joint: self.is_joint(),
            parameters: names.collect(),
            inputs: self.inputs.clone(),
            position: value_text(self.position, self.parameter().unit),
            is_playing: !self.queue.is_empty(),
            can_accept: self.change.is_some() && self.queue.is_empty() && self.is_permitted(),
            refusal: self.refusal.clone(),
        }
    }

    const fn is_joint(&self) -> bool {
        matches!(self.key, RelationshipKey::Joint(_))
    }

    fn is_permitted(&self) -> bool {
        let own = self.parameter();
        self.is_joint()
            || !(own.unit == "deg"
                && own.limits[0].is_some_and(|min| min > 0.0)
                && self.position.abs() < 1e-9)
    }

    /// A joint that stops past its limits loses them; a constraint cannot stop there.
    fn accepted_change(&self) -> Option<RelationshipChange> {
        let change = self.change.clone().filter(|_| self.is_permitted())?;
        Some(match change {
            RelationshipChange::Move(key, motion) => RelationshipChange::Drive(key, motion),
            other => other,
        })
    }

    /// Forward goes to the larger end of the range and reverse to the smaller one, also when the
    /// start is after the end (#4378).
    fn target(&self, range: &Range, play: GuiDrivePlay) -> f64 {
        match play {
            GuiDrivePlay::Forward => range.start.max(range.end),
            GuiDrivePlay::Reverse => range.start.min(range.end),
            GuiDrivePlay::ToEnd => range.end,
            GuiDrivePlay::StepForward => self.stepped(range, range.end),
            GuiDrivePlay::StepBack => self.stepped(range, range.start),
            GuiDrivePlay::Stop => self.position,
            GuiDrivePlay::ToStart => range.start,
        }
    }

    fn stepped(&self, range: &Range, target: f64) -> f64 {
        let way = target - self.position;
        self.position + way.signum() * range.step.min(way.abs())
    }

    fn play(&mut self, range: &Range, play: GuiDrivePlay) {
        self.queue.clear();
        self.timing.last_step = Some(std::time::Instant::now());
        let target = self.target(range, play);
        if !matches!(play, GuiDrivePlay::Forward | GuiDrivePlay::Reverse) {
            return self.queue.push_back(target);
        }
        let other = [range.start, range.end][usize::from(target == range.start)];
        let between = (self.position - range.start) * (self.position - range.end) < 0.0;
        let mut from = if between { self.position } else { other };
        for _ in 0..range.count {
            self.queue.extend(path(from, target, range.step));
            if self.inputs.returns {
                self.queue.extend(path(target, other, range.step));
            }
            from = other;
        }
    }
}

/// The positions from `from` to `to`, with both ends.
fn path(from: f64, to: f64, step: f64) -> impl Iterator<Item = f64> {
    let steps = ((to - from).abs() / step).ceil() as usize;
    let way = (to - from).signum() * step;
    let inner = (0..steps).map(move |index| from + way * index as f64);
    inner.chain(std::iter::once(to))
}

/// A change that the solver accepts, and what the window shows of it.
pub(super) struct SolvedMotion {
    pub(super) change: RelationshipChange,
    pub(super) collides: bool,
    pub(super) frame: Option<JointFrame>,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn open_drive(&mut self, key: RelationshipKey) -> Result<(), String> {
        let record = self.relationship_record(key)?;
        let found = drivable(&record);
        let name = saved_draft(&record)?.name;
        let first = found.first().ok_or_else(|| {
            format!("Drive {name}: expected a relationship with an offset, an angle, or a motion")
        })?;
        let assembly = self.workspace.active_document_id();
        let assembly = assembly.ok_or("Drive: expected an open assembly, got none")?;
        let earlier = self.frame.motion.inputs.get(&(assembly, id_of(key)));
        let earlier = earlier.and_then(|earlier| earlier.for_parameters(&found));
        let inputs = earlier.unwrap_or_else(|| first_inputs(first));
        let drive = Drive::at_rest((assembly, key, name), found, inputs);
        let position = drive.parameter().value;
        self.frame.relationship = None;
        self.frame.motion.modify = None;
        self.frame.motion.drive = Some(drive);
        self.show_position(position);
        Ok(())
    }

    pub(in crate::runtime) fn motion_action(&mut self, action: &GuiMotionAction) {
        let done = match action {
            GuiMotionAction::Drive(inputs) => return self.change_drive(inputs),
            GuiMotionAction::Field(index, text) => return self.change_modify_field(*index, text),
            GuiMotionAction::Close => {
                let _ = self.close_motion_window();
                return;
            }
            GuiMotionAction::Play(play) => self.play_drive(*play),
            GuiMotionAction::Accept if self.frame.motion.modify.is_some() => self.accept_modify(),
            GuiMotionAction::Accept => self.accept_drive(),
        };
        if let Err(reason) = done {
            self.status_message = reason;
        }
    }

    fn change_drive(&mut self, inputs: &GuiDriveInputs) {
        let Some(drive) = &mut self.frame.motion.drive else {
            return;
        };
        let changes_parameter = drive.inputs.parameter != inputs.parameter;
        drive.inputs = inputs.clone();
        if changes_parameter {
            let own = drive.parameter();
            let first = first_inputs(&own);
            (drive.inputs.start, drive.inputs.end) = (first.start, first.end);
            if !drive.inputs.counts_steps {
                drive.inputs.increment = first.increment;
            }
            self.show_position(own.value);
        }
    }

    fn play_drive(&mut self, play: GuiDrivePlay) -> Result<(), String> {
        let range = self.drive_range();
        let Some(drive) = &mut self.frame.motion.drive else {
            return Ok(());
        };
        drive.refusal.clear();
        match range {
            Ok((range, pause)) => {
                drive.timing.pause = pause;
                drive.play(&range, play);
                Ok(())
            }
            Err(reason) => {
                drive.refusal.clone_from(&reason);
                Err(reason)
            }
        }
    }

    fn drive_range(&self) -> Result<(Range, f64), String> {
        let drive = self.frame.motion.drive.as_ref();
        let drive = drive.ok_or("Drive: expected an open window, got none")?;
        let unit = drive.parameter().unit;
        let read = |text: &str, unit: &str| {
            let value = self.workspace.assembly_quantity(drive.assembly, text, unit);
            value.map_err(|cause| format!("Drive {}: {cause}", drive.name))
        };
        let inputs = &drive.inputs;
        let (start, end) = (read(&inputs.start, unit)?, read(&inputs.end, unit)?);
        let step = match inputs.counts_steps {
            true => (end - start).abs() / read(&inputs.increment, "ul")?,
            false => read(&inputs.increment, unit)?,
        };
        let range = Range::checked([start, end], step, read(&inputs.repetitions, "ul")?);
        let range =
            range.map_err(|wanted| format!("Drive {}: {wanted}, got {inputs:?}", drive.name))?;
        Ok((range, read(&inputs.pause, "s")?))
    }

    fn advance_drive(&mut self, seconds: f64) -> bool {
        let Some(drive) = &mut self.frame.motion.drive else {
            return false;
        };
        if let Some(next) = pop_drive_step(drive, seconds) {
            self.show_position(next);
        }
        let drive = self.frame.motion.drive.as_ref();
        drive.is_some_and(|drive| !drive.queue.is_empty())
    }

    fn show_position(&mut self, position: f64) {
        let Some(mut drive) = self.frame.motion.drive.take() else {
            return;
        };
        let wanted = change(drive.key, &[(drive.parameter(), position)]);
        let result = self.try_motion(drive.assembly, wanted, drive.inputs.finds_collisions);
        apply_drive_position(&mut drive, position, result);
        self.frame.motion.drive = Some(drive);
    }

    /// Solve the change on a copy, and draw the components at their new places. The flag tells a
    /// collision, if the user wants to know.
    pub(super) fn try_motion(
        &mut self,
        assembly: DocumentId,
        change: RelationshipChange,
        finds_collisions: bool,
    ) -> Result<SolvedMotion, String> {
        let solved = self
            .workspace
            .relationship_motion(assembly, &change, finds_collisions);
        let (solved, picture) = solved.map_err(|cause| cause.to_string())?;
        if !solved.conflicts.is_empty() {
            return Err(UNSOLVED_DRIVE.into());
        }
        self.show_scene_of(&picture);
        Ok(SolvedMotion {
            change,
            collides: solved.collides,
            frame: solved.frame,
        })
    }

    fn accept_drive(&mut self) -> Result<(), String> {
        let Some(drive) = &self.frame.motion.drive else {
            return Ok(());
        };
        let (name, position) = (
            &drive.name,
            value_text(drive.position, drive.parameter().unit),
        );
        let change = drive.accepted_change();
        let change = change.ok_or_else(|| {
            format!("Drive {name}: expected a position between the limits, got {position}")
        })?;
        self.change_relationship("Drive", &change)?;
        let _ = self.close_motion_window();
        Ok(())
    }

    /// Close Drive or Modify; true when one of them was open.
    pub(in crate::runtime) fn close_motion_window(&mut self) -> bool {
        let mut motion = std::mem::take(&mut self.frame.motion);
        let was_open = motion.drive.is_some() || motion.modify.is_some();
        if let Some(drive) = &motion.drive {
            let earlier = EarlierInputs {
                caption: drive.parameter().caption,
                inputs: drive.inputs.clone(),
            };
            let of = (drive.assembly, id_of(drive.key));
            let _ = motion.inputs.insert(of, earlier);
        }
        self.frame.motion = motion.closed();
        if was_open && let Err(reason) = self.show_accepted_scene() {
            self.status_message = reason;
        }
        was_open
    }

    /// The work after a frame; the window draws again while a file loads or a drive plays.
    pub(in crate::runtime) fn finish_frame(
        &mut self,
        loads: bool,
        seconds: f32,
        output: &mut GuiFrameOutput,
    ) {
        self.count_loading_frame(loads, output);
        let seconds = f64::from(seconds);
        let plays = [self.advance_drive(seconds), self.advance_animation(seconds)];
        output.activity.pending_layout |= plays.contains(&true);
    }

    pub(in crate::runtime) fn apply_motion_window(&self, commands: &mut GuiCommandState) {
        let front = self.workspace.active_document_id();
        let motion = &self.frame.motion;
        let drive = motion.drive.as_ref();
        let drive = drive.filter(|drive| Some(drive.assembly) == front);
        let modify = motion.modify.as_ref();
        let modify = modify.filter(|modify| Some(modify.assembly) == front);
        commands.motion_window = match (drive, modify) {
            (Some(drive), _) => Some(GuiMotionWindow::Drive(drive.shown())),
            (None, Some(modify)) => {
                self.draw_manipulator(commands, &modify.manipulator);
                Some(GuiMotionWindow::Modify(modify.shown()))
            }
            (None, None) => None,
        };
    }
}

fn pop_drive_step(drive: &mut Drive, seconds: f64) -> Option<f64> {
    let t = &mut drive.timing;
    let fast = !drive.inputs.finds_collisions && t.pause <= 0.0;
    let wall = t.last_step.map_or(0.0, |at| at.elapsed().as_secs_f64());
    t.waited += if fast { seconds.max(wall) } else { seconds };
    let step_time = t.pause.max(STEP_SECONDS);
    if t.waited < step_time {
        return None;
    }
    let count = if fast {
        (t.waited / step_time) as usize
    } else {
        1
    };
    (t.waited, t.last_step) = (0.0, Some(std::time::Instant::now()));
    (0..count.max(1))
        .filter_map(|_| drive.queue.pop_front())
        .last()
}

fn apply_drive_position(drive: &mut Drive, position: f64, result: Result<SolvedMotion, String>) {
    match result {
        Ok(solved) => {
            drive.position = position;
            drive.change = Some(solved.change);
            if solved.collides && !drive.collides {
                let at = value_text(position, drive.parameter().unit);
                drive.queue.clear();
                drive.refusal = format!("Collision detected at {at}");
            }
            drive.collides = solved.collides;
        }
        Err(reason) => {
            drive.position = position;
            drive.change = None;
            drive.queue.clear();
            drive.refusal = reason;
        }
    }
}

fn first_inputs(own: &Parameter) -> GuiDriveInputs {
    let ten = match own.unit {
        "deg" => 10.0_f64.to_radians(),
        "mm" => 1.0,
        _ => 10.0,
    };
    let end = first_drive_end(own).unwrap_or(own.value + ten);
    GuiDriveInputs {
        start: value_text(own.value, own.unit),
        end: value_text(end, own.unit),
        pause: "0.000 s".into(),
        increment: value_text(ten / 10.0, own.unit),
        repetitions: "1".into(),
        ..GuiDriveInputs::default()
    }
}

fn first_drive_end(own: &Parameter) -> Option<f64> {
    let away = |limit: &f64| (limit - own.value).abs();
    let farthest = own
        .limits
        .into_iter()
        .flatten()
        .max_by(|a, b| away(a).total_cmp(&away(b)));
    let has_range = own.limits.iter().all(Option::is_some) || !own.permits(own.value);
    farthest.filter(|limit| own.is_motion() && has_range && away(limit) > 0.0)
}
