// SPDX-License-Identifier: GPL-2.0-only
//! Typed iFeature extraction inspection, punch sketch eligibility, and `.oif` persistence (#3918).
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    feature::{FeatureId, FeatureReadKey, work_plane::WorkPlaneDefinition},
    history::DocumentSnapshot,
    parameter::ParameterValue,
    quantity::{Dimension, Quantity},
    units::UnitsOfMeasure,
};
use serde::{Deserialize, Serialize};
use std::path::Path;

/// Reusable iFeature kind selected in Extract iFeature.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum IFeatureType {
    #[default]
    Standard,
    SheetMetalPunch,
}

/// One model parameter referenced by an extracted feature.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtractedFeatureParameter {
    pub parameter_id: u64,
    pub name: String,
    pub expression: String,
    pub value_display: String,
    pub default_prompt: String,
}

/// One placement reference derived from an extracted feature's sketch or datum.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtractedPositionGeometry {
    pub name: String,
    pub prompt: String,
}

/// Whether a feature's consumed sketch qualifies as a Sheet Metal Punch placement sketch.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PunchSketchEligibility {
    Eligible {
        sketch_name: String,
    },
    Ineligible {
        sketch_name: String,
        center_mark_count: usize,
        reason: String,
    },
}

impl PunchSketchEligibility {
    /// True only when the sketch qualifies as a punch placement sketch.
    pub fn is_eligible(&self) -> bool {
        matches!(self, Self::Eligible { .. })
    }

    /// Human-readable rejection reason when ineligible.
    pub fn rejection_reason(&self) -> Option<&str> {
        match self {
            Self::Eligible { .. } => None,
            Self::Ineligible { reason, .. } => Some(reason.as_str()),
        }
    }
}

/// Inspected feature node shown in the Extract iFeature selected-features tree.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtractedFeatureNode {
    pub feature_id: FeatureId,
    pub name: String,
    pub kind: String,
    pub parameters: Vec<ExtractedFeatureParameter>,
    pub position_geometry: Vec<ExtractedPositionGeometry>,
    pub punch_eligibility: PunchSketchEligibility,
}

/// Exposed size parameter row in Extract iFeature.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtractedSizeParameter {
    pub name: String,
    pub value: String,
    pub limit: String,
    pub prompt: String,
}

/// Serialized reusable iFeature package written to `.oif`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct IFeaturePackage {
    pub version: u32,
    pub ifeature_type: IFeatureType,
    pub selected_features: Vec<String>,
    pub size_parameters: Vec<ExtractedSizeParameter>,
    pub position_geometry: Vec<ExtractedPositionGeometry>,
    pub punch_id: Option<String>,
    pub custom_depth: Option<String>,
    pub simplified_representation: Option<String>,
}

/// Inspect one part feature for Extract iFeature: its model parameters, position geometry, and
/// punch placement sketch eligibility.
/// Example: `inspect_extractable_feature(snapshot, FeatureId(1))?`.
pub fn inspect_extractable_feature(
    snapshot: &DocumentSnapshot,
    feature_id: FeatureId,
) -> Result<ExtractedFeatureNode, String> {
    let feature = snapshot
        .work_geometry
        .features()
        .iter()
        .find(|row| row.id() == feature_id)
        .ok_or_else(|| {
            format!("extract iFeature {feature_id:?}: expected an existing feature in the part")
        })?;
    let units = snapshot.parameters.units();
    let mut parameters = Vec::new();
    let mut sketches = Vec::new();
    for key in feature.reads().keys() {
        match *key {
            FeatureReadKey::Parameter(id) => {
                if let Some(param) = snapshot.parameters.get(id) {
                    let (value_display, default_prompt) =
                        format_parameter_for_extraction(param, units);
                    parameters.push(ExtractedFeatureParameter {
                        parameter_id: id,
                        name: param.name.clone(),
                        expression: param.source.clone(),
                        value_display,
                        default_prompt,
                    });
                }
            }
            FeatureReadKey::Sketch(id) => {
                sketches.push(DocumentSketchId(id));
            }
            FeatureReadKey::Feature(_) => {}
        }
    }
    parameters.sort_by(|a, b| a.name.cmp(&b.name));
    let mut position_geometry = Vec::new();
    let mut punch_eligibility = PunchSketchEligibility::Ineligible {
        sketch_name: feature.name().to_owned(),
        center_mark_count: 0,
        reason: "The selected feature has no qualifying punch placement sketch. A punch placement sketch must contain exactly one center mark.".to_owned(),
    };
    for (index, sketch_id) in sketches.iter().enumerate() {
        if let Ok(placed) = snapshot.sketches.get(*sketch_id) {
            let ordinal = index + 1;
            position_geometry.push(ExtractedPositionGeometry {
                name: format!("Profile Plane{ordinal}"),
                prompt: "Pick Profile Plane".to_owned(),
            });
            let center_marks = placed.geometry().center_point_count();
            if index == 0 {
                punch_eligibility = if center_marks == 1 {
                    PunchSketchEligibility::Eligible {
                        sketch_name: placed.name().to_owned(),
                    }
                } else {
                    PunchSketchEligibility::Ineligible {
                        sketch_name: placed.name().to_owned(),
                        center_mark_count: center_marks,
                        reason: format!(
                            "The sketch '{}' does not qualify as a punch placement sketch. A punch placement sketch must contain exactly one center mark (found {}).",
                            placed.name(),
                            center_marks
                        ),
                    }
                };
            }
        }
    }
    Ok(ExtractedFeatureNode {
        feature_id,
        name: feature.name().to_owned(),
        kind: feature_kind_label(feature.definition()).to_owned(),
        parameters,
        position_geometry,
        punch_eligibility,
    })
}

/// Write a validated reusable iFeature package to disk as JSON `.oif`.
/// Example: `write_ifeature_file(Path::new("/tmp/iFeature1.oif"), &package)?`.
pub fn write_ifeature_file(path: &Path, package: &IFeaturePackage) -> Result<(), String> {
    if package.selected_features.is_empty() {
        return Err(
            "extract iFeature: expected at least one selected feature before saving".into(),
        );
    }
    let json = serde_json::to_string_pretty(package)
        .map_err(|cause| format!("extract iFeature serialize: {cause}"))?;
    std::fs::write(path, json)
        .map_err(|cause| format!("extract iFeature write {}: {cause}", path.display()))
}

fn format_parameter_for_extraction(
    param: &oblikovati_model::parameter::ParameterState<u64>,
    units: &UnitsOfMeasure,
) -> (String, String) {
    match param.current() {
        Some(ParameterValue::Numeric(quantity)) => {
            let prompt = match quantity.dimension {
                Dimension::Length => "Enter Distance",
                Dimension::Angle => "Enter Angle",
                _ => "Enter Value",
            };
            (format_quantity(*quantity, units), prompt.to_owned())
        }
        Some(ParameterValue::Text(text)) => (text.clone(), "Enter Value".to_owned()),
        Some(ParameterValue::Boolean(flag)) => (flag.to_string(), "Enter Value".to_owned()),
        None => (param.source.clone(), "Enter Value".to_owned()),
    }
}

fn format_quantity(quantity: Quantity, units: &UnitsOfMeasure) -> String {
    let raw = units
        .format_display(quantity)
        .unwrap_or_else(|_| trim_float(quantity.value));
    normalize_unit_display(&raw)
}

fn normalize_unit_display(raw: &str) -> String {
    let mut parts = raw.split_whitespace();
    let Some(num) = parts.next() else {
        return raw.to_owned();
    };
    let rest: Vec<&str> = parts.collect();
    if let Ok(parsed) = num.parse::<f64>() {
        let trimmed = trim_float(parsed);
        if rest.is_empty() {
            trimmed
        } else {
            format!("{trimmed} {}", rest.join(" "))
        }
    } else {
        raw.to_owned()
    }
}

fn trim_float(value: f64) -> String {
    let rounded = (value * 1_000_000.0).round() / 1_000_000.0;
    let formatted = format!("{rounded:.6}");
    let trimmed = formatted.trim_end_matches('0').trim_end_matches('.');
    if trimmed == "-0" || trimmed.is_empty() {
        "0".to_owned()
    } else {
        trimmed.to_owned()
    }
}

fn feature_kind_label(definition: &WorkPlaneDefinition) -> &'static str {
    match definition {
        WorkPlaneDefinition::SketchPrism(_) => "Extrusion",
        WorkPlaneDefinition::SketchRevolve(_) => "Revolution",
        WorkPlaneDefinition::SketchSweep(_) => "Sweep",
        WorkPlaneDefinition::SketchLoft(_) => "Loft",
        WorkPlaneDefinition::SketchCoil(_) => "Coil",
        WorkPlaneDefinition::Fillet(_) => "Fillet",
        WorkPlaneDefinition::Chamfer(_) => "Chamfer",
        WorkPlaneDefinition::Hole(_) => "Hole",
        WorkPlaneDefinition::Shell(_) => "Shell",
        WorkPlaneDefinition::BendPart(_) => "Bend Part",
        _ => "Feature",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use oblikovati_api::types::MODEL_PARAM;
    use oblikovati_model::{
        feature::{
            AuthoredFeature, FeatureReadFootprint,
            sketch_prism::{SketchDirectedCurve, SketchPrismDefinition, SketchPrismSelection},
            work_geometry::DatumLength,
        },
        history::DocumentSnapshot,
        parameter::ParameterCollection,
        sketch::{Sketch2D, SketchEntityId, SketchPlane},
        units::UnitsOfMeasure,
    };

    fn make_part_with_extrusion(center_points: usize) -> (DocumentSnapshot, FeatureId) {
        let mut snapshot = DocumentSnapshot {
            assembly: None,
            drawing: None,
            model_states: None,
            body_names: Default::default(),
            origin_visibility: Default::default(),
            design_views: Vec::new(),
            part_design_views: None,
            work_geometry: Default::default(),
            assets: Default::default(),
            sketch_settings: None,
            sketches: Default::default(),
            attributes: Default::default(),
            attachments: Default::default(),
            interests: Default::default(),
            resources: Default::default(),
            parameters: ParameterCollection::new(UnitsOfMeasure::default()),
            properties: Default::default(),
            export_objects: Default::default(),
            ipart_factory: None,
        };
        let mut sketch = Sketch2D::default();
        let [p1, p2, p3, p4] = [
            SketchEntityId(1),
            SketchEntityId(2),
            SketchEntityId(3),
            SketchEntityId(4),
        ];
        sketch.add_point(p1, [0.0, 0.0]).unwrap();
        sketch.add_point(p2, [2.0, 0.0]).unwrap();
        sketch.add_point(p3, [2.0, 1.0]).unwrap();
        sketch.add_point(p4, [0.0, 1.0]).unwrap();
        let [l1, l2, l3, l4] = [
            SketchEntityId(5),
            SketchEntityId(6),
            SketchEntityId(7),
            SketchEntityId(8),
        ];
        sketch.add_line(l1, [p1, p2]).unwrap();
        sketch.add_line(l2, [p2, p3]).unwrap();
        sketch.add_line(l3, [p3, p4]).unwrap();
        sketch.add_line(l4, [p4, p1]).unwrap();
        for idx in 0..center_points {
            let cp = SketchEntityId(20 + idx as u64);
            sketch.add_point(cp, [1.0 + idx as f64, 0.5]).unwrap();
            sketch.set_center_point(cp, true).unwrap();
        }
        snapshot
            .sketches
            .add(DocumentSketchId(1), "Sketch1", SketchPlane::xy(), sketch)
            .unwrap();
        snapshot
            .parameters
            .insert_expression(3, "d0", MODEL_PARAM, "8 mm")
            .unwrap();
        let selection = SketchPrismSelection {
            outer: [l1, l2, l3, l4]
                .into_iter()
                .map(|curve| SketchDirectedCurve {
                    curve,
                    reversed: false,
                })
                .collect(),
            holes: Vec::new(),
        };
        let definition = SketchPrismDefinition::new(
            DocumentSketchId(1),
            selection,
            [
                DatumLength::Constant(0.0),
                DatumLength::Constant(0.0),
                DatumLength::Parameter(3),
            ],
        )
        .unwrap();
        let reads = FeatureReadFootprint::new(
            [FeatureReadKey::Sketch(1), FeatureReadKey::Parameter(3)],
            false,
        );
        let feature = AuthoredFeature::new(
            FeatureId(1),
            "Extrusion1",
            WorkPlaneDefinition::SketchPrism(Box::new(definition)),
            reads,
        );
        snapshot.work_geometry.append(feature).unwrap();
        (snapshot, FeatureId(1))
    }

    #[test]
    fn inspects_extrusion_parameters_position_geometry_and_punch_eligibility() {
        let (snapshot, id) = make_part_with_extrusion(0);
        let node = inspect_extractable_feature(&snapshot, id).unwrap();
        assert_eq!(node.name, "Extrusion1");
        assert_eq!(node.kind, "Extrusion");
        assert_eq!(node.parameters.len(), 1);
        assert_eq!(node.parameters[0].name, "d0");
        assert_eq!(node.parameters[0].value_display, "8 mm");
        assert_eq!(node.parameters[0].default_prompt, "Enter Distance");
        assert_eq!(node.position_geometry.len(), 1);
        assert_eq!(node.position_geometry[0].name, "Profile Plane1");
        assert_eq!(node.position_geometry[0].prompt, "Pick Profile Plane");
        assert!(!node.punch_eligibility.is_eligible());

        let (eligible_snapshot, id) = make_part_with_extrusion(1);
        let eligible = inspect_extractable_feature(&eligible_snapshot, id).unwrap();
        assert!(eligible.punch_eligibility.is_eligible());

        let (two_centers_snapshot, id) = make_part_with_extrusion(2);
        let two_centers = inspect_extractable_feature(&two_centers_snapshot, id).unwrap();
        assert!(!two_centers.punch_eligibility.is_eligible());
    }

    #[test]
    fn writes_and_reads_ifeature_package_file() {
        let unique = format!("oblikovati-extract-ifeature-{}.oif", std::process::id());
        let file = std::env::temp_dir().join(unique);
        let package = IFeaturePackage {
            version: 1,
            ifeature_type: IFeatureType::Standard,
            selected_features: vec!["Extrusion1".to_owned()],
            size_parameters: vec![ExtractedSizeParameter {
                name: "d0".to_owned(),
                value: "8 mm".to_owned(),
                limit: "None".to_owned(),
                prompt: "Enter Distance".to_owned(),
            }],
            position_geometry: vec![ExtractedPositionGeometry {
                name: "Profile Plane1".to_owned(),
                prompt: "Pick Profile Plane".to_owned(),
            }],
            punch_id: None,
            custom_depth: None,
            simplified_representation: None,
        };
        write_ifeature_file(&file, &package).unwrap();
        let raw = std::fs::read_to_string(&file).unwrap();
        let _ = std::fs::remove_file(&file);
        let decoded: IFeaturePackage = serde_json::from_str(&raw).unwrap();
        assert_eq!(decoded, package);
    }
}
