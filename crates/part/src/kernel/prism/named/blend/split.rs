// SPDX-License-Identifier: GPL-2.0-only
//! Detached B-rep face and solid splitting using Martensite `BRepAlgoAPISplitter` (#3918).
use super::{split_tool::build_split_tool, *};
use crate::feature::split::{ResolvedSplit, SplitMode};
use martensite_tkbrep::{topexp, topods, toptools::IndexedMapOfShape};
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tkgeombase::gprop::GProps;
use martensite_tktopalgo::{
    brep_builder_api::BRepBuilderAPIMakeSolid, brep_check::BRepCheckAnalyzer, brep_gprop::BRepGProp,
};

mod ops;

impl NamedPrismSnapshot {
    /// Construct detached split candidate(s) from a named prism solid (#3918).
    pub(in crate::kernel::prism::named) fn split_candidates(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        feature: FeatureId,
        input: &ResolvedSplit,
    ) -> Result<Vec<BlendCandidate>, String> {
        build_split_candidates(
            self.blend_input_topology(history, document)?,
            history,
            document,
            feature,
            input,
        )
    }
}

pub(super) fn build_split_candidates(
    mut input: BlendInputTopology<'_>,
    history: &DocumentEditHistory,
    document: DocumentGuid,
    feature: FeatureId,
    resolved: &ResolvedSplit,
) -> Result<Vec<BlendCandidate>, String> {
    let (body, sources) = input.copy_body_and_sources("split input")?;
    let tool = build_split_tool(&body, &resolved.tool)?;
    let meta = BlendInputMeta::from_input(input, document, feature);
    dispatch_split_mode(&body, sources, meta, history, &tool, resolved)
}

fn dispatch_split_mode(
    body: &Shape,
    sources: Vec<(Vec<u8>, Shape)>,
    meta: BlendInputMeta,
    history: &DocumentEditHistory,
    tool: &super::split_tool::BuiltSplitTool,
    resolved: &ResolvedSplit,
) -> Result<Vec<BlendCandidate>, String> {
    let target = &resolved.target;
    let keep = resolved.keep_side;
    match resolved.mode {
        SplitMode::Faces => {
            ops::build_face_split_candidate(body, sources, meta, history, tool, target)
                .map(|c| vec![c])
        }
        SplitMode::Solid => {
            ops::build_solid_split_candidates(body, sources, meta, history, tool, keep)
        }
    }
}

pub(super) struct BlendInputMeta {
    pub(super) resolution: Option<PrismResolution>,
    pub(super) source_bodies: Vec<Vec<u8>>,
    pub(super) body_parent: Vec<u8>,
    pub(super) primary_body: Vec<u8>,
    pub(super) inherited_deleted: Vec<Vec<u8>>,
    pub(super) inherited_splits: SplitTopologyNames,
    pub(super) document: DocumentGuid,
    pub(super) feature: FeatureId,
}

impl BlendInputMeta {
    fn from_input(
        input: BlendInputTopology<'_>,
        document: DocumentGuid,
        feature: FeatureId,
    ) -> Self {
        Self {
            resolution: input.resolution,
            source_bodies: input.source_bodies,
            body_parent: input.body_parent,
            primary_body: input.primary_body,
            inherited_deleted: input.inherited_deleted,
            inherited_splits: input.inherited_splits,
            document,
            feature,
        }
    }

    pub(super) fn to_candidate(
        &self,
        shape: Shape,
        history: Vec<BlendHistoryRecord>,
        doc_history: &DocumentEditHistory,
    ) -> BlendCandidate {
        let input = BlendInputTopology {
            resolution: self.resolution,
            body: &shape,
            source: Vec::new(),
            source_bodies: self.source_bodies.clone(),
            body_parent: self.body_parent.clone(),
            primary_body: self.primary_body.clone(),
            inherited_deleted: self.inherited_deleted.clone(),
            inherited_splits: self.inherited_splits.clone(),
        };
        input.into_candidate(doc_history, self.document, shape.clone(), history, None)
    }
}

pub(super) fn solid_from_shells(shells: &[Shape]) -> Result<Shape, String> {
    let first = topods::shell(&shells[0]).map_err(|cause| cause.to_string())?;
    let mut maker =
        BRepBuilderAPIMakeSolid::from_shell(&first).map_err(|cause| cause.to_string())?;
    for shell in &shells[1..] {
        let s = topods::shell(shell).map_err(|cause| cause.to_string())?;
        maker.add(&s).map_err(|cause| cause.to_string())?;
    }
    maker
        .solid()
        .map(Shape::from)
        .map_err(|cause| format!("split solid assembly: {cause}"))
}

pub(super) fn validate_solid(solid: &Shape, label: &str) -> Result<(), String> {
    crate::kernel::checked_shape::require_geometry(solid, label)
        .map_err(|cause| cause.to_string())?;
    let valid = BRepCheckAnalyzer::new(solid, true, false, false)
        .and_then(|analyzer| analyzer.is_valid())
        .map_err(|cause| format!("{label} BRepCheck failed: {cause}"))?;
    if !valid {
        return Err(format!(
            "{label}: resulting solid failed BRepCheck validation"
        ));
    }
    Ok(())
}

pub(super) fn signed_center_distance(
    solid: &Shape,
    origin: [f64; 3],
    normal: [f64; 3],
) -> Result<f64, String> {
    let mut props = GProps::new();
    BRepGProp::volume_properties(solid, &mut props, false, false, false)
        .map_err(|cause| format!("split solid center of mass: {cause}"))?;
    let com = props.centre_of_mass();
    Ok((com.x() - origin[0]) * normal[0]
        + (com.y() - origin[1]) * normal[1]
        + (com.z() - origin[2]) * normal[2])
}

pub(super) fn named_face_source<'a>(
    sources: &'a [(Vec<u8>, Shape)],
    key: &[u8],
) -> Result<&'a Shape, String> {
    let matches: Vec<_> = sources
        .iter()
        .filter(|(name, _)| name == key)
        .map(|(_, shape)| shape)
        .collect();
    let [shape] = matches.as_slice() else {
        return Err(format!(
            "split {}, matches {}: expected one named face in source body",
            diagnostics::format_key_summary(key),
            matches.len()
        ));
    };
    let label = diagnostics::format_shape_label(None, key, shape);
    topods::face(shape).map_err(|cause| format!("split {label}: expected a face: {cause}"))?;
    Ok(shape)
}

pub(super) fn collect_entities(shape: &Shape, kind: ShapeEnum) -> Result<Vec<Shape>, String> {
    let mut map = IndexedMapOfShape::default();
    topexp::map_shapes_of_type(shape, kind, &mut map).map_err(|cause| cause.to_string())?;
    (1..=map.extent())
        .map(|index| {
            map.find_key(index)
                .cloned()
                .map_err(|cause| cause.to_string())
        })
        .collect()
}

pub(super) fn collect_all_subshapes(shape: &Shape) -> Result<Vec<Shape>, String> {
    let mut all = Vec::new();
    for kind in [ShapeEnum::Face, ShapeEnum::Edge, ShapeEnum::Vertex] {
        all.extend(collect_entities(shape, kind)?);
    }
    Ok(all)
}
