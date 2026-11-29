// SPDX-License-Identifier: GPL-2.0-only
//! Typed Insert iFeature `.oif` package loading, preview metadata, and placement validation (#3918).
#[path = "insert_ifeature_catalog.rs"]
mod catalog;
pub use catalog::{boss_round_package, catalog_ifeature_package, refresh_ifeature_placement};

use crate::extract_ifeature::{
    ExtractedPositionGeometry, ExtractedSizeParameter, IFeaturePackage, IFeatureType,
};
use std::path::Path;

/// Parsed preview metadata for an `.oif` reusable-feature file shown in the Insert iFeature picker.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IFeatureFilePreview {
    pub filename: String,
    pub display_name: String,
    pub package: IFeaturePackage,
}

/// Validated pocket dimensions derived from an iFeature's size parameters (in centimeters/degrees).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IFeaturePlacementPlan {
    pub length_cm: f64,
    pub width_cm: f64,
    pub depth_cm: f64,
    pub corner_radius_cm: f64,
    pub draft_deg: f64,
    pub pocket_radius_cm: f64,
}

/// Typed placement failure returned when an iFeature cannot be placed on the selected face.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IFeaturePlacementError {
    pub headline: String,
    pub cause: String,
}

impl std::fmt::Display for IFeaturePlacementError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.headline, self.cause)
    }
}

/// Build the canonical `Pocket_rectangular_2_fillets` reusable-feature package.
/// Example: `let pkg = pocket_rectangular_2_fillets_package();`.
pub fn pocket_rectangular_2_fillets_package() -> IFeaturePackage {
    IFeaturePackage {
        version: 1,
        ifeature_type: IFeatureType::Standard,
        selected_features: vec![
            "Pocket1".to_owned(),
            "Fillet1".to_owned(),
            "Fillet2".to_owned(),
        ],
        size_parameters: vec![
            ExtractedSizeParameter {
                name: "Length".to_owned(),
                value: "1.500 in".to_owned(),
                limit: "None".to_owned(),
                prompt: "Enter Length".to_owned(),
            },
            ExtractedSizeParameter {
                name: "Width".to_owned(),
                value: "0.750 in".to_owned(),
                limit: "None".to_owned(),
                prompt: "Enter Width".to_owned(),
            },
            ExtractedSizeParameter {
                name: "Depth".to_owned(),
                value: "0.500 in".to_owned(),
                limit: "None".to_owned(),
                prompt: "Enter Depth".to_owned(),
            },
            ExtractedSizeParameter {
                name: "Radius_corner".to_owned(),
                value: "0.250 in".to_owned(),
                limit: "None".to_owned(),
                prompt: "Enter Radius_corner".to_owned(),
            },
            ExtractedSizeParameter {
                name: "Draft".to_owned(),
                value: "5.0 deg".to_owned(),
                limit: "None".to_owned(),
                prompt: "Enter Draft".to_owned(),
            },
            ExtractedSizeParameter {
                name: "Radius_pocket".to_owned(),
                value: "0.063 in".to_owned(),
                limit: "None".to_owned(),
                prompt: "Enter Radius_pocket".to_owned(),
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

/// Read and validate a reusable `.oif` iFeature package from disk.
/// Example: `read_ifeature_file(Path::new("Pocket_rectangular_2_fillets.oif"))?`.
pub fn read_ifeature_file(path: &Path) -> Result<IFeaturePackage, String> {
    let raw = std::fs::read_to_string(path)
        .map_err(|cause| format!("insert iFeature read {}: {cause}", path.display()))?;
    let package: IFeaturePackage = serde_json::from_str(&raw)
        .map_err(|cause| format!("insert iFeature parse {}: {cause}", path.display()))?;
    if package.version == 0 {
        return Err(format!(
            "insert iFeature {}: expected package version >= 1, found 0",
            path.display()
        ));
    }
    if package.selected_features.is_empty() {
        return Err(format!(
            "insert iFeature {}: expected at least one feature in package",
            path.display()
        ));
    }
    Ok(package)
}

/// Inspect an `.oif` file to populate the Insert iFeature Open dialog filename and preview.
/// Example: `inspect_ifeature_preview(Path::new("Pocket_rectangular_2_fillets.oif"))?`.
pub fn inspect_ifeature_preview(path: &Path) -> Result<IFeatureFilePreview, String> {
    let package = read_ifeature_file(path)?;
    let filename = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.display().to_string());
    let display_name = path
        .file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .unwrap_or_else(|| filename.clone());
    Ok(IFeatureFilePreview {
        filename,
        display_name,
        package,
    })
}

/// Parse a length expression (`in`, `mm`, `cm`, `m`, or bare cm) into centimeters.
/// Example: `parse_ifeature_length_cm("1.500 in")?`.
pub fn parse_ifeature_length_cm(raw: &str) -> Result<f64, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(format!(
            "iFeature length {raw:?}: expected a positive length with unit (e.g. \"1.500 in\")"
        ));
    }
    let (num_str, unit) = split_number_and_unit(trimmed);
    let value = num_str.parse::<f64>().map_err(|_| {
        format!("iFeature length {raw:?}: expected numeric value before unit {unit:?}")
    })?;
    if !value.is_finite() {
        return Err(format!("iFeature length {raw:?}: expected finite number"));
    }
    let factor = match unit.to_ascii_lowercase().as_str() {
        "" | "cm" => 1.0,
        "mm" => 0.1,
        "m" => 100.0,
        "in" | "inch" | "inches" | "\"" => 2.54,
        "ft" | "foot" | "feet" => 30.48,
        other => {
            return Err(format!(
                "iFeature length {raw:?}: unsupported unit {other:?}, expected in/mm/cm/m"
            ));
        }
    };
    Ok(value * factor)
}

/// Parse an angle expression (`deg`, `degrees`, `rad`, or bare degrees) into degrees.
/// Example: `parse_ifeature_angle_deg("5.0 deg")?`.
pub fn parse_ifeature_angle_deg(raw: &str) -> Result<f64, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(format!(
            "iFeature angle {raw:?}: expected an angle expression (e.g. \"5.0 deg\")"
        ));
    }
    let (num_str, unit) = split_number_and_unit(trimmed);
    let value = num_str.parse::<f64>().map_err(|_| {
        format!("iFeature angle {raw:?}: expected numeric value before unit {unit:?}")
    })?;
    if !value.is_finite() {
        return Err(format!("iFeature angle {raw:?}: expected finite number"));
    }
    match unit.to_ascii_lowercase().as_str() {
        "" | "deg" | "degree" | "degrees" | "°" => Ok(value),
        "rad" | "radian" | "radians" => Ok(value.to_degrees()),
        other => Err(format!(
            "iFeature angle {raw:?}: unsupported unit {other:?}, expected deg/degrees/rad"
        )),
    }
}

/// Validate placement of an iFeature's size parameters against a target planar face span (in cm)
/// and host thickness (in cm). Returns a typed error with headline `"Failed to place iFeature"`
/// when the pocket's drafted footprint or depth cannot fit cleanly on the target face.
/// Example: `validate_ifeature_placement(&params, [4.0, 2.5], 2.0)`.
pub fn validate_ifeature_placement(
    size_parameters: &[ExtractedSizeParameter],
    face_span_cm: [f64; 2],
    host_thickness_cm: f64,
) -> Result<IFeaturePlacementPlan, IFeaturePlacementError> {
    let is_boss = size_parameters
        .iter()
        .any(|row| row.name.eq_ignore_ascii_case("Diameter"))
        && !size_parameters
            .iter()
            .any(|row| row.name.eq_ignore_ascii_case("Length"));
    if is_boss {
        return catalog::validate_boss_round_placement(size_parameters, face_span_cm);
    }
    let fail = |cause: String| IFeaturePlacementError {
        headline: "Failed to place iFeature".to_owned(),
        cause,
    };
    let length_cm = find_length(size_parameters, "Length", 1.0).map_err(fail)?;
    let width_cm = find_length(size_parameters, "Width", 1.0).map_err(fail)?;
    let depth_cm = find_length(size_parameters, "Depth", 0.5).map_err(fail)?;
    let corner_radius_cm = find_length(size_parameters, "Radius_corner", 0.0).map_err(fail)?;
    let pocket_radius_cm = find_length(size_parameters, "Radius_pocket", 0.0).map_err(fail)?;
    let draft_deg = find_angle(size_parameters, "Draft", 0.0).map_err(fail)?;

    if length_cm <= 0.0 || width_cm <= 0.0 || depth_cm <= 0.0 {
        return Err(fail(format!(
            "positive dimensions required (got length={length_cm:.3} cm, width={width_cm:.3} cm, depth={depth_cm:.3} cm)"
        )));
    }
    if corner_radius_cm < 0.0 || pocket_radius_cm < 0.0 || draft_deg.abs() >= 85.0 {
        return Err(fail(format!(
            "invalid fillet/draft parameters (corner={corner_radius_cm:.3} cm, pocket={pocket_radius_cm:.3} cm, draft={draft_deg:.2} deg)"
        )));
    }
    if corner_radius_cm * 2.0 >= length_cm.min(width_cm) {
        return Err(fail(
            "corner fillet radius exceeds half the pocket opening width".to_owned(),
        ));
    }
    let draft_spread_cm = 2.0 * depth_cm * draft_deg.abs().to_radians().tan();
    let effective_major = length_cm.max(width_cm) + draft_spread_cm;
    let effective_minor = length_cm.min(width_cm) + draft_spread_cm;
    let face_major = face_span_cm[0].max(face_span_cm[1]);
    let face_minor = face_span_cm[0].min(face_span_cm[1]);
    if effective_major > face_major + 1e-6 || effective_minor > face_minor + 1e-6 {
        return Err(fail(format!(
            "drafted pocket footprint ({:.2} x {:.2} mm) exceeds target planar face ({:.2} x {:.2} mm)",
            effective_major * 10.0,
            effective_minor * 10.0,
            face_major * 10.0,
            face_minor * 10.0
        )));
    }
    if host_thickness_cm > 0.0 && depth_cm > host_thickness_cm + 1e-6 {
        return Err(fail(format!(
            "pocket depth ({:.2} mm) exceeds host body thickness ({:.2} mm)",
            depth_cm * 10.0,
            host_thickness_cm * 10.0
        )));
    }
    Ok(IFeaturePlacementPlan {
        length_cm,
        width_cm,
        depth_cm,
        corner_radius_cm,
        draft_deg,
        pocket_radius_cm,
    })
}

fn find_length(
    params: &[ExtractedSizeParameter],
    name: &str,
    default_cm: f64,
) -> Result<f64, String> {
    match params
        .iter()
        .find(|row| row.name.eq_ignore_ascii_case(name))
    {
        Some(row) => parse_ifeature_length_cm(&row.value),
        None => Ok(default_cm),
    }
}

fn find_angle(
    params: &[ExtractedSizeParameter],
    name: &str,
    default_deg: f64,
) -> Result<f64, String> {
    match params
        .iter()
        .find(|row| row.name.eq_ignore_ascii_case(name))
    {
        Some(row) => parse_ifeature_angle_deg(&row.value),
        None => Ok(default_deg),
    }
}

fn split_number_and_unit(raw: &str) -> (&str, &str) {
    let mut split_at = 0;
    for (idx, ch) in raw.char_indices() {
        let is_num = ch.is_ascii_digit()
            || matches!(ch, '.' | '+' | '-')
            || ((ch == 'e' || ch == 'E')
                && idx > 0
                && raw[idx + 1..]
                    .chars()
                    .next()
                    .is_some_and(|next| next.is_ascii_digit() || next == '+' || next == '-'));
        if is_num {
            split_at = idx + ch.len_utf8();
        } else {
            break;
        }
    }
    (raw[..split_at].trim(), raw[split_at..].trim())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::extract_ifeature::write_ifeature_file;

    #[test]
    fn pocket_rectangular_2_fillets_round_trips_and_fails_on_40x25x20_block() {
        let unique = format!("oblikovati-insert-ifeature-{}.oif", std::process::id());
        let path = std::env::temp_dir().join(unique);
        let package = pocket_rectangular_2_fillets_package();
        write_ifeature_file(&path, &package).unwrap();

        let preview = inspect_ifeature_preview(&path).unwrap();
        let _ = std::fs::remove_file(&path);
        assert_eq!(preview.package.size_parameters.len(), 6);
        assert_eq!(preview.package.position_geometry[0].name, "Sketch Plane");

        // On the 40 x 25 x 20 mm block (4.0 x 2.5 x 2.0 cm), the 5 deg drafted
        // 1.500 in x 0.750 in x 0.500 in pocket expands to 40.32 mm > 40.0 mm.
        let err = validate_ifeature_placement(&preview.package.size_parameters, [4.0, 2.5], 2.0)
            .expect_err("expected placement failure on 40x25x20 mm block");
        assert_eq!(err.headline, "Failed to place iFeature");
        assert!(err.cause.contains("exceeds target planar face"));
    }

    #[test]
    fn smaller_pocket_validates_cleanly_on_40x25x20_block() {
        let params = vec![
            ExtractedSizeParameter {
                name: "Length".to_owned(),
                value: "20 mm".to_owned(),
                limit: "None".to_owned(),
                prompt: "Enter Length".to_owned(),
            },
            ExtractedSizeParameter {
                name: "Width".to_owned(),
                value: "12 mm".to_owned(),
                limit: "None".to_owned(),
                prompt: "Enter Width".to_owned(),
            },
            ExtractedSizeParameter {
                name: "Depth".to_owned(),
                value: "5 mm".to_owned(),
                limit: "None".to_owned(),
                prompt: "Enter Depth".to_owned(),
            },
            ExtractedSizeParameter {
                name: "Draft".to_owned(),
                value: "2 degrees".to_owned(),
                limit: "None".to_owned(),
                prompt: "Enter Draft".to_owned(),
            },
        ];
        let plan = validate_ifeature_placement(&params, [4.0, 2.5], 2.0).unwrap();
        assert!((plan.length_cm - 2.0).abs() < 1e-6);
        assert!((plan.width_cm - 1.2).abs() < 1e-6);
        assert!((plan.depth_cm - 0.5).abs() < 1e-6);
        assert!((plan.draft_deg - 2.0).abs() < 1e-6);
    }
}
