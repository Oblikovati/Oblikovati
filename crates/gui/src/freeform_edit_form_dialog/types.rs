// SPDX-License-Identifier: GPL-2.0-only
//! Public GUI types and actions for the Part Freeform Edit Form dialog (#3918).
use crate::{GuiAuthoringContext, GuiCommandState};

/// Entity selection filter inside the Freeform Edit Form dialog.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiFreeformEditFormFilter {
    #[default]
    All,
    Point,
    Edge,
    Face,
}

impl GuiFreeformEditFormFilter {
    pub const ALL: [Self; 4] = [Self::All, Self::Point, Self::Edge, Self::Face];

    /// Display label for the entity filter.
    pub fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Point => "Point",
            Self::Edge => "Edge",
            Self::Face => "Face",
        }
    }

    /// Selection prompt identifying the chosen entity type.
    pub fn prompt(self) -> &'static str {
        match self {
            Self::All => "Select All",
            Self::Point => "Select Point",
            Self::Edge => "Select Edge",
            Self::Face => "Select Face",
        }
    }
}

/// Active manipulator transform mode inside Edit Form.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiFreeformEditFormTransformMode {
    #[default]
    All,
    Translation,
    Rotation,
    Scale,
}

impl GuiFreeformEditFormTransformMode {
    pub const ALL: [Self; 4] = [Self::All, Self::Translation, Self::Rotation, Self::Scale];

    /// Display label for the transform mode.
    pub fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Translation => "Translation",
            Self::Rotation => "Rotation",
            Self::Scale => "Scale",
        }
    }
}

/// Coordinate space governing Edit Form manipulator orientation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiFreeformEditFormSpace {
    #[default]
    World,
    View,
    Local,
}

impl GuiFreeformEditFormSpace {
    pub const ALL: [Self; 3] = [Self::World, Self::View, Self::Local];

    /// Display label for the transform space.
    pub fn label(self) -> &'static str {
        match self {
            Self::World => "World",
            Self::View => "View",
            Self::Local => "Local",
        }
    }
}

/// Soft modification influence shape inside Edit Form.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiFreeformEditFormSoftType {
    #[default]
    Circular,
    Rectangle,
    Grow,
}

impl GuiFreeformEditFormSoftType {
    pub const ALL: [Self; 3] = [Self::Circular, Self::Rectangle, Self::Grow];

    /// Display label for the soft modification type.
    pub fn label(self) -> &'static str {
        match self {
            Self::Circular => "Circular",
            Self::Rectangle => "Rectangle",
            Self::Grow => "Grow",
        }
    }
}

/// Soft modification falloff curve inside Edit Form.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiFreeformEditFormSoftFalloff {
    #[default]
    Smooth,
    Linear,
    Sphere,
}

impl GuiFreeformEditFormSoftFalloff {
    pub const ALL: [Self; 3] = [Self::Smooth, Self::Linear, Self::Sphere];

    /// Display label for the soft modification falloff.
    pub fn label(self) -> &'static str {
        match self {
            Self::Smooth => "Smooth",
            Self::Linear => "Linear",
            Self::Sphere => "Sphere",
        }
    }
}

/// Live Edit Form selection and manipulator snapshot published by `DesktopOwner`.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiFreeformEditFormState {
    pub active: bool,
    pub filter: GuiFreeformEditFormFilter,
    pub transform_mode: GuiFreeformEditFormTransformMode,
    pub space: GuiFreeformEditFormSpace,
    pub selected_entity_count: usize,
    pub manipulator_visible: bool,
    pub manipulator_origin_cm: Option<[f64; 3]>,
    pub manipulator_axes: [[f64; 3]; 3],
    pub deformed: bool,
}

impl Default for GuiFreeformEditFormState {
    fn default() -> Self {
        Self {
            active: false,
            filter: GuiFreeformEditFormFilter::All,
            transform_mode: GuiFreeformEditFormTransformMode::All,
            space: GuiFreeformEditFormSpace::World,
            selected_entity_count: 0,
            manipulator_visible: false,
            manipulator_origin_cm: None,
            manipulator_axes: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            deformed: false,
        }
    }
}

/// Typed GUI actions emitted by the Freeform Edit Form dialog.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiFreeformEditFormAction {
    SetFilter(GuiFreeformEditFormFilter),
    SetTransformMode(GuiFreeformEditFormTransformMode),
    SetSpace(GuiFreeformEditFormSpace),
    Commit,
}

impl GuiFreeformEditFormAction {
    /// Whether this Edit Form action is enabled in the current authoring context.
    pub(crate) fn enabled(&self, state: &GuiCommandState) -> bool {
        let ready = state.document.is_some()
            && !state.transaction_open
            && state.certified_part_feature_available
            && state.authoring == GuiAuthoringContext::Freeform;
        match self {
            Self::SetFilter(_) | Self::SetTransformMode(_) | Self::SetSpace(_) => ready,
            Self::Commit => {
                ready
                    && state
                        .freeform_edit_form
                        .as_ref()
                        .is_some_and(|ef| ef.active && ef.selected_entity_count > 0)
            }
        }
    }
}
