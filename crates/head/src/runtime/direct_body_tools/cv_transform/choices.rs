// SPDX-License-Identifier: GPL-2.0-only
//! The panel of Transform CV: what it changes, in which directions, and what it picks (#4405).

use super::motion::{Motion, Place};
use crate::runtime::direct_body_tools::object_move::{SENSITIVITIES, choice};
use oblikovati_command_core::{PanelControlSpec, PanelSection, PanelValue, PropertyPanelSpec};
use oblikovati_foundation::Dimension;

const TRANSFORM: &str = "Transform";
const MODE: &str = "Mode";
const PICK_TYPE: &str = "Pick Type";
const SENSITIVITY: &str = "Mouse Sensitivity";
pub(super) const RADIUS: &str = "Radius";
const PIVOT_AT: &str = "Pivot At";
const AXES: [&str; 3] = ["X", "Y", "Z"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Transform {
    Move,
    Rotate,
    Scale,
    NonPScale,
    Pivot,
    PropMod,
}

const TRANSFORMS: [(Transform, &str, &str); 6] = [
    (
        Transform::Move,
        "Move",
        "Enter unconstrained movement (x,y,z) (ABS):",
    ),
    (Transform::Rotate, "Rotate", "Enter ROTATION (x,y,z) (ABS):"),
    (
        Transform::Scale,
        "Scale",
        "Enter SCALES (x, y, z) (ABS) or drag.",
    ),
    (
        Transform::NonPScale,
        "Non P Scale",
        "Enter SCALES (x, y, z)",
    ),
    (Transform::Pivot, "Pivot", "Enter PIVOT position"),
    (Transform::PropMod, "Prop Mod", "Enter distance"),
];

impl Transform {
    pub(super) const fn motion(self) -> Motion {
        match self {
            Self::Move | Self::Pivot | Self::PropMod => Motion::Step,
            Self::Rotate => Motion::Turn,
            Self::Scale | Self::NonPScale => Motion::Stretch,
        }
    }

    /// The number that changes nothing.
    pub(super) fn neutral(self) -> f64 {
        if self.motion() == Motion::Stretch {
            1.0
        } else {
            0.0
        }
    }

    const fn has_pivot(self) -> bool {
        !matches!(self, Self::Move | Self::PropMod)
    }

    fn row(self) -> (&'static str, &'static str) {
        let found = TRANSFORMS.iter().find(|row| row.0 == self);
        found.map_or(("", ""), |row| (row.1, row.2))
    }
}

/// The directions of the numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Mode {
    Xyz,
    /// The normal, U and V at each CV.
    Nuv,
    /// U and V at each CV, and then back to the surface.
    Slide,
    /// Along the view to a surface that the user clicks.
    Project,
    /// The normal, U and V at the active CV, for all CVs.
    Parallel,
    View,
}

const MODES: [(Mode, &str); 6] = [
    (Mode::Xyz, "XYZ"),
    (Mode::Nuv, "NUV"),
    (Mode::Slide, "Slide"),
    (Mode::Project, "Project"),
    (Mode::Parallel, "Parallel"),
    (Mode::View, "View"),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PivotAt {
    ActiveCv,
    Centroid,
    Picked,
}

const PIVOTS: [(PivotAt, &str); 3] = [
    (PivotAt::ActiveCv, "Active CV"),
    (PivotAt::Centroid, "Centroid"),
    (PivotAt::Picked, "Picked Point"),
];

/// The name of each pick type, and the selection tool that does its picks.
const PICKS: [(&str, &str); 4] = [
    ("CV", "Select.PickCv"),
    ("Edge", "Select.PickEdge"),
    ("Edge Loop", "Select.PickHull"),
    ("Face", "Select.PickFace"),
];

/// The choices in the panel.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Choices {
    pub(super) transform: Transform,
    pub(super) mode: Mode,
    pick: &'static (&'static str, &'static str),
    /// The axes X, Y and Z along which nothing moves.
    pub(super) locks: [bool; 3],
    sensitivity: &'static str,
    /// Where the falloff of Prop Mod ends.
    pub(super) radius: String,
    pub(super) pivot: PivotAt,
    /// In mm, for a picked pivot.
    pub(super) pivot_place: Place,
}

impl Default for Choices {
    fn default() -> Self {
        Self {
            transform: Transform::Move,
            mode: Mode::Xyz,
            pick: &PICKS[0],
            locks: [false; 3],
            sensitivity: SENSITIVITIES[0],
            radius: "10 mm".into(),
            pivot: PivotAt::ActiveCv,
            pivot_place: [0.0; 3],
        }
    }
}

fn of_name<T: Copy>(table: &[(T, &str)], name: &str) -> Option<T> {
    table.iter().find(|row| row.1 == name).map(|row| row.0)
}

fn name_of<T: Copy + PartialEq>(table: &[(T, &'static str)], value: T) -> &'static str {
    let found = table.iter().find(|row| row.0 == value);
    found.map_or("", |row| row.1)
}

/// Put `found` into `field`; `false` when there is none.
fn put<T>(field: &mut T, found: Option<T>) -> bool {
    let is_known = found.is_some();
    if let Some(found) = found {
        *field = found;
    }
    is_known
}

impl Choices {
    pub(super) fn prompt(&self) -> &'static str {
        match self.mode {
            Mode::Project if self.transform != Transform::Pivot => "Pick target surface",
            _ => self.transform.row().1,
        }
    }

    /// The command of the selection tool for the pick type.
    pub(super) const fn pick_command(&self) -> &'static str {
        self.pick.1
    }

    /// mm or degrees for a drag of 100 pixels.
    pub(super) fn sensitivity(&self) -> f64 {
        self.sensitivity.parse().unwrap_or(1.0)
    }

    /// The locks are for the axes of the part, thus they do nothing in another mode.
    pub(super) fn unlocked(&self, mut values: [f64; 3]) -> [f64; 3] {
        for (value, is_locked) in values.iter_mut().zip(self.locks) {
            if is_locked && self.mode == Mode::Xyz {
                *value = self.transform.neutral();
            }
        }
        values
    }

    /// Take one edit of the panel; `false` for a field or a value that is not in it.
    pub(super) fn edit(&mut self, name: &str, value: &PanelValue) -> bool {
        let axis = AXES.iter().position(|axis| *axis == name);
        match (name, value) {
            (_, PanelValue::Toggle(is_on)) => put_lock(&mut self.locks, axis, *is_on),
            (RADIUS, PanelValue::Expression(text)) => {
                self.radius.clone_from(text);
                true
            }
            (_, PanelValue::Choice(option)) => self.choose(name, option),
            _ => false,
        }
    }

    fn choose(&mut self, name: &str, option: &str) -> bool {
        match name {
            TRANSFORM => {
                let row = TRANSFORMS.iter().find(|row| row.1 == option);
                put(&mut self.transform, row.map(|row| row.0))
            }
            MODE => put(&mut self.mode, of_name(&MODES, option)),
            PIVOT_AT => put(&mut self.pivot, of_name(&PIVOTS, option)),
            PICK_TYPE => put(&mut self.pick, PICKS.iter().find(|row| row.0 == option)),
            SENSITIVITY => {
                let known = SENSITIVITIES.iter().find(|it| **it == option);
                put(&mut self.sensitivity, known.copied())
            }
            _ => false,
        }
    }

    pub(super) fn panel(&self, command: &str) -> PropertyPanelSpec {
        let mut panel = PropertyPanelSpec::new(command, "Transform-CV");
        let section = |id: &str, title: &str, controls| PanelSection {
            id: id.into(),
            title: title.into(),
            collapsed: false,
            controls,
        };
        panel.sections = vec![
            section("transform", "Transform CV", self.controls()),
            section("locks", "Axis locks", self.lock_controls()),
        ];
        for axis in AXES {
            panel.set_enabled(axis, self.mode == Mode::Xyz);
        }
        panel
    }

    fn controls(&self) -> Vec<PanelControlSpec> {
        let transforms = TRANSFORMS.map(|row| row.1);
        let modes = MODES.map(|row| row.1);
        let prompt = PanelControlSpec::Note {
            id: "prompt".into(),
            text: self.prompt().into(),
        };
        let first = [
            choice(TRANSFORM, &transforms, self.transform.row().0, true),
            choice(MODE, &modes, name_of(&MODES, self.mode), true),
            choice(PICK_TYPE, &PICKS.map(|row| row.0), self.pick.0, true),
        ];
        let last = [
            choice(SENSITIVITY, &SENSITIVITIES, self.sensitivity, false),
            prompt,
        ];
        let own = self.own_control();
        first.into_iter().chain(own).chain(last).collect()
    }

    /// The control that only the chosen transform has.
    fn own_control(&self) -> Option<PanelControlSpec> {
        if self.transform.has_pivot() {
            let pivot = name_of(&PIVOTS, self.pivot);
            return Some(choice(PIVOT_AT, &PIVOTS.map(|row| row.1), pivot, false));
        }
        (self.transform == Transform::PropMod).then(|| PanelControlSpec::QuantityInput {
            id: RADIUS.into(),
            label: RADIUS.into(),
            dimension: Dimension::Length,
            expression: self.radius.clone(),
            parameter_menu: false,
        })
    }

    fn lock_controls(&self) -> Vec<PanelControlSpec> {
        let locks = AXES.iter().zip(self.locks);
        let locks = locks.map(|(axis, checked)| PanelControlSpec::Toggle {
            id: (*axis).into(),
            label: (*axis).into(),
            checked,
        });
        locks.collect()
    }
}

fn put_lock(locks: &mut [bool; 3], axis: Option<usize>, is_on: bool) -> bool {
    let lock = axis.and_then(|axis| locks.get_mut(axis));
    lock.is_some_and(|lock| put(lock, Some(is_on)))
}

#[cfg(test)]
#[path = "choices_tests.rs"]
mod tests;
