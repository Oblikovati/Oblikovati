// SPDX-License-Identifier: GPL-2.0-only
//! Provenance-based topological naming for single- and multi-body mirror outputs (#4351, #4352).
#[path = "mirror_surface.rs"]
mod surface;

use self::surface::{build_mirror_join_surface_topology, ensure_surface_shell};
use super::{
    derived::{DerivedNamingSpec, derived_body_key},
    result_names::require_unique,
    section_body::incident_names,
    *,
};
use martensite_tkbo::{bop_algo::Operation, brep_algo_api::BRepAlgoAPIBooleanOperation};
use martensite_tkernel::ncollection::List;
use martensite_tkmath::gp::Transform3;
use martensite_tktopalgo::brep_builder_api::BRepBuilderAPITransform;

type NamedShapeList = Vec<(Vec<u8>, Shape)>;
type ShapeWithSources = (Shape, NamedShapeList);

#[derive(Clone, Copy, Eq, PartialEq)]
enum MirrorOutputKind {
    NewSolid,
    NewSurface,
    PreservingSurface,
}

impl MirrorOutputKind {
    fn tag(self) -> &'static str {
        match self {
            Self::NewSolid => "mirror",
            Self::NewSurface | Self::PreservingSurface => "mirror-surface",
        }
    }

    fn is_surface(self) -> bool {
        matches!(self, Self::NewSurface | Self::PreservingSurface)
    }

    fn preserves_body(self) -> bool {
        self == Self::PreservingSurface
    }
}

/// Shared evaluation context and reflection transform for mirror topology naming.
#[derive(Clone, Copy)]
pub(crate) struct MirrorTopologySpec<'a> {
    pub(crate) history: &'a DocumentEditHistory,
    pub(crate) document: DocumentGuid,
    pub(crate) feature: FeatureId,
    pub(crate) output_index: u64,
    pub(crate) transform: Transform3,
}

struct ReflectionRequest<'a> {
    spec: MirrorTopologySpec<'a>,
    label: &'a str,
    role: &'a str,
    marker: &'a [u8],
}

struct MirrorBodyKeys {
    primary_body: Vec<u8>,
    active_body: Vec<u8>,
    deleted: Vec<Vec<u8>>,
}

impl MirrorBodyKeys {
    fn fresh(active_body: Vec<u8>) -> Self {
        Self {
            primary_body: active_body.clone(),
            active_body,
            deleted: Vec::new(),
        }
    }
}

struct ReflectedEntityTag<'a> {
    document: DocumentGuid,
    feature: FeatureId,
    role: &'a str,
    marker: &'a [u8],
}

impl<'a> ReflectedEntityTag<'a> {
    fn new(document: DocumentGuid, feature: FeatureId, role: &'a str, marker: &'a [u8]) -> Self {
        Self {
            document,
            feature,
            role,
            marker,
        }
    }
}

impl NamedSolid {
    pub(crate) fn mirror_join_topology(
        &self,
        spec: MirrorTopologySpec<'_>,
    ) -> Result<BlendNamedTopology, String> {
        match self {
            Self::Prism(prism) => build_mirror_join_topology(
                prism.blend_input_topology(spec.history, spec.document)?,
                spec,
            ),
            Self::Derived(body) => body.with_blend_input(spec.history, spec.document, |input| {
                build_mirror_join_topology(input, spec)
            }),
        }
    }

    pub(crate) fn mirror_join_surface_topology(
        &self,
        spec: MirrorTopologySpec<'_>,
    ) -> Result<BlendNamedTopology, String> {
        match self {
            Self::Prism(prism) => build_mirror_join_surface_topology(
                prism.blend_input_topology(spec.history, spec.document)?,
                spec,
            ),
            Self::Derived(body) => body.with_blend_input(spec.history, spec.document, |input| {
                build_mirror_join_surface_topology(input, spec)
            }),
        }
    }

    pub(crate) fn mirror_new_solid_topology(
        &self,
        spec: MirrorTopologySpec<'_>,
    ) -> Result<BlendNamedTopology, String> {
        build_reflected_topology(self, spec, MirrorOutputKind::NewSolid)
    }

    pub(crate) fn mirror_new_surface_topology(
        &self,
        spec: MirrorTopologySpec<'_>,
    ) -> Result<BlendNamedTopology, String> {
        build_reflected_topology(self, spec, MirrorOutputKind::NewSurface)
    }

    pub(crate) fn mirror_preserving_surface_topology(
        &self,
        spec: MirrorTopologySpec<'_>,
    ) -> Result<BlendNamedTopology, String> {
        build_reflected_topology(self, spec, MirrorOutputKind::PreservingSurface)
    }
}

fn build_mirror_join_topology(
    mut input: BlendInputTopology<'_>,
    spec: MirrorTopologySpec<'_>,
) -> Result<BlendNamedTopology, String> {
    let (shape_a, copied_a) = copy_body_with_sources(input.body, &input.source, "mirror join a")?;
    let source_b = std::mem::take(&mut input.source);
    let (reflected_b, reflected_sources) = reflect_join_tool(input.body, &source_b, spec)?;
    let (boolean, fused) = run_mirror_fuse(&shape_a, &reflected_b)?;
    let records = collect_mirror_fuse_history(&boolean, copied_a, reflected_sources)?;
    let candidate = input.into_candidate(spec.history, spec.document, fused, records, None);
    candidate.name_topology(spec.history, spec.document, spec.feature)
}

fn build_reflected_topology(
    solid: &NamedSolid,
    spec: MirrorTopologySpec<'_>,
    kind: MirrorOutputKind,
) -> Result<BlendNamedTopology, String> {
    let keys = mirror_body_keys(solid, spec, kind)?;
    let (shape, faces) = reflect_and_name_faces(solid, spec, kind, &keys.active_body)?;
    require_unique(&faces)?;
    let (doc, feat) = (spec.document, spec.feature);
    let edges = incident_names(doc, feat, &shape, ShapeEnum::Edge, 2, &faces)?;
    let naming = reflected_naming_spec(solid, spec, kind, keys, shape);
    let topo = BlendNamedTopology::finalize_derived_with_edges(naming, faces, edges)?;
    Ok(if kind.preserves_body() {
        topo.inherit_splits_from(solid)
    } else {
        topo
    })
}

fn reflected_naming_spec<'a>(
    solid: &NamedSolid,
    spec: MirrorTopologySpec<'a>,
    kind: MirrorOutputKind,
    keys: MirrorBodyKeys,
    shape: Shape,
) -> DerivedNamingSpec<'a> {
    DerivedNamingSpec {
        history: spec.history,
        document: spec.document,
        feature: spec.feature,
        tag: kind.tag(),
        ordinal: spec.output_index,
        primary_body: keys.primary_body,
        active_body: keys.active_body,
        deleted: keys.deleted,
        shape,
        resolution: solid_resolution(solid),
    }
}

fn reflect_and_name_faces(
    solid: &NamedSolid,
    spec: MirrorTopologySpec<'_>,
    kind: MirrorOutputKind,
    body_tag: &[u8],
) -> Result<ShapeWithSources, String> {
    let (source_shape, source_faces) = named_source_faces(solid, spec.history, spec.document)?;
    let req = face_reflection_request(spec, kind, body_tag);
    let (raw, faces) = reflect_body_with_provenance(&source_shape, &source_faces, &req)?;
    let result_shape = finalize_reflected_shape(raw, kind.is_surface())?;
    verify_face_coverage(&result_shape, &faces)?;
    Ok((result_shape, faces))
}

fn face_reflection_request<'a>(
    spec: MirrorTopologySpec<'a>,
    kind: MirrorOutputKind,
    marker: &'a [u8],
) -> ReflectionRequest<'a> {
    let label = if kind.is_surface() {
        "mirror surface input"
    } else {
        "mirror solid input"
    };
    ReflectionRequest {
        spec,
        label,
        role: "mirror-face",
        marker,
    }
}

fn finalize_reflected_shape(raw: Shape, is_surface: bool) -> Result<Shape, String> {
    if is_surface {
        return ensure_surface_shell(raw);
    }
    validate_mirror_solid(&raw, "mirror solid result")?;
    Ok(raw)
}

fn verify_face_coverage(shape: &Shape, faces: &[(Vec<u8>, Shape)]) -> Result<(), String> {
    let actual = shapes(shape, ShapeEnum::Face)?.len();
    if faces.len() != actual {
        return Err(format!(
            "mirror reflected faces {} vs result faces {actual}: expected complete provenance mapping",
            faces.len()
        ));
    }
    Ok(())
}

fn named_source_faces(
    solid: &NamedSolid,
    history: &DocumentEditHistory,
    document: DocumentGuid,
) -> Result<ShapeWithSources, String> {
    let shape = solid.native_shape(history, document)?.clone();
    let keys = solid.face_reference_keys(history, document)?;
    let faces = keys
        .into_iter()
        .map(|key| {
            let face = solid.native_face(history, document, &key)?.clone();
            Ok((key, face))
        })
        .collect::<Result<Vec<_>, String>>()?;
    Ok((shape, faces))
}

fn copy_body_with_sources(
    body: &Shape,
    sources: &[(Vec<u8>, Shape)],
    label: &str,
) -> Result<ShapeWithSources, String> {
    let mut copier =
        crate::kernel::checked_shape::copy_shape(body, label).map_err(|e| e.to_string())?;
    let copied = copy_named_sources(&mut copier, sources.to_vec())?;
    let detached = copier.shape().map_err(|e| e.to_string())?.clone();
    Ok((detached, copied))
}

fn reflect_body_with_provenance(
    body: &Shape,
    sources: &[(Vec<u8>, Shape)],
    request: &ReflectionRequest<'_>,
) -> Result<ShapeWithSources, String> {
    let (detached, copied) = copy_body_with_sources(body, sources, request.label)?;
    let mut moved =
        BRepBuilderAPITransform::with_shape(&detached, request.spec.transform, false, false)
            .map_err(|e| e.to_string())?;
    let raw = moved.shape().map_err(|e| e.to_string())?.clone();
    let tag = ReflectedEntityTag::new(
        request.spec.document,
        request.spec.feature,
        request.role,
        request.marker,
    );
    let mapped = map_reflected_entities(&moved, copied, &tag)?;
    Ok((raw, mapped))
}

fn reflect_join_tool(
    body: &Shape,
    sources: &[(Vec<u8>, Shape)],
    spec: MirrorTopologySpec<'_>,
) -> Result<ShapeWithSources, String> {
    let marker = derived_body_key(spec.document, spec.feature, "mirror", spec.output_index)?;
    let req = ReflectionRequest {
        spec,
        label: "mirror solid input",
        role: "mirror-entity",
        marker: &marker,
    };
    let (reflected, mapped) = reflect_body_with_provenance(body, sources, &req)?;
    validate_mirror_solid(&reflected, "mirror solid result")?;
    Ok((reflected, mapped))
}

fn map_reflected_entities(
    moved: &BRepBuilderAPITransform,
    sources: Vec<(Vec<u8>, Shape)>,
    tag: &ReflectedEntityTag<'_>,
) -> Result<Vec<(Vec<u8>, Shape)>, String> {
    sources
        .into_iter()
        .map(|(source_key, entity)| derive_reflected_entity(moved, source_key, &entity, tag))
        .collect()
}

fn derive_reflected_entity(
    moved: &BRepBuilderAPITransform,
    source_key: Vec<u8>,
    entity: &Shape,
    tag: &ReflectedEntityTag<'_>,
) -> Result<(Vec<u8>, Shape), String> {
    let kind = ReferenceEnvelope::decode(&source_key)
        .map_err(|e| e.to_string())?
        .kind;
    let parents = [source_key, tag.marker.to_vec()];
    let key = DerivedReferenceName::new(tag.document, tag.feature.0, kind, tag.role, &parents)?
        .encode()?;
    let reflected = moved.modified_shape(entity).map_err(|e| e.to_string())?;
    Ok((key, reflected))
}

fn run_mirror_fuse(a: &Shape, b: &Shape) -> Result<(BRepAlgoAPIBooleanOperation, Shape), String> {
    let mut boolean = BRepAlgoAPIBooleanOperation::new();
    let (mut args, mut tools) = (List::default(), List::default());
    args.append(a.clone());
    tools.append(b.clone());
    boolean.set_arguments(&args);
    boolean.set_tools(&tools);
    boolean.set_operation(Operation::Fuse);
    boolean.build().map_err(|e| e.to_string())?;
    let (done, errs) = (boolean.is_done(), boolean.has_errors());
    if !done || errs {
        return Err(format!(
            "mirror solid join: Fuse failed (is_done={done}, has_errors={errs}): expected is_done=true, has_errors=false"
        ));
    }
    let result = boolean.shape().clone();
    validate_mirror_solid(&result, "mirror join result")?;
    Ok((boolean, result))
}

fn collect_mirror_fuse_history(
    boolean: &BRepAlgoAPIBooleanOperation,
    primary: Vec<(Vec<u8>, Shape)>,
    reflected: Vec<(Vec<u8>, Shape)>,
) -> Result<Vec<BlendHistoryRecord>, String> {
    let mut records = fuse_history_records(boolean, primary, false)?;
    records.extend(fuse_history_records(boolean, reflected, true)?);
    Ok(records)
}

fn fuse_history_records(
    boolean: &BRepAlgoAPIBooleanOperation,
    sources: Vec<(Vec<u8>, Shape)>,
    transient: bool,
) -> Result<Vec<BlendHistoryRecord>, String> {
    sources
        .into_iter()
        .map(|(name, source)| {
            Ok(BlendHistoryRecord {
                generated: boolean.generated(&source).map_err(|e| e.to_string())?,
                modified: boolean.modified(&source).map_err(|e| e.to_string())?,
                deleted: boolean.is_deleted(&source).map_err(|e| e.to_string())?,
                source,
                name,
                transient,
            })
        })
        .collect()
}

fn validate_mirror_solid(shape: &Shape, label: &str) -> Result<(), String> {
    crate::kernel::checked_shape::require_geometry(shape, label).map_err(|e| e.to_string())?;
    crate::kernel::checked_shape::analytic_properties(shape, label).map_err(|e| e.to_string())?;
    Ok(())
}

fn mirror_body_keys(
    solid: &NamedSolid,
    spec: MirrorTopologySpec<'_>,
    kind: MirrorOutputKind,
) -> Result<MirrorBodyKeys, String> {
    let tag = kind.tag();
    let active_body = derived_body_key(spec.document, spec.feature, tag, spec.output_index)?;
    if !kind.preserves_body() {
        return Ok(MirrorBodyKeys::fresh(active_body));
    }
    let primary_body = solid
        .body_reference_key(spec.history, spec.document)?
        .to_vec();
    let deleted = solid.prior_non_body_keys(spec.history, spec.document, &primary_body)?;
    Ok(MirrorBodyKeys {
        primary_body,
        active_body,
        deleted,
    })
}

fn solid_resolution(body: &NamedSolid) -> Option<PrismResolution> {
    match body {
        NamedSolid::Prism(prism) => prism.certification().map(|item| item.resolution),
        NamedSolid::Derived(derived) => derived.resolution(),
    }
}
