// SPDX-License-Identifier: GPL-2.0-only
use oblikovati_api::{
    Error,
    wire::{
        AddFeatureArgs,
        featureargs::{
            KIND_MIRROR, KIND_PATTERN_CIRCULAR, Mirror, PatternCircular, PatternPlacement,
            PatternRectangular,
        },
    },
};
use oblikovati_model::{
    feature::{
        FeatureId,
        circular_pattern::{
            CircularPatternDefinition, CircularPatternRecipe, CircularPatternSpacing,
        },
        mirror::{
            MirrorComputeMethod, MirrorDefinition, MirrorMode, MirrorRecipe, MirrorSolidOperation,
        },
        rectangular_pattern::{RectangularPatternDefinition, RectangularPatternRecipe},
    },
    history::DocumentSnapshot,
};
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};
use std::collections::BTreeSet;

pub(crate) fn apply<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    replay: Option<&mut dyn crate::PartUpdateAccess<O, W, F>>,
    request: AddFeatureArgs,
) -> Result<Vec<u8>, Error> {
    let (document, owner, policy, guid) =
        crate::part_feature_transaction::prepare_certified_part_base(
            files,
            replay,
            "extrusion pattern",
        )?;
    let mut value = request.args.0.unwrap_or_else(|| serde_json::json!({}));
    let source_features = extract_source_features(&mut value)?;
    let (name_prefix, definition) = match request.kind.as_str() {
        KIND_MIRROR => (
            "Mirror",
            Pattern::Mirror(prepare_mirror(
                owner,
                files,
                document,
                guid,
                serde_json::from_value(value).map_err(api_error)?,
                source_features,
            )?),
        ),
        KIND_PATTERN_CIRCULAR => {
            let snapshot = files
                .workspace()
                .session(document)
                .map_err(api_error)?
                .snapshot();
            (
                "CircularPattern",
                Pattern::Circular(prepare_circular(
                    snapshot,
                    serde_json::from_value(value).map_err(api_error)?,
                    source_features,
                )?),
            )
        }
        _ => {
            let snapshot = files
                .workspace()
                .session(document)
                .map_err(api_error)?
                .snapshot();
            (
                "RectangularPattern",
                Pattern::Rectangular(prepare_rectangular(
                    snapshot,
                    serde_json::from_value(value).map_err(api_error)?,
                    source_features,
                )?),
            )
        }
    };
    let name = {
        let snapshot = files
            .workspace()
            .session(document)
            .map_err(api_error)?
            .snapshot();
        crate::fillet::next_name(snapshot, name_prefix)?
    };
    let prefix = owner.candidate_prefix(files, document).map_err(Error)?;
    let ((reply, candidate), transition) = crate::part_feature_transaction::create(
        files,
        document,
        guid,
        policy,
        prefix,
        "extrusion pattern",
        |candidate, ids| {
            match definition {
                Pattern::Mirror(definition) => {
                    candidate.create_mirrored_features(&name, definition, ids)
                }
                Pattern::Circular(definition) => {
                    candidate.create_circular_feature_pattern(&name, definition, ids)
                }
                Pattern::Rectangular(definition) => {
                    candidate.create_rectangular_feature_pattern(&name, definition, ids)
                }
            }
            .map_err(api_error)
        },
    )?;
    crate::fillet::publish_blend_candidate(files, Some(owner), document, candidate, &transition)?;
    Ok(reply)
}

enum Pattern {
    Mirror(MirrorDefinition),
    Circular(CircularPatternDefinition),
    Rectangular(RectangularPatternDefinition),
}

#[derive(serde::Deserialize)]
#[serde(untagged)]
enum FeatureRef {
    Name(String),
    Id(u64),
}

fn extract_source_features(
    value: &mut serde_json::Value,
) -> Result<Option<Vec<FeatureRef>>, Error> {
    let Some(obj) = value.as_object_mut() else {
        return Ok(None);
    };
    let Some(raw) = obj.remove("sourceFeatures") else {
        return Ok(None);
    };
    if raw.is_null() {
        return Ok(None);
    }
    serde_json::from_value::<Vec<FeatureRef>>(raw)
        .map(Some)
        .map_err(api_error)
}

fn prepare_mirror<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    owner: &dyn crate::PartUpdateAccess<O, W, F>,
    files: &FileWorkspace<O, W, F>,
    document: u64,
    guid: oblikovati_model::identity::DocumentGuid,
    input: Mirror,
    source_features: Option<Vec<FeatureRef>>,
) -> Result<MirrorDefinition, Error> {
    let origin = input
        .origin
        .map(|value| vector(value, "origin"))
        .transpose()?
        .unwrap_or([0.; 3]);
    let normal = vector(input.normal.unwrap_or_default(), "normal")?;
    match input.mode.trim() {
        "" | "features" => {
            if input.remove_original || !matches!(input.operation.trim(), "" | "newBody") {
                return Err(Error(format!(
                    "feature mirror removeOriginal={}, operation {:?}: expected feature replay with the source retained",
                    input.remove_original, input.operation
                )));
            }
            let snapshot = files
                .workspace()
                .session(document)
                .map_err(api_error)?
                .snapshot();
            MirrorDefinition::new(MirrorRecipe::v1_features(
                source_ids(snapshot, source_features)?,
                origin,
                normal,
            ))
            .map_err(Error)
        }
        "body" => {
            let solid_operation = match input.operation.trim() {
                "" | "newBody" => MirrorSolidOperation::NewSolid,
                "join" => MirrorSolidOperation::Join,
                other => {
                    return Err(Error(format!(
                        "mirror operation {other:?}: expected \"newBody\" or \"join\""
                    )));
                }
            };
            let session = files.workspace().session(document).map_err(api_error)?;
            let history = session.history();
            let current = owner.current_part(files, document).map_err(Error)?;
            let target_body = current
                .ordered_bodies()
                .next()
                .ok_or_else(|| Error("mirror body mode: no current solid body to mirror".into()))?
                .body_reference_key(history, guid)
                .map_err(Error)?
                .to_vec();
            MirrorDefinition::new(MirrorRecipe {
                version: 2,
                sources: Vec::new(),
                origin,
                normal,
                mode: MirrorMode::Solid,
                target_body: Some(target_body),
                remove_original: input.remove_original,
                solid_operation,
                compute_method: MirrorComputeMethod::Identical,
                included_surfaces: Vec::new(),
                plane_ref: None,
            })
            .map_err(Error)
        }
        other => Err(Error(format!(
            "mirror mode {other:?}: expected \"features\" or \"body\""
        ))),
    }
}

fn prepare_rectangular(
    snapshot: &DocumentSnapshot,
    input: PatternRectangular,
    source_features: Option<Vec<FeatureRef>>,
) -> Result<RectangularPatternDefinition, Error> {
    let options = &input.pattern_placement;
    validate_placement(options, &[&input.count_x_expr, &input.count_y_expr])?;
    let fitted = match options.spacing_type.as_str() {
        "" | "spacing" => false,
        "fitted" => true,
        value => {
            return Err(Error(format!(
                "rectangular pattern spacingType {value:?}: expected spacing or fitted"
            )));
        }
    };
    let counts = [count(input.count_x, 2)?, count(input.count_y, 1)?];
    RectangularPatternDefinition::new(RectangularPatternRecipe {
        version: 1,
        sources: source_ids(snapshot, source_features)?,
        counts,
        steps: [
            step(input.step_x, "stepX", counts[0])?,
            step(input.step_y, "stepY", counts[1])?,
        ],
        mid_plane: [input.mid_plane_x, input.mid_plane_y],
        fitted,
        suppressed: suppression(options)?,
        options: Default::default(),
    })
    .map_err(Error)
}

fn prepare_circular(
    snapshot: &DocumentSnapshot,
    input: PatternCircular,
    source_features: Option<Vec<FeatureRef>>,
) -> Result<CircularPatternDefinition, Error> {
    let options = &input.pattern_placement;
    validate_placement(options, &[&input.count_expr])?;
    let spacing = match options.spacing_type.as_str() {
        "" | "spacing" => CircularPatternSpacing::Sweep,
        "between" => CircularPatternSpacing::Between,
        "fitted" => CircularPatternSpacing::Fitted,
        value => {
            return Err(Error(format!(
                "circular pattern spacingType {value:?}: expected spacing, between or fitted"
            )));
        }
    };
    CircularPatternDefinition::new(CircularPatternRecipe::v1(
        source_ids(snapshot, source_features)?,
        count(input.count, 4)?,
        crate::move_body::angle(snapshot, &input.angle, "circular pattern angle")?,
        input
            .axis_point
            .map(|value| vector(value, "axisPoint"))
            .transpose()?
            .unwrap_or([0.; 3]),
        input
            .axis_dir
            .map(|value| vector(value, "axisDir"))
            .transpose()?
            .unwrap_or([0., 0., 1.]),
        input.mid_plane,
        spacing,
        suppression(options)?,
    ))
    .map_err(Error)
}

fn source_ids(
    snapshot: &DocumentSnapshot,
    refs: Option<Vec<FeatureRef>>,
) -> Result<Vec<FeatureId>, Error> {
    refs.unwrap_or_default()
        .iter()
        .map(|reference| match reference {
            FeatureRef::Name(name) => snapshot
                .work_geometry
                .features()
                .iter()
                .find(|feature| feature.name() == name)
                .map(|feature| feature.id())
                .ok_or_else(|| {
                    Error(format!(
                        "pattern source {name:?}: expected an existing feature name"
                    ))
                }),
            FeatureRef::Id(id) => snapshot
                .work_geometry
                .features()
                .iter()
                .find(|feature| feature.id() == FeatureId(*id))
                .map(|feature| feature.id())
                .ok_or_else(|| {
                    Error(format!(
                        "pattern source {id}: expected an existing feature id"
                    ))
                }),
        })
        .collect()
}

fn suppression(options: &PatternPlacement) -> Result<BTreeSet<u64>, Error> {
    options
        .suppressed_elements
        .as_deref()
        .unwrap_or_default()
        .iter()
        .copied()
        .map(|index| u64::try_from(index).map_err(api_error))
        .collect()
}

fn count(value: i64, default: u32) -> Result<u32, Error> {
    if value == 0 {
        return Ok(default);
    }
    u32::try_from(value).map_err(|_| {
        Error(format!(
            "pattern count {value}: expected a positive occurrence count"
        ))
    })
}

fn step(value: Option<Vec<f64>>, label: &str, count: u32) -> Result<[f64; 3], Error> {
    match value {
        Some(components) => vector(components, label),
        None if count == 1 => Ok([0.; 3]),
        None => Err(Error(format!(
            "rectangular pattern {label}: expected three components for count {count}"
        ))),
    }
}

fn vector(components: Vec<f64>, label: &str) -> Result<[f64; 3], Error> {
    components.try_into().map_err(|components: Vec<f64>| {
        Error(format!(
            "pattern {label} {components:?}: expected three components"
        ))
    })
}

fn validate_placement(options: &PatternPlacement, count_expressions: &[&str]) -> Result<(), Error> {
    if count_expressions.iter().any(|value| !value.is_empty()) || options.boundary.is_some() {
        return Err(Error(
            "extrusion pattern: expected numeric counts and unclipped placement".into(),
        ));
    }
    for (label, value, supported) in [
        ("computeType", options.compute_type.as_str(), "identical"),
        ("orientation", options.orientation.as_str(), "identical"),
        (
            "positioningMethod",
            options.positioning_method.as_str(),
            "incremental",
        ),
    ] {
        if !value.is_empty() && value != supported {
            return Err(Error(format!(
                "extrusion pattern {label} {value:?}: expected {supported:?}"
            )));
        }
    }
    Ok(())
}

fn api_error(error: impl std::fmt::Display) -> Error {
    Error(error.to_string())
}
