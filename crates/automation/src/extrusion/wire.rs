// SPDX-License-Identifier: GPL-2.0-only
//! Extended Extrude wire arguments supporting SolidWorks end conditions, two-direction extents,
//! flip side to cut, and contour sets (`profileIndices`) (#4228).
use oblikovati_api::{
    Error,
    wire::featureargs::{Extrude, GeomFaceSel},
};
use serde_json::Value;

/// Canonical typed Extrude request shared by the MCP/automation API and the desktop UI (#4228).
#[derive(Clone, Debug, Default, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExtrudeArgs {
    #[serde(default)]
    pub sketch_index: i64,
    #[serde(default)]
    pub profile_index: i64,
    #[serde(default)]
    pub profile_indices: Option<Vec<i64>>,
    #[serde(default)]
    pub distance: String,
    #[serde(default)]
    pub operation: String,
    #[serde(default)]
    pub extent: String,
    #[serde(default)]
    pub direction: String,
    #[serde(default)]
    pub second_distance: String,
    #[serde(default)]
    pub taper: String,
    #[serde(default)]
    pub to_face: String,
    #[serde(default)]
    pub to_face_geom: Option<Box<GeomFaceSel>>,
    #[serde(default)]
    pub from_face: String,
    #[serde(default)]
    pub from_face_geom: Option<Box<GeomFaceSel>>,
    #[serde(default)]
    pub profile_seeds: Option<Vec<Value>>,
    #[serde(default)]
    pub flip_side_to_cut: bool,
    #[serde(default)]
    pub offset: String,
    #[serde(default)]
    pub reverse_offset: bool,
    #[serde(default)]
    pub to_vertex: String,
    #[serde(default)]
    pub to_vertex_geom: Option<Value>,
    #[serde(default)]
    pub to_body: String,
    #[serde(default)]
    pub to_body_geom: Option<Value>,
    #[serde(default)]
    pub extent2: String,
    #[serde(default)]
    pub distance2: String,
    #[serde(default)]
    pub offset2: String,
    #[serde(default)]
    pub reverse_offset2: bool,
    #[serde(default)]
    pub to_face2: String,
    #[serde(default)]
    pub to_face_geom2: Option<Box<GeomFaceSel>>,
    #[serde(default)]
    pub to_vertex2: String,
    #[serde(default)]
    pub to_vertex_geom2: Option<Value>,
    #[serde(default)]
    pub to_body2: String,
    #[serde(default)]
    pub to_body_geom2: Option<Value>,
    #[serde(default)]
    pub target_body: String,
    #[serde(default)]
    pub target_body_geom: Option<Value>,
    #[serde(default)]
    pub target_bodies: Option<Vec<Value>>,
    #[serde(default)]
    pub thin_thickness: String,
    #[serde(default)]
    pub wall_thickness: String,
    #[serde(default)]
    pub thin_direction: String,
    #[serde(default)]
    pub thin_thickness2: String,
}

impl From<&Extrude> for ExtrudeArgs {
    fn from(wire: &Extrude) -> Self {
        Self {
            sketch_index: wire.sketch_index,
            profile_index: wire.profile_index,
            distance: wire.distance.clone(),
            operation: wire.operation.clone(),
            extent: wire.extent.clone(),
            direction: wire.direction.clone(),
            second_distance: wire.second_distance.clone(),
            taper: wire.taper.clone(),
            to_face: wire.to_face.clone(),
            to_face_geom: wire.to_face_geom.clone(),
            from_face: wire.from_face.clone(),
            from_face_geom: wire.from_face_geom.clone(),
            ..Default::default()
        }
    }
}

impl ExtrudeArgs {
    /// Whether any Direction 2 end condition or target field was specified.
    pub fn has_second_direction(&self) -> bool {
        !self.extent2.trim().is_empty()
            || !self.distance2.trim().is_empty()
            || !self.offset2.trim().is_empty()
            || !self.to_face2.trim().is_empty()
            || self.to_face_geom2.is_some()
            || !self.to_vertex2.trim().is_empty()
            || self.to_vertex_geom2.is_some()
            || !self.to_body2.trim().is_empty()
            || self.to_body_geom2.is_some()
    }

    /// Resolve all requested profile indices (contour set + desktop additional picks).
    pub(super) fn resolved_profile_indices(&self, additional: &[i64]) -> Result<Vec<usize>, Error> {
        let mut raw = Vec::new();
        if let Some(list) = &self.profile_indices {
            if list.is_empty() {
                return Err(Error(
                    "extrude profileIndices: expected at least one profile index".into(),
                ));
            }
            raw.extend(list.iter().copied());
        } else {
            raw.push(self.profile_index);
        }
        raw.extend(additional.iter().copied());
        let mut out = Vec::with_capacity(raw.len());
        for index in raw {
            let idx = usize::try_from(index).map_err(|_| {
                Error(format!(
                    "profile index {index}: expected a nonnegative index"
                ))
            })?;
            if !out.contains(&idx) {
                out.push(idx);
            }
        }
        Ok(out)
    }

    /// Effective Direction 1 offset expression (falls back to `distance` if `offset` is empty).
    pub(super) fn effective_offset1(&self) -> &str {
        if !self.offset.trim().is_empty() {
            &self.offset
        } else {
            &self.distance
        }
    }

    /// Effective Direction 2 distance expression (prefers `distance2`, falls back to `secondDistance`).
    pub(super) fn effective_distance2(&self) -> &str {
        if !self.distance2.trim().is_empty() {
            &self.distance2
        } else {
            &self.second_distance
        }
    }

    /// Effective Direction 2 offset expression (falls back to `distance2` / `secondDistance`).
    pub(super) fn effective_offset2(&self) -> &str {
        if !self.offset2.trim().is_empty() {
            &self.offset2
        } else {
            self.effective_distance2()
        }
    }
}

pub(super) fn parse_request(
    request: oblikovati_api::wire::AddFeatureArgs,
) -> Result<ExtrudeArgs, Error> {
    if request.kind != oblikovati_api::wire::featureargs::KIND_EXTRUDE {
        let supported = crate::feature_args_schema::supported_feature_kinds();
        return Err(Error(format!(
            "feature kind {:?}: unsupported feature kind; expected one of {supported:?}",
            request.kind
        )));
    }
    crate::feature_args_schema::validate_feature_args(&request.kind, &request.args.0)?;
    let mut value = request.args.0.unwrap_or_else(|| serde_json::json!({}));
    super::face_geom::normalize_wire_selectors(&mut value)?;
    let input: ExtrudeArgs = serde_json::from_value(value).map_err(|cause| {
        Error(format!(
            "extrude arguments: expected the canonical Extrude object: {cause}"
        ))
    })?;
    Ok(input)
}

pub(super) fn require_supported(input: &ExtrudeArgs) -> Result<(), Error> {
    const OPS: &[&str] = &["new", "newbody", "new-body", "cut", "join", "intersect"];
    const DIRS: &[&str] = &["positive", "negative", "symmetric"];
    validate_supported_keyword("operation", &input.operation, OPS)?;
    validate_supported_keyword("direction", &input.direction, DIRS)?;
    if input
        .profile_seeds
        .as_ref()
        .is_some_and(|seeds| !seeds.is_empty())
    {
        return Err(Error(
            "extrude extent inputs: profileSeeds are not yet supported".into(),
        ));
    }
    validate_target_body_args(input)
}

fn validate_supported_keyword(field: &str, value: &str, supported: &[&str]) -> Result<(), Error> {
    let normalized = value.trim();
    if normalized.is_empty()
        || supported
            .iter()
            .any(|allowed| normalized.eq_ignore_ascii_case(allowed))
    {
        return Ok(());
    }
    Err(Error(format!(
        "extrude {field} {value:?}: expected one of {supported:?}"
    )))
}

pub(super) fn ensure_single_target_selector(input: &ExtrudeArgs) -> Result<usize, Error> {
    let specified = usize::from(!input.target_body.trim().is_empty())
        + usize::from(input.target_body_geom.is_some())
        + usize::from(input.target_bodies.is_some());
    if specified > 1 {
        return Err(Error(
            "extrude targetBody: specify only one of targetBody, targetBodyGeom, or targetBodies, not both".into(),
        ));
    }
    Ok(specified)
}

fn validate_target_body_args(input: &ExtrudeArgs) -> Result<(), Error> {
    let specified = ensure_single_target_selector(input)?;
    if specified > 0 && super::boolean::operation(input).is_none() {
        return Err(Error(
            "extrude targetBody: only applies to join, cut, or intersect operations".into(),
        ));
    }
    if let Some(entries) = input.target_bodies.as_deref() {
        oblikovati_model::feature::sketch_prism::parse_target_body_selectors(entries)
            .map_err(Error)?;
    }
    Ok(())
}
