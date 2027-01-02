// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::{
    feature::fillet_options::FilletOptions, parameter::ParameterCollection, units::UnitsOfMeasure,
};

fn law_for(options: FilletOptions) -> Result<SectionLaw, String> {
    options.validate()?;
    let resolved = options.resolve(1.0, &ParameterCollection::new(UnitsOfMeasure::default()))?;
    section_law(&resolved)
}

/// Section laws map cleanly to Martensite `SectionLaw`, and invalid combinations are refused (#4425).
#[test]
fn fillet_section_laws_map_and_validate() {
    assert_eq!(law_for(FilletOptions::default()), Ok(SectionLaw::Circular));
    let smooth = FilletOptions {
        continuity: FilletContinuity::SmoothG2,
        ..FilletOptions::default()
    };
    assert_eq!(law_for(smooth), Ok(SectionLaw::CurvatureContinuous));
    let conic = FilletOptions {
        conic_rho: Some(0.5),
        ..FilletOptions::default()
    };
    assert!(!law_for(conic).unwrap().is_circular());
    let bad_rho = FilletOptions {
        conic_rho: Some(1.2),
        ..FilletOptions::default()
    };
    assert!(law_for(bad_rho).unwrap_err().contains("conic rho"));
    let both = FilletOptions {
        continuity: FilletContinuity::SmoothG2,
        conic_rho: Some(0.5),
        ..FilletOptions::default()
    };
    assert!(law_for(both).unwrap_err().contains("SmoothG2"));
}
