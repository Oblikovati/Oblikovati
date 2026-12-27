// SPDX-License-Identifier: GPL-2.0-only
//! The limits and the position that a step text gives to a joint (#4378).
//!
//! The steps compared the text with some known numbers before, thus most scenarios started from
//! another state than their text says.

use super::joint_wire::{degrees, mm};
use oblikovati_api::wire::JointLimits;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Motion {
    Angular,
    Linear,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Target {
    Start,
    End,
    Current,
}

/// What the text sets. A position without a value stays as it is.
#[derive(Default)]
pub(super) struct AskedState {
    pub(super) limits: JointLimits,
    pub(super) angular: Option<f64>,
    pub(super) linear: Option<f64>,
}

struct Reader {
    asked: AskedState,
    motion: Option<Motion>,
    group: Vec<Target>,
    /// The group has a value or a state, thus the next target starts a new group.
    is_done: bool,
    is_on: bool,
    is_negative: bool,
    has_first: bool,
}

/// Read a text such as "enables Linear End at 5 mm, and sets Linear Current to 3 mm".
pub(super) fn asked_state(text: &str, before: JointLimits) -> AskedState {
    let mut reader = Reader {
        asked: AskedState {
            limits: before,
            ..AskedState::default()
        },
        motion: None,
        group: Vec::new(),
        is_done: false,
        is_on: true,
        is_negative: false,
        has_first: false,
    };
    for word in text.split_whitespace() {
        reader.read(word.trim_matches(','));
    }
    reader.asked
}

impl Reader {
    fn read(&mut self, word: &str) {
        match word {
            "angular" | "Angular" => self.motion = Some(Motion::Angular),
            "linear" | "Linear" => self.motion = Some(Motion::Linear),
            "enables" | "sets" | "clears" | "leaves" | "configures" => self.start_group(true),
            "disables" => self.start_group(false),
            "unchecked" | "disabled" => self.switch_off(),
            "limits" | "endpoints" => {
                self.name(Target::Start);
                self.name(Target::End);
            }
            "Start" => self.name(Target::Start),
            "End" => self.name(Target::End),
            "Current" => self.name(Target::Current),
            "minus" => self.is_negative = true,
            _ => self.read_number(word),
        }
    }

    fn start_group(&mut self, is_on: bool) {
        self.group.clear();
        (self.is_on, self.is_done, self.has_first) = (is_on, false, false);
    }

    fn name(&mut self, target: Target) {
        if self.is_done {
            self.start_group(true);
        }
        self.group.push(target);
        if !self.is_on {
            self.switch(target, false);
        }
    }

    fn switch_off(&mut self) {
        (self.is_on, self.is_done) = (false, true);
        for target in self.group.clone() {
            self.switch(target, false);
        }
    }

    /// The first number is for each target of the group; a second one is for the last target.
    fn read_number(&mut self, word: &str) {
        let Ok(number) = word.parse::<f64>() else {
            return;
        };
        let number = if self.is_negative { -number } else { number };
        let skipped = if self.has_first {
            self.group.len() - 1
        } else {
            0
        };
        for target in self.group.clone().into_iter().skip(skipped) {
            self.set(target, number);
        }
        (self.is_negative, self.is_done, self.has_first) = (false, true, !self.group.is_empty());
    }

    fn set(&mut self, target: Target, number: f64) {
        self.switch(target, self.is_on);
        let limits = &mut self.asked.limits;
        match (self.motion, target) {
            (Some(Motion::Angular), Target::Start) => limits.angular_min = degrees(number),
            (Some(Motion::Angular), Target::End) => limits.angular_max = degrees(number),
            (Some(Motion::Angular), Target::Current) => self.asked.angular = Some(degrees(number)),
            (Some(Motion::Linear), Target::Start) => limits.linear_min = mm(number),
            (Some(Motion::Linear), Target::End) => limits.linear_max = mm(number),
            (Some(Motion::Linear), Target::Current) => self.asked.linear = Some(mm(number)),
            (None, _) => panic!("{number}: expected angular or linear before it"),
        }
    }

    fn switch(&mut self, target: Target, is_on: bool) {
        let limits = &mut self.asked.limits;
        match (self.motion, target) {
            (Some(Motion::Angular), Target::Start) => limits.has_angular_min = is_on,
            (Some(Motion::Angular), Target::End) => limits.has_angular_max = is_on,
            (Some(Motion::Linear), Target::Start) => limits.has_linear_min = is_on,
            (Some(Motion::Linear), Target::End) => limits.has_linear_max = is_on,
            _ => {}
        }
    }
}
