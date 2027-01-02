// SPDX-License-Identifier: GPL-2.0-only
//! The panels of the locators that draw curves on surfaces (#4405).

use super::{
    LocatorKind, LocatorOptions,
    list_field::{HORIZON, ISO_CURVATURE},
    number_field::{CURVATURE_VALUE, DIRECTION, EYE, NumberField, SUBDIVISIONS},
    panel::{button, reset_button, section, switch},
    tool_of_command,
};
use crate::document::PartDocument;
use oblikovati_command_core::{PanelControlSpec, PanelSection, PanelValue, PropertyPanelSpec};
use oblikovati_foundation::UnitsOfMeasure;

/// What 1/cm is in the unit of the field for the curvature, which is 1/mm, or 1/mm² for the Gaussian
/// curvature. `chosen` is the index of the type in its list.
pub(super) fn curvature_per_mm(chosen: usize) -> f64 {
    const GAUSSIAN: usize = 1;
    if chosen == GAUSSIAN { 0.01 } else { 0.1 }
}

/// The view follows each change. Without it, the view waits for the button Update.
pub(super) const AUTO_UPDATE: &str = "autoUpdate";
pub(super) const UPDATE: &str = "update";
pub(super) const HISTORY: &str = "createHistory";
/// The next click takes the view point and not a surface.
pub(super) const POINT: &str = "point";
pub(super) const UNPICK_ALL: &str = "unpickAll";
const NEXT: &str = "next";

impl LocatorKind {
    /// It draws curves on surfaces instead of measuring one value.
    pub(super) fn draws_curves(self) -> bool {
        matches!(self, Self::CurvatureCurves | Self::Horizon)
    }
}

/// The controls that the two tools have below their own ones.
fn control_options(kind: LocatorKind, options: &LocatorOptions) -> PanelSection {
    let shown = |id: &str, label: &str| switch(id, label, kind.shows(options, id));
    let controls = vec![
        shown(AUTO_UPDATE, "Auto Update"),
        shown(HISTORY, "Create History"),
        reset_button(),
        button(UPDATE, "Update", true),
        button(UNPICK_ALL, "Unpick All", true),
        button(NEXT, "Next", true),
    ];
    section("control", "Control Options", controls)
}

/// The fields that have an effect now: an eye has a place, and a parallel view has a direction.
fn horizon_numbers(options: &LocatorOptions) -> [&'static NumberField; 3] {
    if options.is_parallel() {
        DIRECTION
    } else {
        EYE
    }
}

fn own_controls(
    kind: LocatorKind,
    options: &LocatorOptions,
    units: &UnitsOfMeasure,
) -> Vec<PanelControlSpec> {
    let numbers = |fields: &[&NumberField]| {
        let controls = fields.iter().map(|field| field.control(options, units));
        controls.collect::<Vec<_>>()
    };
    if kind == LocatorKind::CurvatureCurves {
        let values = numbers(&[&CURVATURE_VALUE, &SUBDIVISIONS]);
        return [vec![ISO_CURVATURE.control(options)], values].concat();
    }
    let point = switch(POINT, "Point", kind.shows(options, POINT));
    let point = (!options.is_parallel()).then_some(point);
    let sight = numbers(&horizon_numbers(options));
    let all = [vec![HORIZON.control(options)], sight].concat();
    all.into_iter().chain(point).collect()
}

pub(super) fn surface_curve_sections(
    kind: LocatorKind,
    options: &LocatorOptions,
    units: &UnitsOfMeasure,
) -> Vec<PanelSection> {
    vec![
        section("options", "Options", own_controls(kind, options, units)),
        control_options(kind, options),
    ]
}

/// The curves always stay in the document, thus the user cannot switch their history off.
pub(super) fn complete_curve_panel(
    kind: LocatorKind,
    panel: &mut PropertyPanelSpec,
    picked: usize,
) {
    panel.set_enabled(HISTORY, false);
    if kind == LocatorKind::CurvatureCurves {
        panel.set_enabled(NEXT, picked > 0);
        for (field, track) in [
            (&CURVATURE_VALUE, [-1000.0, 1000.0]),
            (&SUBDIVISIONS, [1.0, 6.0]),
        ] {
            panel.sliders.insert(field.id.into(), track);
        }
    }
}

/// What the browser tells about the options.
pub(super) fn surface_curve_rows(
    kind: LocatorKind,
    options: &LocatorOptions,
    units: &UnitsOfMeasure,
) -> Vec<String> {
    match kind {
        LocatorKind::Horizon if options.is_parallel() => {
            let numbers = DIRECTION.map(|field| field.row(options, units));
            [vec![HORIZON.row(options)], numbers.to_vec()].concat()
        }
        // The reading has the row with the view point.
        LocatorKind::Horizon => vec![HORIZON.row(options)],
        _ => vec![
            ISO_CURVATURE.row(options),
            CURVATURE_VALUE.row(options, units),
            SUBDIVISIONS.row(options, units),
        ],
    }
}

impl PartDocument {
    /// The view point that the panel of `command` shows, in cm; `None` when it has none.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert_eq!(doc.locator_view_point("Inspect.Horizon", &[]), Some([0.0; 3]));
    /// assert_eq!(doc.locator_view_point("Inspect.MeasureRadius", &[]), None);
    /// ```
    pub fn locator_view_point(
        &self,
        command: &str,
        options: &[(String, PanelValue)],
    ) -> Option<[f64; 3]> {
        let options = LocatorOptions::shown(options, self.parameters().units());
        let tool = tool_of_command(command)?;
        let has_eye = tool.kind == LocatorKind::Horizon && !options.is_parallel();
        has_eye.then(|| options.vector(EYE))
    }
}
