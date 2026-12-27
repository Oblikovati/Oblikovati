// SPDX-License-Identifier: GPL-2.0-only
//! The values of the Dimension Settings page that the user did not apply yet.

use super::types::{GuiDimensionChange, GuiDimensionProperties};
use oblikovati_api::types::{
    MODEL_VALUE_NOMINAL, ModelValueType, TOLERANCE_DEFAULT, TOLERANCE_DEVIATION,
    TOLERANCE_LIMIT_LINEAR, TOLERANCE_LIMITS_FITS_SHOW_SIZE, TOLERANCE_LIMITS_STACKED,
    TOLERANCE_SYMMETRIC, Tolerance, ToleranceType,
};
use oblikovati_foundation::ToleranceFormat;

/// A list shows this when a fit has no class for the hole or for the shaft.
pub(super) const NO_CLASS: &str = "N/A";
const FIRST_HOLE: &str = "H7";
const MILLIMETERS_PER_WORKING_UNIT: f64 = 10.0;

/// One limit of the tolerance zone, as the field shows it.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Bound {
    pub(super) text: String,
    pub(super) negative: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct DimensionDraft {
    pub(super) name: String,
    pub(super) precision: i64,
    pub(super) kind: ToleranceType,
    pub(super) upper: Bound,
    pub(super) lower: Bound,
    pub(super) hole: String,
    pub(super) shaft: String,
    pub(super) evaluated: ModelValueType,
    pub(super) dirty: bool,
}

pub(super) fn is_fit(kind: ToleranceType) -> bool {
    ToleranceFormat::is_fit_tolerance(kind)
}

/// These types show the largest and the smallest size, not the distances from the nominal size.
fn shows_sizes(kind: ToleranceType) -> bool {
    is_limits(kind) || kind == TOLERANCE_LIMITS_FITS_SHOW_SIZE
}

fn is_limits(kind: ToleranceType) -> bool {
    matches!(kind, TOLERANCE_LIMITS_STACKED | TOLERANCE_LIMIT_LINEAR)
}

/// A document without a tolerance type or an evaluated size has the first one of the list.
fn or_default<T: Copy + PartialEq + Default>(stored: T, first: T) -> T {
    if stored == T::default() {
        first
    } else {
        stored
    }
}

fn class_or_none(class: &str) -> String {
    if class.is_empty() { NO_CLASS } else { class }.to_owned()
}

impl DimensionDraft {
    pub(super) fn of(shown: &GuiDimensionProperties) -> Self {
        let mut draft = Self {
            name: shown.name.clone(),
            precision: shown.precision,
            kind: or_default(shown.tolerance.type_, TOLERANCE_DEFAULT),
            hole: class_or_none(&shown.tolerance.hole_tolerance),
            shaft: class_or_none(&shown.tolerance.shaft_tolerance),
            evaluated: or_default(shown.evaluated, MODEL_VALUE_NOMINAL),
            ..Self::default()
        };
        draft.show_bounds(shown, [shown.tolerance.upper, shown.tolerance.lower]);
        draft
    }

    /// The document has the values now. The fields of a standard tolerance that is not valid
    /// for the new decimals stay until the window opens again.
    pub(super) fn applied(&mut self, shown: &GuiDimensionProperties) {
        let bounds = [self.upper.clone(), self.lower.clone()];
        *self = Self::of(shown);
        if self.kind == TOLERANCE_DEFAULT && self.standard(shown).is_none() {
            [self.upper, self.lower] = bounds;
        }
    }

    pub(super) fn upper_enabled(&self) -> bool {
        self.kind == TOLERANCE_SYMMETRIC || self.lower_enabled()
    }

    pub(super) fn lower_enabled(&self) -> bool {
        self.kind == TOLERANCE_DEVIATION || is_limits(self.kind)
    }

    pub(super) fn has_signs(&self) -> bool {
        self.kind == TOLERANCE_DEVIATION || is_fit(self.kind)
    }

    pub(super) fn choose_kind(&mut self, kind: ToleranceType, shown: &GuiDimensionProperties) {
        self.kind = kind;
        self.dirty = true;
        if !is_fit(kind) {
            return self.show_bounds(shown, [shown.tolerance.upper, shown.tolerance.lower]);
        }
        if self.hole == NO_CLASS && self.shaft == NO_CLASS {
            self.hole = FIRST_HOLE.into();
        }
        self.show_fit(shown);
    }

    /// The class of the hole or of the shaft gives the zone, never both.
    pub(super) fn choose_hole(&mut self, class: &str, shown: &GuiDimensionProperties) {
        self.hole = class.to_owned();
        if class != NO_CLASS {
            self.shaft = NO_CLASS.into();
        }
        self.dirty = true;
        self.show_fit(shown);
    }

    pub(super) fn choose_shaft(&mut self, class: &str, shown: &GuiDimensionProperties) {
        self.shaft = class.to_owned();
        if class != NO_CLASS {
            self.hole = NO_CLASS.into();
        }
        self.dirty = true;
        self.show_fit(shown);
    }

    pub(super) fn typed_upper(&mut self) {
        if self.kind == TOLERANCE_SYMMETRIC {
            self.lower.text.clone_from(&self.upper.text);
        }
        self.dirty = true;
    }

    /// The size in the Value field; it changes with Apply only.
    pub(super) fn value_text(&self, shown: &GuiDimensionProperties) -> String {
        let decimals = shown.decimals(self.precision);
        let sizes = TOLERANCE_LIMITS_FITS_SHOW_SIZE;
        // The size limits show the largest size before Apply (dimension-edit-20).
        let offset = if self.kind == sizes && shown.tolerance.type_ != sizes {
            shown.tolerance.upper
        } else {
            ToleranceFormat::tolerance_offset(&shown.tolerance, shown.evaluated)
        };
        shown.full_text(shown.nominal + offset, decimals)
    }

    /// The change for the document; `None` when a field that the user can edit has no number.
    pub(super) fn change(&self, shown: &GuiDimensionProperties) -> Option<GuiDimensionChange> {
        Some(GuiDimensionChange {
            name: self.name.trim().to_owned(),
            precision: self.precision,
            tolerance: self.tolerance(shown)?,
            evaluated: self.evaluated,
        })
    }

    fn tolerance(&self, shown: &GuiDimensionProperties) -> Option<Tolerance> {
        if is_fit(self.kind) {
            return self.fit(shown);
        }
        let mut tolerance = Tolerance {
            type_: self.kind,
            ..Tolerance::default()
        };
        if self.kind == TOLERANCE_SYMMETRIC {
            tolerance.upper = shown.number(&self.upper.text)?.abs();
            tolerance.lower = -tolerance.upper;
        } else if self.kind == TOLERANCE_DEVIATION {
            tolerance.upper = signed(&self.upper, shown)?;
            tolerance.lower = signed(&self.lower, shown)?;
        } else if is_limits(self.kind) {
            tolerance.upper = shown.number(&self.upper.text)? - shown.nominal;
            tolerance.lower = shown.number(&self.lower.text)? - shown.nominal;
        }
        Some(tolerance)
    }

    fn fit(&self, shown: &GuiDimensionProperties) -> Option<Tolerance> {
        let class = |class: &str| if class == NO_CLASS { "" } else { class }.to_owned();
        let (hole, shaft) = (class(&self.hole), class(&self.shaft));
        let nominal = shown.nominal * shown.millimeters / MILLIMETERS_PER_WORKING_UNIT;
        let zone = ToleranceFormat::resolve_fit_tolerance(nominal, 1.0, &hole, &shaft).ok()?;
        let shown_size = |size: f64| size * MILLIMETERS_PER_WORKING_UNIT / shown.millimeters;
        Some(Tolerance {
            type_: self.kind,
            upper: shown_size(zone.upper),
            lower: shown_size(zone.lower),
            ..zone
        })
    }

    fn show_fit(&mut self, shown: &GuiDimensionProperties) {
        let zone = self.fit(shown).unwrap_or_default();
        self.show_bounds(shown, [zone.upper, zone.lower]);
    }

    fn standard(&self, shown: &GuiDimensionProperties) -> Option<f64> {
        let settings = &shown.settings;
        if !settings.use_standard_tolerances {
            return None;
        }
        let rows = if shown.is_angle {
            &settings.angular_standard_tolerance
        } else {
            &settings.linear_standard_tolerance
        };
        let decimals = shown.decimals(self.precision) as i64;
        let row = ToleranceFormat::standard_tolerance_for_precision(rows, decimals)?;
        shown.number(&row)
    }

    fn show_bounds(&mut self, shown: &GuiDimensionProperties, zone: [f64; 2]) {
        // A standard tolerance has the decimals of the document (dimension-edit-43).
        let is_standard = self.kind == TOLERANCE_DEFAULT;
        let decimals = shown.decimals(if is_standard { 0 } else { self.precision });
        let zone = match self.kind {
            TOLERANCE_DEFAULT => [self.standard(shown).unwrap_or(0.0); 2],
            TOLERANCE_SYMMETRIC => [zone[0].abs(); 2],
            kind if shows_sizes(kind) => zone.map(|offset| shown.nominal + offset),
            kind if kind == TOLERANCE_DEVIATION || is_fit(kind) => zone,
            _ => [0.0; 2],
        };
        let has_sign = self.has_signs() && !shows_sizes(self.kind);
        [self.upper, self.lower] = zone.map(|size| Bound {
            text: shown.text(if has_sign { size.abs() } else { size }, decimals),
            negative: has_sign && size < 0.0,
        });
    }
}

fn signed(bound: &Bound, shown: &GuiDimensionProperties) -> Option<f64> {
    let size = shown.number(&bound.text)?.abs();
    Some(if bound.negative { -size } else { size })
}
