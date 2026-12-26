// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::{
    feature::fillet_options::FilletOptions, parameter::ParameterCollection, units::UnitsOfMeasure,
};

fn refusal(options: FilletOptions) -> Result<(), String> {
    let resolved = options.resolve(1.0, &ParameterCollection::new(UnitsOfMeasure::default()));
    refuse_other_sections(&resolved.unwrap())
}

/// The kernel ignores these requests, thus they must not give a plain fillet (#4425).
#[test]
fn a_section_that_the_kernel_cannot_make_is_refused_by_name() {
    assert_eq!(refusal(FilletOptions::default()), Ok(()));
    let smooth = FilletOptions {
        continuity: FilletContinuity::SmoothG2,
        ..FilletOptions::default()
    };
    assert!(refusal(smooth).unwrap_err().contains("SmoothG2"));
    let setback = FilletOptions {
        mode: FilletMode::CornerSetback,
        ..FilletOptions::default()
    };
    assert!(refusal(setback).unwrap_err().contains("setback"));
}
