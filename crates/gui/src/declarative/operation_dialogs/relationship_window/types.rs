// SPDX-License-Identifier: GPL-2.0-only
//! What the Place Constraint window shows, and what it asks for (#4433).

use crate::GuiRelationshipId;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiConstraintTab {
    #[default]
    Assembly,
    Motion,
    Transitional,
    ConstraintSet,
}

impl GuiConstraintTab {
    pub(crate) const ALL: [(Self, &'static str); 4] = [
        (Self::Assembly, "Assembly"),
        (Self::Motion, "Motion"),
        (Self::Transitional, "Transitional"),
        (Self::ConstraintSet, "Constraint Set"),
    ];
}

/// The type buttons of the window.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiConstraintKind {
    #[default]
    Mate,
    Angle,
    Tangent,
    Insert,
    Symmetry,
    Rotation,
    RotationTranslation,
    Transitional,
    ConstraintSet,
    /// Place Joint and Edit Joint have the same inputs with other controls.
    Joint(GuiJointKind),
}

/// The motion that a joint permits.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiJointKind {
    /// The selected geometry decides.
    #[default]
    Automatic,
    Rigid,
    Rotational,
    Slider,
    Cylindrical,
    Planar,
    Ball,
}

impl GuiJointKind {
    /// Each kind in the order of the Type list.
    pub const ALL: [Self; 7] = [
        Self::Automatic,
        Self::Rigid,
        Self::Rotational,
        Self::Slider,
        Self::Cylindrical,
        Self::Planar,
        Self::Ball,
    ];

    /// The text of the Type list.
    ///
    /// # Example
    /// ```
    /// assert_eq!(oblikovati_gui::GuiJointKind::Ball.label(), "Ball");
    /// ```
    pub const fn label(self) -> &'static str {
        match self {
            Self::Automatic => "Automatic",
            Self::Rigid => "Rigid",
            Self::Rotational => "Rotational",
            Self::Slider => "Slider",
            Self::Cylindrical => "Cylindrical",
            Self::Planar => "Planar",
            Self::Ball => "Ball",
        }
    }

    /// Only a turn or a slide with one value can have limits: (angular, linear).
    ///
    /// # Example
    /// ```
    /// assert_eq!(oblikovati_gui::GuiJointKind::Slider.motions(), (false, true));
    /// ```
    pub const fn motions(self) -> (bool, bool) {
        match self {
            Self::Rotational => (true, false),
            Self::Slider => (false, true),
            Self::Cylindrical => (true, true),
            _ => (false, false),
        }
    }
}

/// The value of a constraint: its caption, its unit, and the text of a new constraint.
pub type GuiConstraintValue = (&'static str, &'static str, &'static str);

const MATE: [&str; 2] = ["Mate", "Flush"];
const ANGLE: [&str; 3] = [
    "Directed Angle",
    "Undirected Angle",
    "Explicit Reference Vector",
];
const TANGENT: [&str; 2] = ["Inside", "Outside"];
const INSERT: [&str; 2] = ["Opposed", "Aligned"];
const SYMMETRY: [&str; 2] = ["Solution 1", "Solution 2"];
const MOTION: [&str; 2] = ["Forward", "Reverse"];
const OFFSET: GuiConstraintValue = ("Offset", "mm", "0.000 mm");

impl GuiConstraintKind {
    pub(crate) const ALL: [(Self, GuiConstraintTab, &'static str); 9] = [
        (Self::Mate, GuiConstraintTab::Assembly, "Mate"),
        (Self::Angle, GuiConstraintTab::Assembly, "Angle"),
        (Self::Tangent, GuiConstraintTab::Assembly, "Tangent"),
        (Self::Insert, GuiConstraintTab::Assembly, "Insert"),
        (Self::Symmetry, GuiConstraintTab::Assembly, "Symmetry"),
        (Self::Rotation, GuiConstraintTab::Motion, "Rotation"),
        (
            Self::RotationTranslation,
            GuiConstraintTab::Motion,
            "Rotation-Translation",
        ),
        (
            Self::Transitional,
            GuiConstraintTab::Transitional,
            "Transitional",
        ),
        (
            Self::ConstraintSet,
            GuiConstraintTab::ConstraintSet,
            "Constraint Set",
        ),
    ];

    pub(crate) fn tab(self) -> GuiConstraintTab {
        let row = Self::ALL.iter().find(|(kind, ..)| *kind == self);
        row.map_or(GuiConstraintTab::Assembly, |(_, tab, _)| *tab)
    }

    /// The names of the solution buttons.
    ///
    /// # Example
    /// ```
    /// assert_eq!(oblikovati_gui::GuiConstraintKind::Mate.solutions(), ["Mate", "Flush"]);
    /// ```
    pub fn solutions(self) -> &'static [&'static str] {
        match self {
            Self::Mate => &MATE,
            Self::Angle => &ANGLE,
            Self::Tangent => &TANGENT,
            Self::Insert => &INSERT,
            Self::Symmetry => &SYMMETRY,
            Self::Rotation | Self::RotationTranslation => &MOTION,
            _ => &[],
        }
    }

    /// The value field; a kind without a value has none.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::GuiConstraintKind;
    /// assert_eq!(GuiConstraintKind::Angle.value(), Some(("Angle", "deg", "0.000 deg")));
    /// assert_eq!(GuiConstraintKind::Symmetry.value(), None);
    /// ```
    pub fn value(self) -> Option<GuiConstraintValue> {
        Some(match self {
            Self::Mate | Self::Tangent | Self::Insert => OFFSET,
            Self::Joint(_) => ("Gap", "mm", "0.000 mm"),
            Self::Angle => ("Angle", "deg", "0.000 deg"),
            Self::Rotation => ("Ratio", "ul", "1.000 ul"),
            Self::RotationTranslation => ("Distance", "mm", "1.000 mm"),
            Self::Symmetry | Self::Transitional | Self::ConstraintSet => return None,
        })
    }

    /// How many selection buttons the window shows.
    pub(crate) const fn selectors(self) -> usize {
        match self {
            Self::Angle | Self::Symmetry => 3,
            _ => 2,
        }
    }

    /// How many selections the solution needs.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::GuiConstraintKind;
    /// assert_eq!(GuiConstraintKind::Angle.needed(2), 3);
    /// assert_eq!(GuiConstraintKind::Angle.needed(0), 2);
    /// ```
    pub const fn needed(self, solution: usize) -> usize {
        match self {
            Self::Angle if solution == 2 => 3,
            Self::Symmetry => 3,
            _ => 2,
        }
    }

    /// Only a distance or an angle can move between two limits.
    ///
    /// # Example
    /// ```
    /// assert!(!oblikovati_gui::GuiConstraintKind::Rotation.has_limits());
    /// ```
    pub const fn has_limits(self) -> bool {
        matches!(
            self,
            Self::Mate | Self::Angle | Self::Tangent | Self::Insert
        )
    }

    /// Directed Angle (solution 0) does not support limits; Undirected and Reference Vector do.
    pub const fn has_limits_for(self, solution: usize) -> bool {
        match self {
            Self::Angle => solution != 0,
            _ => self.has_limits(),
        }
    }
}

/// One selected geometry of a component; the component 0 is the assembly itself.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuiRelationshipSide {
    pub component: u64,
    pub entity: String,
    /// The text of the selection, such as "YZ Plane".
    pub label: String,
    /// The item in the view, to draw its outline; empty for a side that comes from the file.
    pub item: String,
    /// The vertex where a joint origin is on this geometry; empty for the middle of the geometry.
    pub point: String,
}

/// The position of a joint along one motion, and the ends of the motion.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuiJointRange {
    pub start: Option<String>,
    pub current: String,
    pub end: Option<String>,
    /// The texts of the start and the end that the user turned off.
    pub kept: [String; 2],
}

impl GuiJointRange {
    /// Turn one end on or off. An end that comes back has its earlier text, or else `zero`.
    pub(super) fn switch(&mut self, index: usize, is_on: bool, zero: &str) {
        let mut kept = std::mem::take(&mut self.kept[index]);
        let end = self.end_mut(index);
        match end.take() {
            Some(text) if is_on => *end = Some(text),
            Some(text) => kept = text,
            None if is_on && kept.is_empty() => *end = Some(zero.to_owned()),
            None if is_on => *end = Some(kept.clone()),
            None => {}
        }
        self.kept[index] = kept;
    }

    /// The start for 0, and the end for 1.
    pub(super) const fn end_mut(&mut self, index: usize) -> &mut Option<String> {
        if index == 0 {
            &mut self.start
        } else {
            &mut self.end
        }
    }
}

/// The inputs that only a joint has.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuiJointInputs {
    pub shows_limits: bool,
    /// The user pressed the button of a selected origin, and did not select the new one yet.
    pub replaces_origin: bool,
    /// The first component comes from the other side.
    pub flip: bool,
    /// The geometry that each origin turns to.
    pub alignment: [Option<GuiRelationshipSide>; 2],
    /// The Align button that takes the next click.
    pub aligning: Option<usize>,
    /// The second component has a half turn about the axis of the joint.
    pub inverted: bool,
    /// The user cleared Automatic Playing, thus only the Animate button starts the animation.
    pub plays_by_hand: bool,
    /// Angular limits were unchecked during this edit session without subsequent value edits.
    pub angular_toggled_off: bool,
    /// Dropping angular limits on commit when a linear limit is cleared after toggling angular off.
    pub drop_angular_on_commit: bool,
    pub angular: GuiJointRange,
    pub linear: GuiJointRange,
}

/// The inputs of the window. The host changes them with a selection in the view.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuiConstraintDraft {
    pub kind: GuiConstraintKind,
    pub solution: usize,
    /// The selections of each button. Only the second button can have more than one.
    pub sides: [Vec<GuiRelationshipSide>; 3],
    /// The selection button that takes the next click.
    pub active: usize,
    pub multiselect: bool,
    pub value: String,
    pub name: String,
    pub suppressed: bool,
    pub preview: bool,
    pub expanded: bool,
    /// The value is the position to which a free component returns.
    pub resting: bool,
    pub maximum: Option<String>,
    pub minimum: Option<String>,
    pub joint: GuiJointInputs,
}

/// The answers to the warning about relationships that cannot hold together.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiConflictAnswer {
    Edit,
    Cancel,
    Accept,
    Diagnose,
}

/// The warning before a change that the solver cannot hold together with the other relationships.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GuiRelationshipConflict {
    /// How many new relationships the change makes.
    pub count: usize,
    /// The button that takes back a change from the browser; none for a window with inputs.
    pub undo: Option<&'static str>,
}

/// State of the 3-step Recover wizard for an inconsistent relationship.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuiRecoverWindow {
    pub name: String,
    pub step: u8,
    pub highlighted: bool,
    pub treatment: u8,
}

/// The state of the relationship windows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuiRelationshipWindow {
    /// The relationship that the window changes; none for a new one.
    pub editing: Option<GuiRelationshipId>,
    /// None while only the warning is open.
    pub draft: Option<GuiConstraintDraft>,
    pub can_accept: bool,
    /// Why the inputs do not make a relationship.
    pub refusal: String,
    pub conflict: Option<GuiRelationshipConflict>,
    /// A question about the last selection of a joint; empty when there is none.
    pub question: String,
    /// Out-of-range expression warning popup; empty when there is none.
    pub range_warning: String,
    /// Recover wizard for an inconsistent relationship.
    pub recover: Option<GuiRecoverWindow>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiRelationshipAction {
    Change(Box<GuiConstraintDraft>),
    Accept,
    Apply,
    Close,
    Answer(GuiConflictAnswer),
    /// The answer to the question about the last selection.
    Confirm(bool),
    /// Dismiss the out-of-range expression warning popup.
    DismissWarning,
    /// Update Recover wizard state.
    Recover(GuiRecoverWindow),
    /// Execute the selected Recover treatment.
    RecoverFinish,
    /// Show the connection and the free motions of the joint.
    Animate,
}
