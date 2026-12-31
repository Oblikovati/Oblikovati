// SPDX-License-Identifier: GPL-2.0-only
//! Name derived-part result topology from exact face, edge, and vertex incidence.
use super::{result_names::require_unique, section_body::incident_names, *};
use crate::identity::SemanticReferenceName;

macro_rules! tagged_shell_ctors {
    (@preserving $($name:ident => $tag:literal),+ $(,)?) => {
        $(
            pub(crate) fn $name(input: PreservedDerivedBody<'_>) -> Result<Self, String> {
                Self::from_tagged_shell_preserving_body($tag, input)
            }
        )+
    };
    ($($name:ident => $tag:literal),+ $(,)?) => {
        $(
            pub(crate) fn $name(
                history: &DocumentEditHistory,
                document: DocumentGuid,
                feature: FeatureId,
                shape: Shape,
                resolution: Option<PrismResolution>,
            ) -> Result<Self, String> {
                Self::from_tagged_shell(history, document, feature, $tag, shape, resolution)
            }
        )+
    };
}

/// Inputs for naming a derived body while preserving an existing primary body key.
pub(crate) struct PreservedDerivedBody<'a> {
    pub(crate) history: &'a DocumentEditHistory,
    pub(crate) document: DocumentGuid,
    pub(crate) feature: FeatureId,
    pub(crate) primary_body: Vec<u8>,
    pub(crate) deleted: Vec<Vec<u8>>,
    pub(crate) shape: Shape,
    pub(crate) resolution: Option<PrismResolution>,
}

impl<'a> PreservedDerivedBody<'a> {
    fn into_spec(self, tag: &'a str) -> Result<DerivedNamingSpec<'a>, String> {
        let active_body = derived_body_key(self.document, self.feature, tag, 1)?;
        Ok(DerivedNamingSpec {
            history: self.history,
            document: self.document,
            feature: self.feature,
            tag,
            ordinal: 1,
            primary_body: self.primary_body,
            active_body,
            deleted: self.deleted,
            shape: self.shape,
            resolution: self.resolution,
        })
    }
}

pub(super) struct DerivedNamingSpec<'a> {
    pub(super) history: &'a DocumentEditHistory,
    pub(super) document: DocumentGuid,
    pub(super) feature: FeatureId,
    pub(super) tag: &'a str,
    pub(super) ordinal: u64,
    pub(super) primary_body: Vec<u8>,
    pub(super) active_body: Vec<u8>,
    pub(super) deleted: Vec<Vec<u8>>,
    pub(super) shape: Shape,
    pub(super) resolution: Option<PrismResolution>,
}

impl BlendNamedTopology {
    pub(in crate::kernel::prism::named::blend) fn raw_shape(&self) -> &Shape {
        &self.shape
    }

    pub(crate) fn with_prior_splits(mut self, splits: SplitTopologyNames) -> Self {
        if !splits.is_empty() {
            std::sync::Arc::make_mut(&mut self.data).splits = splits;
        }
        self
    }

    pub(crate) fn inherit_splits_from(self, source: &NamedSolid) -> Self {
        match source.split_topology_keys() {
            Some(splits) if !splits.is_empty() => self.with_prior_splits(splits.clone()),
            _ => self,
        }
    }

    pub(super) fn from_derived_ordinal(
        history: &DocumentEditHistory,
        document: DocumentGuid,
        feature: FeatureId,
        tag: &str,
        ordinal: u64,
        shape: Shape,
        resolution: Option<PrismResolution>,
    ) -> Result<Self, String> {
        let spec = new_derived_spec(
            history,
            (document, feature, tag, ordinal),
            shape,
            resolution,
        )?;
        Self::from_derived_with_bodies(spec)
    }

    pub(crate) fn from_derived(
        history: &DocumentEditHistory,
        document: DocumentGuid,
        feature: FeatureId,
        shape: Shape,
        resolution: Option<PrismResolution>,
    ) -> Result<Self, String> {
        Self::from_derived_ordinal(
            history,
            document,
            feature,
            "derived-part",
            1,
            shape,
            resolution,
        )
    }

    /// Name one body of an imported file. The first one has the names of a file with one body.
    pub(crate) fn from_import(
        history: &DocumentEditHistory,
        (document, feature, output): (DocumentGuid, FeatureId, u32),
        shape: Shape,
        resolution: Option<PrismResolution>,
    ) -> Result<Self, String> {
        let (tag, ordinal) = ("derived-part", u64::from(output) + 1);
        Self::from_derived_ordinal(history, document, feature, tag, ordinal, shape, resolution)
    }

    /// Name one body of a derived part with a stable caller-supplied ordinal.
    pub(crate) fn from_derived_with_ordinal(
        history: &DocumentEditHistory,
        (document, feature, ordinal): (DocumentGuid, FeatureId, u64),
        shape: Shape,
        resolution: Option<PrismResolution>,
    ) -> Result<Self, String> {
        Self::from_derived_ordinal(
            history,
            document,
            feature,
            "derived-part",
            ordinal,
            shape,
            resolution,
        )
    }

    pub(crate) fn from_simplify_envelope(
        history: &DocumentEditHistory,
        document: DocumentGuid,
        feature: FeatureId,
        output_index: u32,
        shape: Shape,
        resolution: Option<PrismResolution>,
    ) -> Result<Self, String> {
        let ordinal = u64::from(output_index).saturating_add(1);
        Self::from_derived_ordinal(
            history, document, feature, "simplify", ordinal, shape, resolution,
        )
    }

    pub(crate) fn from_derived_preserving_body(
        input: PreservedDerivedBody<'_>,
    ) -> Result<Self, String> {
        Self::from_tagged_preserving_body("thicken-offset", input)
    }

    pub(crate) fn from_tagged_preserving_body(
        tag: &str,
        input: PreservedDerivedBody<'_>,
    ) -> Result<Self, String> {
        let spec = input.into_spec(tag)?;
        Self::from_derived_with_bodies(spec)
    }

    pub(crate) fn from_tagged_shell_preserving_body(
        tag: &str,
        input: PreservedDerivedBody<'_>,
    ) -> Result<Self, String> {
        let spec = input.into_spec(tag)?;
        Self::from_tagged_shell_with_bodies(spec)
    }

    pub(super) fn from_derived_with_bodies(spec: DerivedNamingSpec<'_>) -> Result<Self, String> {
        let faces = tag_derived_entities(&spec, "derived-part", ShapeEnum::Face)?;
        require_unique(&faces)?;
        let edges = derived_incident(&spec, ShapeEnum::Edge, 2, &faces)?;
        Self::finalize_derived_with_edges(spec, faces, edges)
    }

    pub(super) fn finalize_derived_with_edges(
        spec: DerivedNamingSpec<'_>,
        faces: Vec<(Vec<u8>, Shape)>,
        edges: Vec<(Vec<u8>, Shape)>,
    ) -> Result<Self, String> {
        let vertices = derived_incident(&spec, ShapeEnum::Vertex, 3, &edges)?;
        let entries = collect_derived_entries(&spec, faces, edges, vertices);
        let (bindings, live) = bind_derived_entries(spec.history, spec.document, entries)?;
        Ok(Self::from_derived_bindings(
            spec.resolution,
            live,
            spec.deleted,
            bindings,
            spec.active_body,
            spec.primary_body,
            spec.shape,
        ))
    }

    tagged_shell_ctors!(
        from_unwrap_shell => "unwrap",
        from_offset_shell => "thicken-offset",
        from_boundary_patch_shell => "boundary-patch",
        from_ruled_surface_shell => "ruled-surface",
        from_fit_mesh_face_shell => "fit-mesh-face",
        from_stitch_shell => "stitch",
    );

    tagged_shell_ctors!(@preserving
        from_extended_shell_preserving_body => "extend-surface",
        from_wrapped_cylinder_preserving_body => "wrapped-cylinder",
        from_trimmed_shell_preserving_body => "surface-trim",
        from_repair_shape_preserving_body => "repair-bodies",
    );

    pub(crate) fn from_copy_object_shell(
        history: &DocumentEditHistory,
        document: DocumentGuid,
        feature: FeatureId,
        tag: &str,
        shape: Shape,
        resolution: Option<PrismResolution>,
    ) -> Result<Self, String> {
        Self::from_tagged_shell(history, document, feature, tag, shape, resolution)
    }

    pub(crate) fn from_copy_object_shell_preserving_body(
        tag: &str,
        input: PreservedDerivedBody<'_>,
    ) -> Result<Self, String> {
        Self::from_tagged_shell_preserving_body(tag, input)
    }

    pub(crate) fn from_freeform_solid(
        history: &DocumentEditHistory,
        document: DocumentGuid,
        feature: FeatureId,
        shape: Shape,
        resolution: Option<PrismResolution>,
    ) -> Result<Self, String> {
        if matches!(shape.shape_type(), Ok(ShapeEnum::Shell)) {
            return Self::from_tagged_shell(
                history,
                document,
                feature,
                "freeform-surface",
                shape,
                resolution,
            );
        }
        Self::from_tagged_shell(history, document, feature, "freeform", shape, resolution)
    }

    pub(crate) fn from_non_parametric_base(
        history: &DocumentEditHistory,
        document: DocumentGuid,
        feature: FeatureId,
        output_type: crate::feature::non_parametric_base::NonParametricBaseOutputType,
        has_faces: bool,
        shape: Shape,
        resolution: Option<PrismResolution>,
    ) -> Result<Self, String> {
        use crate::feature::non_parametric_base::NonParametricBaseOutputType;
        let tag = match output_type {
            NonParametricBaseOutputType::Solid => "base-solid",
            NonParametricBaseOutputType::Surface => "base-surface",
            NonParametricBaseOutputType::Composite if has_faces => "base-surface",
            NonParametricBaseOutputType::Composite => "base-wire",
        };
        Self::from_tagged_shell(history, document, feature, tag, shape, resolution)
    }

    pub(crate) fn from_tagged_shell(
        history: &DocumentEditHistory,
        document: DocumentGuid,
        feature: FeatureId,
        tag: &str,
        shape: Shape,
        resolution: Option<PrismResolution>,
    ) -> Result<Self, String> {
        let spec = new_derived_spec(history, (document, feature, tag, 1), shape, resolution)?;
        Self::from_tagged_shell_with_bodies(spec)
    }

    /// Name a surface body whose edges keep the numbers of its source. `numbers` has the number of
    /// each edge of `shape`; a later edge keeps its own place.
    pub(crate) fn from_renumbered_surface(
        history: &DocumentEditHistory,
        (document, feature): (DocumentGuid, FeatureId),
        (shape, numbers): (Shape, &[usize]),
        resolution: Option<PrismResolution>,
    ) -> Result<Self, String> {
        let names = (document, feature, "base-surface", 1);
        let spec = new_derived_spec(history, names, shape, resolution)?;
        let faces = tag_derived_entities(&spec, spec.tag, ShapeEnum::Face)?;
        let mut edges = tag_derived_entities(&spec, spec.tag, ShapeEnum::Edge)?;
        renumber(&mut edges, numbers);
        Self::finalize_derived_with_edges(spec, faces, edges)
    }

    pub(super) fn from_tagged_shell_with_bodies(
        spec: DerivedNamingSpec<'_>,
    ) -> Result<Self, String> {
        let faces = tag_derived_entities(&spec, spec.tag, ShapeEnum::Face)?;
        let edges = tag_derived_entities(&spec, spec.tag, ShapeEnum::Edge)?;
        Self::finalize_derived_with_edges(spec, faces, edges)
    }
}

/// Give shape `i` the name of place `numbers[i]`. The sides of a closed surface share an edge, thus it
/// has fewer edges than numbers, and it keeps the sequence of the kernel.
fn renumber(edges: &mut [(Vec<u8>, Shape)], numbers: &[usize]) {
    if numbers.len() > edges.len() {
        return;
    }
    let shapes: Vec<_> = edges.iter().map(|(_, shape)| shape.clone()).collect();
    for (shape, number) in shapes.into_iter().zip(numbers) {
        edges[*number].1 = shape;
    }
}

pub(super) fn new_derived_spec<'a>(
    history: &'a DocumentEditHistory,
    (document, feature, tag, ordinal): (DocumentGuid, FeatureId, &'a str, u64),
    shape: Shape,
    resolution: Option<PrismResolution>,
) -> Result<DerivedNamingSpec<'a>, String> {
    let body = derived_body_key(document, feature, tag, ordinal)?;
    Ok(DerivedNamingSpec {
        history,
        document,
        feature,
        tag,
        ordinal,
        primary_body: body.clone(),
        active_body: body,
        deleted: Vec::new(),
        shape,
        resolution,
    })
}

pub(super) fn derived_body_key(
    document: DocumentGuid,
    feature: FeatureId,
    tag: &str,
    ordinal: u64,
) -> Result<Vec<u8>, String> {
    SemanticReferenceName::new(document, feature.0, 4, tag, "body", &[ordinal])?.encode()
}

pub(super) fn bind_derived_entries(
    history: &DocumentEditHistory,
    document: DocumentGuid,
    entries: Vec<(Vec<u8>, Shape)>,
) -> Result<(ExactReferenceBindings<Shape>, Vec<Vec<u8>>), String> {
    let bindings = ExactReferenceBindings::from_entries(
        document,
        history.evaluation_scope(),
        entries.clone(),
    )?;
    verify_round_trip(&bindings, history, document, &entries)?;
    let live = bindings
        .encoded_keys(history, document)?
        .map(<[u8]>::to_vec)
        .collect();
    Ok((bindings, live))
}

fn collect_derived_entries(
    spec: &DerivedNamingSpec<'_>,
    faces: Vec<(Vec<u8>, Shape)>,
    edges: Vec<(Vec<u8>, Shape)>,
    vertices: Vec<(Vec<u8>, Shape)>,
) -> Vec<(Vec<u8>, Shape)> {
    let mut entries = vec![(spec.active_body.clone(), spec.shape.clone())];
    if spec.primary_body != spec.active_body {
        entries.push((spec.primary_body.clone(), spec.shape.clone()));
    }
    entries.extend(faces);
    entries.extend(edges);
    entries.extend(vertices);
    entries
}

fn tag_derived_entities(
    spec: &DerivedNamingSpec<'_>,
    tag: &str,
    kind: ShapeEnum,
) -> Result<Vec<(Vec<u8>, Shape)>, String> {
    let (ref_kind, role) = derived_kind_role(kind)?;
    let (doc, fid) = (spec.document, spec.feature.0);
    shapes(&spec.shape, kind)?
        .into_iter()
        .enumerate()
        .map(|(index, entity)| {
            let ordinals = entity_ordinals(spec.ordinal, index);
            let name =
                SemanticReferenceName::new(doc, fid, ref_kind, tag, role, &ordinals)?.encode()?;
            Ok((name, entity))
        })
        .collect()
}

fn derived_kind_role(kind: ShapeEnum) -> Result<(u32, &'static str), String> {
    match kind {
        ShapeEnum::Face => Ok((1, "face")),
        ShapeEnum::Edge => Ok((2, "edge")),
        _ => Err(format!(
            "derived entity kind {kind:?}: expected face or edge"
        )),
    }
}

fn derived_incident(
    spec: &DerivedNamingSpec<'_>,
    kind: ShapeEnum,
    ref_kind: u32,
    parents: &[(Vec<u8>, Shape)],
) -> Result<Vec<(Vec<u8>, Shape)>, String> {
    incident_names(
        spec.document,
        spec.feature,
        &spec.shape,
        kind,
        ref_kind,
        parents,
    )
}

fn entity_ordinals(body_ordinal: u64, entity_index: usize) -> Vec<u64> {
    let index = (entity_index + 1) as u64;
    if body_ordinal <= 1 {
        vec![index]
    } else {
        vec![body_ordinal, index]
    }
}
