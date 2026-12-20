// SPDX-License-Identifier: GPL-2.0-only

use Dimension::*;
use oblikovati_foundation::{Dimension, Quantity};
use oblikovati_foundation::{UnitError, UnitsOfMeasure};

// Expected physical values use metres, square metres and cubic metres, independent
// of the production registry's centimetre factors.
const PHYSICAL_UNITS: [(&str, Dimension, f64); 26] = [
    ("pm", Length, 1e-12),
    ("nm", Length, 1e-9),
    ("um", Length, 1e-6),
    ("µm", Length, 1e-6),
    ("mm", Length, 0.001),
    ("cm", Length, 0.01),
    ("m", Length, 1.0),
    ("km", Length, 1000.0),
    ("in", Length, 0.0254),
    ("ft", Length, 0.3048),
    ("rad", Angle, 1.0),
    ("deg", Angle, std::f64::consts::TAU / 360.0),
    ("mm^2", Area, 1e-6),
    ("cm^2", Area, 1e-4),
    ("m^2", Area, 1.0),
    ("mm^3", Volume, 1e-9),
    ("cm^3", Volume, 1e-6),
    ("m^3", Volume, 1.0),
    ("l", Volume, 0.001),
    ("kg", Mass, 1.0),
    ("g", Mass, 0.001),
    ("lb", Mass, 0.45359237),
    ("s", Time, 1.0),
    ("ms", Time, 0.001),
    ("min", Time, 60.0),
    ("hr", Time, 3600.0),
];

fn assert_numeric_close(actual: f64, expected: f64) {
    let relative_error = ((actual - expected) / expected).abs();
    assert!(
        relative_error <= 8.0 * f64::EPSILON,
        "{actual} != {expected}: {relative_error}"
    );
}

fn physical_value(quantity: Quantity, scale: f64) -> f64 {
    let exponent = match quantity.dimension {
        Length => 1,
        Area => 2,
        Volume => 3,
        _ => 0,
    };
    quantity.value * (scale / 100.0).powi(exponent)
}

#[test]
fn all_registered_units_retain_physical_meaning_at_all_working_scales() {
    for scale in [1.0, 1e-10, 1e-4, 1e5] {
        let units = UnitsOfMeasure::default().with_working_scale(scale).unwrap();
        for (name, dimension, expected) in PHYSICAL_UNITS {
            let quantity = units.parse(&format!("1 {name}"), Text).unwrap();
            assert_eq!(quantity.dimension, dimension);
            assert_numeric_close(physical_value(quantity, scale), expected);
        }
    }
}

#[test]
fn every_preference_round_trips_and_explicit_suffix_overrides_it() {
    for (name, dimension, _) in PHYSICAL_UNITS {
        let mut units = UnitsOfMeasure::default().centered_on_length("µm").unwrap();
        units.set_preferred(dimension, name).unwrap();
        assert_eq!(units.preferred_name(dimension), name);
        let quantity = units.from_preferred(3.75, dimension);
        assert_numeric_close(units.to_preferred(quantity), 3.75);
        assert_eq!(units.parse("3.75", dimension).unwrap(), quantity);
        assert_eq!(units.parse("2 cm", dimension).unwrap().dimension, Length);
    }
}

#[test]
fn default_storage_and_preference_edits_are_independent() {
    let original = UnitsOfMeasure::default();
    let mut copy = original.clone();
    let stored = original.parse("25", Length).unwrap();
    copy.set_preferred(Length, "cm").unwrap();
    assert_eq!(original.working_scale(), 1.0);
    assert_eq!(original.preferred_name(Length), "mm");
    assert_eq!(stored, Quantity::new(2.5, Length));
    assert_eq!(copy.to_preferred(stored), 2.5);
    assert_eq!(original.to_preferred(stored), 25.0);
    assert_eq!(copy.working_scale(), original.working_scale());
}

#[test]
fn categories_without_units_keep_bare_values() {
    let units = UnitsOfMeasure::default().centered_on_length("km").unwrap();
    for dimension in [Unitless, Boolean, Text] {
        assert_eq!(units.preferred_name(dimension), "");
        let quantity = units.parse("7.25", dimension).unwrap();
        assert_eq!(quantity, Quantity::new(7.25, dimension));
        assert_eq!(units.to_preferred(quantity), 7.25);
    }
}

#[test]
fn new_document_recommendation_preserves_conditioning_policy() {
    for name in ["mm", "cm", "m", "in", "ft"] {
        assert_eq!(UnitsOfMeasure::recommended_scale(name).unwrap(), 1.0);
    }
    for (name, expected) in [
        ("pm", 1e-10),
        ("nm", 1e-7),
        ("µm", 1e-4),
        ("um", 1e-4),
        ("km", 1e5),
    ] {
        assert_eq!(UnitsOfMeasure::recommended_scale(name).unwrap(), expected);
        let units = UnitsOfMeasure::default().centered_on_length(name).unwrap();
        assert_eq!(units.working_scale(), expected);
        assert_numeric_close(
            units.parse(&format!("5 {name}"), Length).unwrap().value,
            5.0,
        );
    }
}

#[test]
fn bad_scales_cannot_enter_a_conversion_context() {
    for scale in [
        0.0,
        -0.0,
        -1.0,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::MIN_POSITIVE,
        f64::MAX,
    ] {
        let error = UnitsOfMeasure::default()
            .with_working_scale(scale)
            .unwrap_err();
        assert!(matches!(error, UnitError::InvalidScale(_)));
        assert!(error.to_string().contains("expected positive finite"));
        assert!(error.to_string().contains(&scale.to_string()));
    }
}

#[test]
fn invalid_preferences_are_atomic_and_name_the_expected_category() {
    let mut units = UnitsOfMeasure::default();
    let before = units.clone();
    let error = units.set_preferred(Length, "deg").unwrap_err();
    assert_eq!(
        error,
        UnitError::WrongCategory {
            name: "deg".into(),
            expected: Length
        }
    );
    assert!(error.to_string().contains("expected a registered Length"));
    assert!(units.set_preferred(Length, "furlong").is_err());
    assert!(units.set_preferred(Text, "cm").is_err());
    assert!(UnitsOfMeasure::recommended_scale("deg").is_err());
    assert!(units.clone().centered_on_length("bad").is_err());
    assert_eq!(units, before);
}

#[test]
fn literal_scanner_accepts_whitespace_signs_and_exponents() {
    let units = UnitsOfMeasure::default();
    for (input, expected) in [
        ("25mm", 2.5),
        ("\u{2003}-5 mm\t", -0.5),
        ("1.5e2 mm", 15.0),
        ("+2E-1m", 20.0),
        (".5cm", 0.5),
        ("1.cm", 1.0),
    ] {
        assert_eq!(
            units.parse(input, Text).unwrap(),
            Quantity::new(expected, Length)
        );
    }
    let zero = units.parse("-0 cm", Length).unwrap();
    assert_eq!(zero.value.to_bits(), (-0.0_f64).to_bits());
}

const MALFORMED_LITERALS: [&str; 19] = [
    "",
    " ",
    "abc",
    "µm",
    ".",
    "1..2",
    "1e",
    "1e+",
    "1+2",
    "--2",
    "NaN",
    "inf",
    "1e999",
    "0x1p2",
    "1_mm",
    "12 furlong",
    "2 MM",
    "2μm",
    "💠",
];

#[test]
fn malformed_literals_are_errors_without_panics() {
    let units = UnitsOfMeasure::default();
    for input in MALFORMED_LITERALS {
        let error = units.parse(input, Length).unwrap_err();
        assert!(error.to_string().contains("expected"));
    }
    assert_eq!(
        units.parse("1e", Length).unwrap_err(),
        UnitError::InvalidNumber("1e".into())
    );
    assert_eq!(
        units.parse("12 furlong", Length).unwrap_err(),
        UnitError::UnknownUnit("furlong".into())
    );
}

#[test]
fn named_conversion_checks_every_registered_pair_against_physical_factors() {
    use oblikovati_foundation::{convert_value, unit_category};
    for (from, category, factor) in PHYSICAL_UNITS {
        assert_eq!(unit_category(from).unwrap(), category);
        for (to, target_category, target_factor) in PHYSICAL_UNITS {
            let converted = convert_value(2.5, from, to);
            if category == target_category {
                assert_numeric_close(converted.unwrap(), 2.5 * factor / target_factor);
            } else {
                assert!(converted.is_err(), "{from} to {to}");
            }
        }
    }
}

#[test]
fn unit_services_reject_unknown_names_and_report_offending_conversions() {
    use oblikovati_foundation::{convert_value, unit_category};
    for name in ["", "furlong", "MM", " mm", "m^4"] {
        assert!(
            unit_category(name)
                .unwrap_err()
                .to_string()
                .contains(&format!("{name:?}"))
        );
        assert!(convert_value(1.0, name, "mm").is_err());
        assert!(convert_value(1.0, "mm", name).is_err());
    }
    let error = convert_value(7.0, "mm", "deg").unwrap_err().to_string();
    for fragment in ["7", "mm", "deg", "expected", "same dimension"] {
        assert!(error.contains(fragment), "{error}");
    }
}

#[test]
fn conversion_preserves_signed_zero_and_refuses_nonfinite_results() {
    use oblikovati_foundation::convert_value;
    assert_eq!(
        convert_value(-0.0, "in", "cm").unwrap().to_bits(),
        (-0.0_f64).to_bits()
    );
    assert_eq!(convert_value(1.0, "in", "cm").unwrap(), 2.54);
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, f64::MAX] {
        let error = convert_value(value, "km", "pm").unwrap_err().to_string();
        assert!(error.contains(&value.to_string()), "{error}");
        assert!(error.contains("finite"));
    }
}

#[test]
fn diagnostic_category_names_match_go_without_guessing_aliases() {
    use oblikovati_foundation::parse_category;
    for (name, expected) in [
        ("unitless", Unitless),
        ("length", Length),
        ("angle", Angle),
        ("area", Area),
        ("volume", Volume),
        ("mass", Mass),
        ("time", Time),
        ("boolean", Boolean),
        ("text", Text),
    ] {
        assert_eq!(parse_category(name), Some(expected));
    }
    for invalid in ["", "Length", "mm", "length ", "number"] {
        assert_eq!(parse_category(invalid), None);
    }
}

#[test]
fn parse_working_or_returns_fallback_for_blank_input() {
    let units = UnitsOfMeasure::default();
    for blank in ["", " ", "\t\n\r "] {
        assert_eq!(units.parse_working_or(blank, Length, 4.25).unwrap(), 4.25);
        assert_eq!(units.parse_working_or(blank, Angle, -1.5).unwrap(), -1.5);
    }
}

#[test]
fn parse_working_or_rejects_wrong_category_with_input_and_expected() {
    let units = UnitsOfMeasure::default();
    let len_err = units.parse_working_or(" 90 deg ", Length, 1.0).unwrap_err();
    assert_eq!(
        len_err,
        UnitError::WrongCategory {
            name: "90 deg".into(),
            expected: Length,
        }
    );
    let ang_err = units.parse_working_or("10 mm", Angle, 0.0).unwrap_err();
    assert_eq!(
        ang_err,
        UnitError::WrongCategory {
            name: "10 mm".into(),
            expected: Angle,
        }
    );
}

#[test]
fn parse_working_or_scales_preferred_and_explicit_units_to_working() {
    let mut units = UnitsOfMeasure::default();
    units.set_preferred(Length, "in").unwrap();
    units.set_preferred(Angle, "deg").unwrap();
    assert_numeric_close(units.parse_working_or("1", Length, 0.0).unwrap(), 2.54);
    assert_numeric_close(
        units.parse_working_or("90", Angle, 0.0).unwrap(),
        std::f64::consts::FRAC_PI_2,
    );
    assert_numeric_close(units.parse_working_or("10 mm", Length, 0.0).unwrap(), 1.0);
    assert_numeric_close(units.parse_working_or("1 rad", Angle, 0.0).unwrap(), 1.0);
}

#[test]
fn parse_working_or_rejects_non_finite_and_overflowing_inputs() {
    let units = UnitsOfMeasure::default();
    for raw in ["NaN", "inf", "-inf", "1e308 km"] {
        assert_eq!(
            units.parse_working_or(raw, Length, 1.0).unwrap_err(),
            UnitError::InvalidNumber(raw.into())
        );
    }
}

#[test]
fn parse_working_or_rejects_non_finite_fallback_on_blank_input() {
    let units = UnitsOfMeasure::default();
    for fallback in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        for blank in ["", " \t\n "] {
            assert_eq!(
                units.parse_working_or(blank, Length, fallback).unwrap_err(),
                UnitError::InvalidNumber(fallback.to_string())
            );
        }
    }
}
