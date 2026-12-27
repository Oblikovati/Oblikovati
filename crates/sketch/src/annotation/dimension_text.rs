// SPDX-License-Identifier: GPL-2.0-only
//! The text of a dimension, for the display mode of the document and the tolerance of its parameter.

use crate::quantity::{Dimension, Quantity};
use oblikovati_api::types::{
    DIMENSION_DISPLAY_EXPRESSION, DIMENSION_DISPLAY_NAME, DIMENSION_DISPLAY_PRECISE_VALUE,
    DIMENSION_DISPLAY_TOLERANCE, DimensionDisplayType, TOLERANCE_BASIC, TOLERANCE_DEFAULT,
    TOLERANCE_DEVIATION, TOLERANCE_LIMIT_LINEAR, TOLERANCE_LIMITS_FITS_LINEAR,
    TOLERANCE_LIMITS_FITS_SHOW_SIZE, TOLERANCE_LIMITS_FITS_SHOW_TOLERANCE,
    TOLERANCE_LIMITS_FITS_STACKED, TOLERANCE_LIMITS_STACKED, TOLERANCE_MAX, TOLERANCE_MIN,
    TOLERANCE_SYMMETRIC, Tolerance, ToleranceType,
};
use oblikovati_parameters::{ParameterSheet, ParameterState, ParameterVocabulary};

/// The API permits 0 to 8 decimals.
const MAX_DECIMALS: i64 = 8;
/// A parameter that never got a tolerance.
const NO_TOLERANCE: ToleranceType = ToleranceType(0);

fn format_explicit_tolerance(
    tolerance: &Tolerance,
    base: String,
    band: ToleranceBand,
    with_band: bool,
) -> String {
    match tolerance.type_ {
        TOLERANCE_MAX => format!("{base} MAX"),
        TOLERANCE_MIN => format!("{base} MIN"),
        TOLERANCE_SYMMETRIC if with_band => format!("{base} \u{00B1} {}", band.half),
        TOLERANCE_DEVIATION if with_band => format!("{base} {}", band.deviation),
        TOLERANCE_LIMITS_STACKED => format!("{} / {}", band.largest, band.smallest),
        TOLERANCE_LIMIT_LINEAR => format!("{} - {}", band.smallest, band.largest),
        _ => format_fit_tolerance(tolerance, base, band),
    }
}

fn format_fit_tolerance(tolerance: &Tolerance, base: String, band: ToleranceBand) -> String {
    match tolerance.type_ {
        TOLERANCE_LIMITS_FITS_STACKED | TOLERANCE_LIMITS_FITS_LINEAR => {
            format!("{base} {}", fit_class(tolerance))
        }
        TOLERANCE_LIMITS_FITS_SHOW_TOLERANCE => {
            format!("{base} {} {}", fit_class(tolerance), band.deviation)
        }
        TOLERANCE_LIMITS_FITS_SHOW_SIZE => {
            format!(
                "{base} {} {} / {}",
                fit_class(tolerance),
                band.largest,
                band.smallest
            )
        }
        _ => base,
    }
}

/// What the window writes, and if the text has the frame of a basic dimension.
#[derive(Debug, PartialEq)]
pub(super) struct DimensionText {
    pub text: String,
    pub basic_box: bool,
}

/// One dimension with everything that its text depends on.
pub(super) struct DimensionReading<'a> {
    pub parameters: &'a ParameterSheet,
    pub state: &'a ParameterState<u64>,
    pub measured: Quantity,
    /// The source text as an editor shows it.
    pub expression: &'a str,
    pub has_drivers: bool,
}

impl DimensionReading<'_> {
    pub(super) fn text(&self, driven: bool) -> Result<DimensionText, String> {
        if driven {
            return self.driven_text().map(plain);
        }
        self.driving_text()
    }

    pub(super) fn unit(&self) -> String {
        if self.is_angle() {
            return "\u{00B0}".into();
        }
        let units = self.parameters.units();
        units.preferred_name(self.measured.dimension).to_owned()
    }

    /// A driven dimension shows its measured value in parentheses.
    fn driven_text(&self) -> Result<String, String> {
        let units = self.parameters.units();
        let shown = units.format_display(self.measured);
        let value = self.short_value(&shown.map_err(|cause| cause.to_string())?);
        let name = &self.state.name;
        Ok(match self.display_mode() {
            DIMENSION_DISPLAY_NAME => format!("({name})"),
            DIMENSION_DISPLAY_EXPRESSION => format!("({name} = {value})"),
            DIMENSION_DISPLAY_PRECISE_VALUE => format!("({})", self.precise_value()?),
            _ => format!("({value})"),
        })
    }

    fn driving_text(&self) -> Result<DimensionText, String> {
        let name = &self.state.name;
        let text = match self.display_mode() {
            DIMENSION_DISPLAY_NAME => name.clone(),
            DIMENSION_DISPLAY_EXPRESSION => {
                self.with_formula_sign(format!("{name} = {}", self.expression))
            }
            DIMENSION_DISPLAY_PRECISE_VALUE => self.precise_value()?,
            _ => return Ok(self.toleranced_text()),
        };
        Ok(plain(text))
    }

    /// The label writes the unit beside the value, thus a length has only its number here.
    fn short_value(&self, shown: &str) -> String {
        if self.is_angle() {
            return format!("{:.2}", self.measured.value.to_degrees());
        }
        let number = shown.split_whitespace().next().unwrap_or(shown);
        without_end_zeros(number.to_owned())
    }

    fn toleranced_text(&self) -> DimensionText {
        let tolerance = &self.state.tolerance;
        let nominal = self.state.current_value().unwrap_or(self.measured);
        let base = self.number(self.displayed(nominal.value));
        if tolerance.type_ == TOLERANCE_BASIC {
            return DimensionText {
                text: base,
                basic_box: true,
            };
        }
        let band = ToleranceBand::of(self, tolerance, nominal);
        let with_band = self.display_mode() == DIMENSION_DISPLAY_TOLERANCE;
        plain(self.format_tolerance_body(tolerance, base, band, with_band))
    }

    fn format_tolerance_body(
        &self,
        tolerance: &Tolerance,
        base: String,
        band: ToleranceBand,
        with_band: bool,
    ) -> String {
        match tolerance.type_ {
            TOLERANCE_DEFAULT | NO_TOLERANCE if with_band => {
                self.with_formula_sign(self.with_standard_tolerance(base))
            }
            TOLERANCE_DEFAULT | NO_TOLERANCE => self.with_formula_sign(base),
            _ => format_explicit_tolerance(tolerance, base, band, with_band),
        }
    }

    fn with_standard_tolerance(&self, base: String) -> String {
        let Some(row) = self.standard_tolerance_row() else {
            return base;
        };
        let size = row
            .split_whitespace()
            .next()
            .and_then(|s| s.parse::<f64>().ok());
        format!(
            "{base} \u{00B1} {}",
            size.map_or(row.clone(), |s| self.number(s))
        )
    }

    fn standard_tolerance_row(&self) -> Option<String> {
        let settings = self.parameters.settings();
        if !settings.use_standard_tolerances {
            return None;
        }
        let rows = if self.is_angle() {
            &settings.angular_standard_tolerance
        } else {
            &settings.linear_standard_tolerance
        };
        ParameterVocabulary::standard_tolerance_for_precision(rows, self.decimals() as i64)
    }

    /// The sign tells the user that the value follows another parameter. A calculation with
    /// numbers only, such as `2 mm * 6 ul`, follows nothing.
    fn with_formula_sign(&self, text: String) -> String {
        if self.has_drivers {
            return format!("fx:{text}");
        }
        text
    }

    fn precise_value(&self) -> Result<String, String> {
        let precise = self.parameters.units().format_precise(self.measured);
        let precise = precise.map_err(|cause| cause.to_string())?;
        let unit = self
            .parameters
            .units()
            .preferred_name(self.measured.dimension);
        let number = precise.strip_suffix(unit).unwrap_or(&precise);
        Ok(number.trim_end().to_owned())
    }

    fn display_mode(&self) -> DimensionDisplayType {
        self.parameters.settings().dimension_display_type
    }

    fn is_angle(&self) -> bool {
        self.measured.dimension == Dimension::Angle
    }

    fn decimals(&self) -> usize {
        let settings = self.parameters.settings();
        let own = self.state.annotations.precision;
        let decimals = match (own > 0, self.is_angle()) {
            (true, _) => own,
            (false, true) => settings.angular_dimension_precision,
            (false, false) => settings.linear_dimension_precision,
        };
        decimals.clamp(0, MAX_DECIMALS) as usize
    }

    fn displayed(&self, working: f64) -> f64 {
        if self.is_angle() {
            return working.to_degrees();
        }
        let quantity = Quantity::new(working, self.measured.dimension);
        self.parameters.units().to_preferred(quantity)
    }

    /// An angle keeps its zeros; a length does not.
    fn number(&self, value: f64) -> String {
        let fixed = format!("{value:.*}", self.decimals());
        let fixed = match fixed.strip_prefix('-') {
            Some(size) if size.chars().all(|c| matches!(c, '0' | '.')) => size.to_owned(),
            _ => fixed,
        };
        if self.is_angle() {
            return fixed;
        }
        without_end_zeros(fixed)
    }

    fn signed(&self, working: f64) -> String {
        let number = self.number(self.displayed(working));
        if number.starts_with('-') {
            return number;
        }
        format!("+{number}")
    }
}

/// The texts of the tolerance zone of one parameter.
struct ToleranceBand {
    half: String,
    deviation: String,
    largest: String,
    smallest: String,
}

impl ToleranceBand {
    fn of(reading: &DimensionReading<'_>, tolerance: &Tolerance, nominal: Quantity) -> Self {
        let (upper, lower) = (tolerance.upper, tolerance.lower);
        let limit = |offset: f64| reading.number(reading.displayed(nominal.value + offset));
        Self {
            half: reading.number(reading.displayed(upper.abs())),
            deviation: format!("{} / {}", reading.signed(upper), reading.signed(lower)),
            largest: limit(upper),
            smallest: limit(lower),
        }
    }
}

fn plain(text: String) -> DimensionText {
    DimensionText {
        text,
        basic_box: false,
    }
}

fn fit_class(tolerance: &Tolerance) -> String {
    let classes = [&tolerance.hole_tolerance, &tolerance.shaft_tolerance];
    let classes: Vec<&str> = classes
        .into_iter()
        .map(String::as_str)
        .filter(|class| !class.is_empty())
        .collect();
    classes.join("/")
}

fn without_end_zeros(number: String) -> String {
    if !number.contains('.') {
        return number;
    }
    number
        .trim_end_matches('0')
        .trim_end_matches('.')
        .to_owned()
}
