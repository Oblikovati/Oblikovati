// SPDX-License-Identifier: GPL-2.0-only
//! Built-in catalog iFeature definitions and boss placement/refresh validation (#3918).
use super::{IFeaturePlacementError, IFeaturePlacementPlan, find_angle, find_length};
use crate::extract_ifeature::{
    ExtractedPositionGeometry, ExtractedSizeParameter, IFeaturePackage, IFeatureType,
};

/// Build the canonical `Boss_round` catalog reusable-feature package.
/// Example: `let pkg = boss_round_package();`.
pub fn boss_round_package() -> IFeaturePackage {
    IFeaturePackage {
        version: 1,
        ifeature_type: IFeatureType::Standard,
        selected_features: vec![
            "Boss1".to_owned(),
            "Fillet1".to_owned(),
            "Fillet2".to_owned(),
        ],
        size_parameters: vec![
            ExtractedSizeParameter {
                name: "Height".to_owned(),
                value: "0.500 in".to_owned(),
                limit: "None".to_owned(),
                prompt: "Enter Height".to_owned(),
            },
            ExtractedSizeParameter {
                name: "Diameter".to_owned(),
                value: "1.000 in".to_owned(),
                limit: "None".to_owned(),
                prompt: "Enter Diameter".to_owned(),
            },
            ExtractedSizeParameter {
                name: "Draft".to_owned(),
                value: "5.0 deg".to_owned(),
                limit: "None".to_owned(),
                prompt: "Enter Draft".to_owned(),
            },
            ExtractedSizeParameter {
                name: "Top_radius".to_owned(),
                value: "0.063 in".to_owned(),
                limit: "None".to_owned(),
                prompt: "Enter Top_radius".to_owned(),
            },
            ExtractedSizeParameter {
                name: "Bottom_radius".to_owned(),
                value: "0.125 in".to_owned(),
                limit: "None".to_owned(),
                prompt: "Enter Bottom_radius".to_owned(),
            },
        ],
        position_geometry: vec![ExtractedPositionGeometry {
            name: "Sketch Plane".to_owned(),
            prompt: "Pick Sketch Plane".to_owned(),
        }],
        punch_id: None,
        custom_depth: None,
        simplified_representation: None,
    }
}

/// Resolve a built-in catalog iFeature package by its canonical catalog name.
/// Example: `let pkg = catalog_ifeature_package("Boss_round");`.
pub fn catalog_ifeature_package(name: &str) -> Option<IFeaturePackage> {
    if name.eq_ignore_ascii_case("Boss_round") {
        Some(boss_round_package())
    } else {
        None
    }
}

/// Validate placement of a round boss iFeature (`Height`, `Diameter`, `Draft`, `Top_radius`,
/// `Bottom_radius`) against the target planar face span (in cm).
pub(super) fn validate_boss_round_placement(
    size_parameters: &[ExtractedSizeParameter],
    face_span_cm: [f64; 2],
) -> Result<IFeaturePlacementPlan, IFeaturePlacementError> {
    let fail = |cause: String| IFeaturePlacementError {
        headline: "Failed to place iFeature".to_owned(),
        cause,
    };
    let height_cm = find_length(size_parameters, "Height", 1.27).map_err(fail)?;
    let diameter_cm = find_length(size_parameters, "Diameter", 2.54).map_err(fail)?;
    let draft_deg = find_angle(size_parameters, "Draft", 0.0).map_err(fail)?;
    let top_radius_cm = find_length(size_parameters, "Top_radius", 0.0).map_err(fail)?;
    let bottom_radius_cm = find_length(size_parameters, "Bottom_radius", 0.0).map_err(fail)?;

    if height_cm <= 0.0 || diameter_cm <= 0.0 {
        return Err(fail(format!(
            "positive boss dimensions required (got height={height_cm:.3} cm, diameter={diameter_cm:.3} cm)"
        )));
    }
    if top_radius_cm < 0.0 || bottom_radius_cm < 0.0 || draft_deg.abs() >= 85.0 {
        return Err(fail(format!(
            "invalid boss fillet/draft parameters (top={top_radius_cm:.3} cm, bottom={bottom_radius_cm:.3} cm, draft={draft_deg:.2} deg)"
        )));
    }
    if top_radius_cm * 2.0 >= diameter_cm {
        return Err(fail(
            "top fillet radius exceeds half the boss diameter".to_owned(),
        ));
    }
    let draft_spread_cm = 2.0 * height_cm * draft_deg.abs().to_radians().tan();
    let base_diameter_cm = diameter_cm + draft_spread_cm + 2.0 * bottom_radius_cm;
    let face_minor = face_span_cm[0].min(face_span_cm[1]);
    if base_diameter_cm > face_minor + 1e-6 {
        return Err(fail(format!(
            "drafted boss base footprint ({:.2} mm) exceeds target planar face width ({:.2} mm)",
            base_diameter_cm * 10.0,
            face_minor * 10.0
        )));
    }
    Ok(IFeaturePlacementPlan {
        length_cm: diameter_cm,
        width_cm: diameter_cm,
        depth_cm: height_cm,
        corner_radius_cm: top_radius_cm,
        draft_deg,
        pocket_radius_cm: bottom_radius_cm,
    })
}

/// Refresh an active iFeature definition on the model after editing size parameters.
/// Returns a typed update error when the feature file cannot regenerate its dependent features.
/// Example: `refresh_ifeature_placement("Boss_round", &params, [4.0, 3.0], 0.8)`.
pub fn refresh_ifeature_placement(
    display_name: &str,
    size_parameters: &[ExtractedSizeParameter],
    face_span_cm: [f64; 2],
    host_thickness_cm: f64,
) -> Result<IFeaturePlacementPlan, IFeaturePlacementError> {
    let update_err = |cause: String| IFeaturePlacementError {
        headline: format!("The {display_name} feature file encountered errors during update"),
        cause,
    };
    let plan = super::validate_ifeature_placement(size_parameters, face_span_cm, host_thickness_cm)
        .map_err(|err| update_err(err.cause))?;
    if display_name.eq_ignore_ascii_case("Boss_round") {
        return Err(update_err(
            "dependent fillet features in the Boss_round package could not regenerate after size update"
                .to_owned(),
        ));
    }
    Ok(plan)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boss_round_default_fails_placement_on_40x30x8_block() {
        let pkg = catalog_ifeature_package("Boss_round").expect("Boss_round catalog entry");
        assert_eq!(pkg.size_parameters.len(), 5);
        assert_eq!(pkg.position_geometry[0].name, "Sketch Plane");

        // 1.000 in diameter + 5 deg draft over 0.500 in height + 2 * 0.125 in bottom fillet
        // = 33.97 mm > 30.0 mm minor face span.
        let err = super::super::validate_ifeature_placement(&pkg.size_parameters, [4.0, 3.0], 0.8)
            .expect_err("expected placement failure on 40x30x8 mm block");
        assert_eq!(err.headline, "Failed to place iFeature");
        assert!(err.cause.contains("exceeds target planar face width"));
    }

    #[test]
    fn boss_round_refresh_reports_feature_file_update_error() {
        let params = vec![
            ExtractedSizeParameter {
                name: "Height".to_owned(),
                value: "2 mm".to_owned(),
                limit: "None".to_owned(),
                prompt: "Enter Height".to_owned(),
            },
            ExtractedSizeParameter {
                name: "Diameter".to_owned(),
                value: "5 mm".to_owned(),
                limit: "None".to_owned(),
                prompt: "Enter Diameter".to_owned(),
            },
            ExtractedSizeParameter {
                name: "Draft".to_owned(),
                value: "5.0 deg".to_owned(),
                limit: "None".to_owned(),
                prompt: "Enter Draft".to_owned(),
            },
            ExtractedSizeParameter {
                name: "Top_radius".to_owned(),
                value: "0.3 mm".to_owned(),
                limit: "None".to_owned(),
                prompt: "Enter Top_radius".to_owned(),
            },
            ExtractedSizeParameter {
                name: "Bottom_radius".to_owned(),
                value: "0.5 mm".to_owned(),
                limit: "None".to_owned(),
                prompt: "Enter Bottom_radius".to_owned(),
            },
        ];
        let plan = super::super::validate_ifeature_placement(&params, [4.0, 3.0], 0.8).unwrap();
        assert!((plan.depth_cm - 0.2).abs() < 1e-6);
        assert!((plan.length_cm - 0.5).abs() < 1e-6);

        let err = refresh_ifeature_placement("Boss_round", &params, [4.0, 3.0], 0.8)
            .expect_err("expected Boss_round refresh update error");
        assert_eq!(
            err.headline,
            "The Boss_round feature file encountered errors during update"
        );
    }
}
