// SPDX-License-Identifier: GPL-2.0-only
//! The constraints and the joints of an assembly in the Model Browser (#4433).

/// The number of a constraint or of a joint. The two kinds have separate numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum GuiRelationshipId {
    Constraint(u64),
    Joint(u64),
}

/// One row of the Relationships folder; a component shows the same row below its own name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiBrowserRelationship {
    pub id: GuiRelationshipId,
    pub name: String,
    /// The offset, the angle, or the gap with its unit; empty for a kind without a value.
    pub value: String,
    pub suppressed: bool,
    /// The glyph is on in the model view.
    pub shown: bool,
    /// The relationship has a value or a motion that Modify can change.
    pub moves: bool,
    /// Drive can play the relationship. The gap of a joint is a size and not a motion.
    pub drives: bool,
    /// The solver holds the relationship together with the others.
    pub healthy: bool,
    /// The component on the other side, below the row of a component; none for the assembly.
    pub other_half: Option<u64>,
    /// A joint can have a lock and a protection.
    pub guards: Option<GuiJointGuards>,
    /// An Insert constraint can lock rotation around its axis; none for other kinds.
    pub lock_rotation: Option<bool>,
}

/// The lock keeps the position of a joint; the protection refuses relationships against it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GuiJointGuards {
    /// A rigid joint has no motion to lock or to protect.
    pub has_motion: bool,
    pub locked: bool,
    pub protected: bool,
}

/// One feature that machines the components of an assembly (#4428).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuiAssemblyFeature {
    pub id: u64,
    pub name: String,
    pub suppressed: bool,
    /// Why the feature did not machine its components.
    pub problem: Option<String>,
}

/// What a press on the row of an assembly feature, or on its menu, asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiAssemblyFeatureChoice {
    Edit,
    Suppress(bool),
}

/// A pattern of a component, with its components below it (#4433).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuiComponentPattern {
    pub id: u64,
    pub name: String,
    pub elements: Vec<GuiPatternElement>,
    /// Why the pattern cannot follow its part pattern; empty when it can.
    pub lost: String,
}

/// One element of a component pattern.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuiPatternElement {
    /// The place in the pattern; the element that the user selected is 0.
    pub index: usize,
    /// The places of its components in the list of the placed components.
    pub occurrences: Vec<usize>,
    pub suppressed: bool,
    /// The components are on the first level of the browser again.
    pub independent: bool,
}

/// What a press on the row of a component pattern, or on the menu of an element, asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiPatternChoice {
    Edit,
    Suppress(usize, bool),
    Independent(usize, bool),
}

/// What a press on the row, or on its menu, asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiRelationshipChoice {
    Edit,
    Suppress(bool),
    Show(bool),
    /// Select this component, which is on the other side.
    OtherHalf(u64),
    Drive,
    Modify,
    /// Place another relationship of the same type.
    Repeat,
    Lock(bool),
    Protect(bool),
    LockRotation(bool),
    Diagnose,
    Recover,
    Delete,
}
