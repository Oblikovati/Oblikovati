// SPDX-License-Identifier: GPL-2.0-only
//! The lists of options in the panel of a locator (#4405).

use super::{
    LocatorOptions,
    model_check_fields::{DUPLICATES, KINDS, REPORT},
    subdiv_check_fields::FORMS,
};
use oblikovati_command_core::PanelControlSpec;

/// A list, and the index of its usual option.
pub(super) struct ListField {
    pub(super) id: &'static str,
    pub(super) label: &'static str,
    pub(super) options: &'static [&'static str],
    pub(super) usual: usize,
}

/// The continuity that a check of surfaces wants. The usual one is G2, which class-A work needs.
pub(super) const FIND: ListField = ListField {
    id: "find",
    label: "Find",
    options: &[
        "G0 Positional Continuity",
        "G1 Tangent Continuity",
        "G2 Curvature Continuity",
    ],
    usual: 2,
};
pub(super) const SPACING: ListField = ListField {
    id: "spacing",
    label: "Check Spacing By",
    options: &["Arc Length", "# Per Span"],
    usual: 1,
};
/// The difference that a check of curves shows. Its index is the level of the continuity.
pub(super) const DISPLAY: ListField = ListField {
    id: "display",
    label: "Display",
    options: &["Position", "Tangent", "Curvature"],
    usual: 2,
};

/// The surfaces that a check of the curvature measures.
pub(super) const SCOPE: ListField = ListField {
    id: "scope",
    label: "Mode",
    options: &["Active", "All"],
    usual: 1,
};
pub(super) const CURVATURE: ListField = ListField {
    id: "curvature",
    label: "Curvature Type",
    options: &["Mean", "Gaussian", "Principal Min", "Principal Max"],
    usual: 3,
};

/// The curvature that is the same along a curve on a surface.
pub(super) const ISO_CURVATURE: ListField = ListField {
    id: "isoCurvature",
    usual: 1,
    ..CURVATURE
};
pub(super) const HORIZON: ListField = ListField {
    id: "horizonType",
    label: "Horizon Type",
    options: &["Perspective", "Orthogonal"],
    usual: 0,
};

/// The continuity of a chain of curves, and the one that Connect checks.
pub(super) const CONNECTED: ListField = ListField {
    id: "connected",
    label: "Continuity",
    options: &["G0", "G1", "G2"],
    usual: 0,
};

/// What the length of a needle of a curvature comb shows.
pub(super) const PLOT: ListField = ListField {
    id: "plotValue",
    label: "Plot Value",
    options: &["Curvature", "Radius", "Unit Normal"],
    usual: 0,
};
pub(super) const COMB_LOOK: ListField = ListField {
    id: "combDisplay",
    label: "Display",
    options: &["Comb+Outline", "Outline", "Comb"],
    usual: 0,
};

pub(super) const PICK_ALL: &str = "All";
/// What a click in the view takes. It is not an option of the locator.
pub(super) const PICK: ListField = ListField {
    id: "pick",
    label: "Pick",
    options: &[PICK_ALL, "Plane", "Curve", "Surface", "Mesh"],
    usual: 0,
};

/// The objects that Check Model examines.
pub(super) const OBJECTS: ListField = ListField {
    id: "checkedObjects",
    label: "Objects",
    options: &["Visible", "Active", "All"],
    usual: 0,
};

const FIELDS: [&ListField; 16] = [
    &FORMS,
    &KINDS,
    &REPORT,
    &DUPLICATES,
    &OBJECTS,
    &ISO_CURVATURE,
    &HORIZON,
    &FIND,
    &SPACING,
    &DISPLAY,
    &SCOPE,
    &CURVATURE,
    &PICK,
    &PLOT,
    &COMB_LOOK,
    &CONNECTED,
];

/// Whether the panel has an option `value` for the list `id`.
pub(super) fn is_choice(id: &str, value: &str) -> bool {
    let field = FIELDS.into_iter().find(|field| field.id == id);
    field.is_some_and(|field| field.options.contains(&value))
}

impl ListField {
    /// The index of the chosen option.
    pub(super) fn of(&self, options: &LocatorOptions) -> usize {
        let chosen = options.choices.get(self.id);
        let index = chosen.and_then(|chosen| self.options.iter().position(|it| it == chosen));
        index.unwrap_or(self.usual)
    }

    /// The words of the chosen option.
    pub(super) fn chosen(&self, options: &LocatorOptions) -> &'static str {
        self.options[self.of(options)]
    }

    pub(super) fn control(&self, options: &LocatorOptions) -> PanelControlSpec {
        self.choice(options, false)
    }

    /// The options side by side and not in a list.
    pub(super) fn radio(&self, options: &LocatorOptions) -> PanelControlSpec {
        self.choice(options, true)
    }

    fn choice(&self, options: &LocatorOptions, radio: bool) -> PanelControlSpec {
        PanelControlSpec::EnumChoice {
            id: self.id.into(),
            label: self.label.into(),
            options: self.options.iter().map(|it| (*it).to_owned()).collect(),
            selected: self.chosen(options).into(),
            radio,
        }
    }

    /// The row of the browser, such as "Display: Tangent".
    pub(super) fn row(&self, options: &LocatorOptions) -> String {
        format!("{}: {}", self.label, self.chosen(options))
    }
}
