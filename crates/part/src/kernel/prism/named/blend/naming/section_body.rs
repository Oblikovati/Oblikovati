// SPDX-License-Identifier: GPL-2.0-only
use super::{result_names::require_unique, *};
use crate::identity::CheckedParent;

impl BlendNamedTopology {
    pub(in crate::kernel::prism::named) fn from_lump_entries(
        history: &DocumentEditHistory,
        document: DocumentGuid,
        body: Vec<u8>,
        shape: Shape,
        resolution: PrismResolution,
        subentities: Vec<(Vec<u8>, Shape)>,
    ) -> Result<Self, String> {
        bind_section_body(
            history,
            document,
            body,
            shape,
            resolution,
            None,
            subentities,
        )
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn bind_named_faces_and_edges_section_body(
    history: &DocumentEditHistory,
    document: DocumentGuid,
    feature: FeatureId,
    body: Vec<u8>,
    shape: Shape,
    resolution: PrismResolution,
    achieved_tolerance: Option<PrismAchievedTolerance>,
    faces: Vec<(Vec<u8>, Shape)>,
    edges: Vec<(Vec<u8>, Shape)>,
) -> Result<BlendNamedTopology, String> {
    let vertices = incident_names(document, feature, &shape, ShapeEnum::Vertex, 3, &edges)?;
    let subentities = faces.into_iter().chain(edges).chain(vertices).collect();
    bind_section_body(
        history,
        document,
        body,
        shape,
        resolution,
        achieved_tolerance,
        subentities,
    )
}

#[allow(clippy::too_many_arguments)]
pub(super) fn bind_named_faces_section_body(
    history: &DocumentEditHistory,
    document: DocumentGuid,
    feature: FeatureId,
    body: Vec<u8>,
    shape: Shape,
    resolution: PrismResolution,
    achieved_tolerance: Option<PrismAchievedTolerance>,
    faces: Vec<(Vec<u8>, Shape)>,
) -> Result<BlendNamedTopology, String> {
    require_unique(&faces)?;
    let edges = incident_names(document, feature, &shape, ShapeEnum::Edge, 2, &faces)?;
    bind_named_faces_and_edges_section_body(
        history,
        document,
        feature,
        body,
        shape,
        resolution,
        achieved_tolerance,
        faces,
        edges,
    )
}

pub(super) fn bind_section_body(
    history: &DocumentEditHistory,
    document: DocumentGuid,
    body: Vec<u8>,
    shape: Shape,
    resolution: PrismResolution,
    achieved_tolerance: Option<PrismAchievedTolerance>,
    subentities: Vec<(Vec<u8>, Shape)>,
) -> Result<BlendNamedTopology, String> {
    let entries: Vec<_> = std::iter::once((body.clone(), shape.clone()))
        .chain(subentities)
        .collect();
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
    Ok(BlendNamedTopology {
        data: std::sync::Arc::new(BlendNamedData {
            resolution: Some(resolution),
            achieved_tolerance,
            live,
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
            cached_topology_summary: std::sync::Arc::new(std::sync::OnceLock::new()),
        }),
        bindings,
    })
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
    let checked = parents
        .iter()
        .map(|(name, _)| CheckedParent::new(name))
        .collect::<Result<Vec<_>, _>>()?;
    let mut names = shapes(solid, kind)?
        .into_iter()
        .map(|shape| {
            let parent_indices = incidence.parent_indices(&shape);
            if parent_indices.is_empty() {
                return Err(format!(
                    "blend result kind {reference_kind}: expected named incident entities"
                ));
            }
            let parent_names: Vec<_> = parent_indices.iter().map(|&idx| &checked[idx]).collect();
            let name = DerivedReferenceName::from_checked(
                document,
                feature.0,
                reference_kind,
                "incidence",
                &parent_names,
            )?
            .encode()?;
            Ok((name, shape))
        })
        .collect::<Result<Vec<_>, String>>()?;
    disambiguate_incident_names(document, feature, reference_kind, &mut names)?;
    require_unique(&names)?;
    Ok(names)
}

fn disambiguate_incident_names(
    document: DocumentGuid,
    feature: FeatureId,
    reference_kind: u32,
    names: &mut [(Vec<u8>, Shape)],
) -> Result<(), String> {
    let mut groups: BTreeMap<Vec<u8>, Vec<usize>> = BTreeMap::new();
    for (idx, (name, _)) in names.iter().enumerate() {
        groups.entry(name.clone()).or_default().push(idx);
    }
    for (base_name, indices) in groups {
        if indices.len() <= 1 {
            continue;
        }
        let mut keyed: Vec<(usize, [i64; 6])> = indices
            .into_iter()
            .map(|idx| Ok((idx, result_names::geometric_sort_key(&names[idx].1)?)))
            .collect::<Result<_, String>>()?;
        keyed.sort_by_key(|(_, key)| *key);
        for (rank, (idx, _)) in keyed.into_iter().enumerate() {
            let tag = crate::identity::SemanticReferenceName::new(
                document,
                feature.0,
                reference_kind,
                "incidence",
                "ordinal",
                &[(rank + 1) as u64],
            )?
            .encode()?;
            names[idx].0 = DerivedReferenceName::new(
                document,
                feature.0,
                reference_kind,
                "incidence-ordinal",
                &[base_name.clone(), tag],
            )?
            .encode()?;
        }
    }
    Ok(())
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
