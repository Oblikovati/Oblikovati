// SPDX-License-Identifier: GPL-2.0-only
use super::{
    result_names::{require_different_neighbors, require_unique},
    *,
};
use crate::identity::CheckedParent;

pub(super) struct SectionBodyTarget<'a> {
    pub(super) history: &'a DocumentEditHistory,
    pub(super) document: DocumentGuid,
    pub(super) feature: FeatureId,
    pub(super) body: Vec<u8>,
    pub(super) shape: Shape,
    pub(super) resolution: PrismResolution,
    pub(super) achieved: Option<PrismAchievedTolerance>,
}

impl<'a> SectionBodyTarget<'a> {
    pub(super) fn new(
        (history, document, feature): (&'a DocumentEditHistory, DocumentGuid, FeatureId),
        body: Vec<u8>,
        shape: Shape,
        resolution: PrismResolution,
        achieved: Option<PrismAchievedTolerance>,
    ) -> Self {
        Self {
            history,
            document,
            feature,
            body,
            shape,
            resolution,
            achieved,
        }
    }
}

pub(super) fn empty_blend_data(shape: Shape, body: Vec<u8>) -> BlendNamedData {
    BlendNamedData {
        resolution: None,
        achieved_tolerance: None,
        live: LiveNames::default(),
        deleted: Vec::new(),
        splits: BTreeMap::new(),
        active_body: body.clone(),
        primary_body: body,
        shape,
        thread_overlays: Vec::new(),
        mark_overlays: Vec::new(),
        finish_face_colors: BTreeMap::new(),
        cached_properties: None,
        cached_face_volumes: None,
        cached_body_properties: std::sync::Arc::new(std::sync::OnceLock::new()),
        sight_index: std::sync::Arc::new(std::sync::OnceLock::new()),
        cached_topology_summary: std::sync::Arc::new(std::sync::OnceLock::new()),
    }
}

impl BlendNamedTopology {
    pub(in crate::kernel::prism::named) fn from_lump_entries(
        history: &DocumentEditHistory,
        document: DocumentGuid,
        body: Vec<u8>,
        shape: Shape,
        resolution: PrismResolution,
        subentities: Vec<(Vec<u8>, Shape)>,
    ) -> Result<Self, String> {
        let target = SectionBodyTarget {
            history,
            document,
            feature: FeatureId(0),
            body,
            shape,
            resolution,
            achieved: None,
        };
        bind_section_body(target, subentities)
    }
}

pub(super) fn bind_named_faces_and_edges_section_body(
    target: SectionBodyTarget<'_>,
    faces: Vec<(Vec<u8>, Shape)>,
    edges: Vec<(Vec<u8>, Shape)>,
) -> Result<BlendNamedTopology, String> {
    let verts = incident_names(
        target.document,
        target.feature,
        &target.shape,
        ShapeEnum::Vertex,
        3,
        &edges,
    )?;
    let subs = faces.into_iter().chain(edges).chain(verts).collect();
    bind_section_body(target, subs)
}

pub(super) fn bind_named_faces_section_body(
    target: SectionBodyTarget<'_>,
    faces: Vec<(Vec<u8>, Shape)>,
) -> Result<BlendNamedTopology, String> {
    require_unique(&faces)?;
    let edges = incident_names(
        target.document,
        target.feature,
        &target.shape,
        ShapeEnum::Edge,
        2,
        &faces,
    )?;
    bind_named_faces_and_edges_section_body(target, faces, edges)
}

pub(super) fn bind_section_body(
    target: SectionBodyTarget<'_>,
    subentities: Vec<(Vec<u8>, Shape)>,
) -> Result<BlendNamedTopology, String> {
    let entries: Vec<_> = std::iter::once((target.body.clone(), target.shape.clone()))
        .chain(subentities)
        .collect();
    let scope = target.history.evaluation_scope();
    let (bindings, live) = verified_bindings((target.history, target.document), scope, entries)?;
    let data = build_section_data(target, live);
    Ok(BlendNamedTopology {
        data: std::sync::Arc::new(data),
        bindings,
    })
}

fn build_section_data(target: SectionBodyTarget<'_>, live: LiveNames) -> BlendNamedData {
    let mut data = empty_blend_data(target.shape, target.body);
    data.resolution = Some(target.resolution);
    data.achieved_tolerance = target.achieved;
    data.live = live;
    data
}

pub(super) fn incident_names(
    document: DocumentGuid,
    feature: FeatureId,
    solid: &Shape,
    kind: ShapeEnum,
    reference_kind: u32,
    parents: &[(Vec<u8>, Shape)],
) -> Result<Vec<(Vec<u8>, Shape)>, String> {
    let incidence = history_index::UpperIncidenceIndex::build(parents, kind)?;
    let checked = checked_parents(parents)?;
    let ctx = (document, feature, reference_kind);
    let mut names = shapes(solid, kind)?
        .into_iter()
        .map(|s| name_incident_entity(ctx, &incidence, &checked, s))
        .collect::<Result<Vec<_>, _>>()?;
    disambiguate_incident_names(ctx, &mut names)?;
    sort_different_names(&mut names)?;
    Ok(names)
}

/// The index of the body needs the names in this order, and equal names are neighbors in it.
fn sort_different_names(names: &mut [(Vec<u8>, Shape)]) -> Result<(), String> {
    names.sort_by(|(one, _), (other, _)| one.cmp(other));
    require_different_neighbors(names)
}

fn checked_parents(parents: &[(Vec<u8>, Shape)]) -> Result<Vec<CheckedParent<'_>>, String> {
    CheckedParent::list(parents.iter().map(|(name, _)| name.as_slice()))
}

fn name_incident_entity(
    (doc, feat, ref_kind): (DocumentGuid, FeatureId, u32),
    incidence: &history_index::UpperIncidenceIndex,
    checked: &[CheckedParent<'_>],
    shape: Shape,
) -> Result<(Vec<u8>, Shape), String> {
    let indices = incidence.parent_indices(&shape);
    if indices.is_empty() {
        return Err(format!(
            "blend result kind {ref_kind}: expected named incident entities"
        ));
    }
    let names: Vec<_> = indices.iter().map(|&idx| &checked[idx]).collect();
    let owner = (doc, feat.0, ref_kind);
    let key = DerivedReferenceName::encode_checked(owner, "incidence", &names)?;
    Ok((key, shape))
}

pub(super) fn disambiguate_incident_names(
    ctx: (DocumentGuid, FeatureId, u32),
    names: &mut [(Vec<u8>, Shape)],
) -> Result<(), String> {
    // Equal names are neighbors in this order, and they keep their sequence.
    let mut order: Vec<usize> = (0..names.len()).collect();
    order.sort_by(|one, other| names[*one].0.cmp(&names[*other].0));
    let groups = order.chunk_by(|one, other| names[*one].0 == names[*other].0);
    let repeated: Vec<Vec<usize>> = groups
        .filter(|group| group.len() > 1)
        .map(<[usize]>::to_vec)
        .collect();
    for indices in repeated {
        let base = names[indices[0]].0.clone();
        disambiguate_incident_group(ctx, &base, indices, names)?;
    }
    Ok(())
}

fn disambiguate_incident_group(
    ctx: (DocumentGuid, FeatureId, u32),
    base_name: &[u8],
    indices: Vec<usize>,
    names: &mut [(Vec<u8>, Shape)],
) -> Result<(), String> {
    let mut keyed: Vec<_> = indices
        .into_iter()
        .map(|idx| Ok((idx, result_names::geometric_sort_key(&names[idx].1)?)))
        .collect::<Result<_, String>>()?;
    keyed.sort_by_key(|(_, key)| *key);
    for (rank, (idx, _)) in keyed.into_iter().enumerate() {
        names[idx].0 = ordinal_incident_name(ctx, base_name, rank + 1)?;
    }
    Ok(())
}

fn ordinal_incident_name(
    (doc, feat, kind): (DocumentGuid, FeatureId, u32),
    base_name: &[u8],
    ordinal: usize,
) -> Result<Vec<u8>, String> {
    let tag = ordinal_tag(doc, feat, kind, ordinal)?;
    DerivedReferenceName::new(
        doc,
        feat.0,
        kind,
        "incidence-ordinal",
        &[base_name.to_vec(), tag],
    )?
    .encode()
}

fn ordinal_tag(
    doc: DocumentGuid,
    feat: FeatureId,
    kind: u32,
    ordinal: usize,
) -> Result<Vec<u8>, String> {
    crate::identity::SemanticReferenceName::new(
        doc,
        feat.0,
        kind,
        "incidence",
        "ordinal",
        &[ordinal as u64],
    )?
    .encode()
}
pub(super) fn name_open_shell_edges(
    shell: &Shape,
    trims: [(Vec<u8>, Shape); 2],
    name: &impl Fn(u32, &str) -> Result<Vec<u8>, String>,
) -> Result<Vec<(Vec<u8>, Shape)>, String> {
    let mut other = shapes(shell, ShapeEnum::Edge)?
        .into_iter()
        .filter(|edge| trims.iter().all(|(_, trim)| !edge.is_same(trim)));
    let seam = other.next();
    if other.next().is_some() {
        return Err("section shell has more than one unnamed seam".into());
    }
    let seam = seam
        .map(|shape| Ok::<_, String>((name(2, "seam")?, shape)))
        .transpose()?;
    Ok(trims.into_iter().chain(seam).collect())
}
