// SPDX-License-Identifier: GPL-2.0-only
//! Extract and name multiple disconnected solids produced by a Boolean Cut/Intersect (#4365).
use super::{history_index, result_names::ResultNames, *};
use std::collections::BTreeSet;

impl BlendCandidate {
    /// Name one or more disconnected solids produced by a Boolean operation (#4365).
    /// Example: `candidate.name_boolean_topologies(&history, document, feature)?`.
    pub(in crate::kernel::prism::named) fn name_boolean_topologies(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        feature: FeatureId,
    ) -> Result<Vec<BlendNamedTopology>, String> {
        let solids = shapes(&self.shape, ShapeEnum::Solid)?;
        if !self.allow_split || solids.len() <= 1 {
            return self
                .name_topology(history, document, feature)
                .map(|named| vec![named]);
        }
        self.require_current_scope(history, document, feature)?;
        let names = self.result_names(document, feature)?;
        let sorted = sort_split_solids(solids)?;
        sorted
            .into_iter()
            .enumerate()
            .map(|(index, (solid, props))| {
                self.bind_boolean_lump(history, document, feature, index, solid, props, &names)
            })
            .collect()
    }

    fn require_current_scope(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        feature: FeatureId,
    ) -> Result<(), String> {
        if document == self.document && self.scope.is_current(history) {
            return Ok(());
        }
        Err(format!(
            "boolean split document {document}, feature {feature:?}: expected the current source evaluation in {}",
            self.document
        ))
    }

    #[allow(clippy::too_many_arguments)]
    fn bind_boolean_lump(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        feature: FeatureId,
        index: usize,
        solid: Shape,
        props: crate::kernel::ReleaseProbeProperties,
        names: &ResultNames,
    ) -> Result<BlendNamedTopology, String> {
        let body = encode_split_body_key(document, feature, index, &self.body_parent)?;
        let entries = partition_lump_entries(&solid, &body, &names.entries)?;
        let live_keys: Vec<Vec<u8>> = entries.iter().map(|(k, _)| k.clone()).collect();
        let lump_splits = filter_lump_splits(&names.splits, &live_keys);
        let deleted = history_index::deleted_inputs_for(
            &solid,
            &self.history,
            &self.inherited_deleted,
            &live_keys,
            &lump_splits,
        )?;
        let mut splits = self.inherited_splits.clone();
        splits.extend(lump_splits);
        let (bindings, live) = self.verify_lump_bindings(history, document, entries)?;
        Ok(self.build_lump_topology(body, solid, props, live, deleted, splits, bindings))
    }

    fn verify_lump_bindings(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        entries: Vec<(Vec<u8>, Shape)>,
    ) -> Result<(ExactReferenceBindings<Shape>, Vec<Vec<u8>>), String> {
        let expected = entries.clone();
        let bindings = ExactReferenceBindings::from_entries(document, self.scope.clone(), entries)?;
        verify_round_trip(&bindings, history, document, &expected)?;
        let live = bindings
            .encoded_keys(history, document)?
            .map(<[u8]>::to_vec)
            .collect();
        Ok((bindings, live))
    }

    #[allow(clippy::too_many_arguments)]
    fn build_lump_topology(
        &self,
        body: Vec<u8>,
        solid: Shape,
        props: crate::kernel::ReleaseProbeProperties,
        live: Vec<Vec<u8>>,
        deleted: Vec<Vec<u8>>,
        splits: SplitTopologyNames,
        bindings: ExactReferenceBindings<Shape>,
    ) -> BlendNamedTopology {
        BlendNamedTopology {
            data: std::sync::Arc::new(BlendNamedData {
                resolution: self.resolution,
                achieved_tolerance: self.achieved_tolerance,
                live,
                deleted,
                splits,
                active_body: body.clone(),
                primary_body: body,
                shape: solid,
                thread_overlays: Vec::new(),
                mark_overlays: Vec::new(),
                finish_face_colors: BTreeMap::new(),
                cached_properties: Some(props),
                cached_face_volumes: None,
                cached_body_properties: std::sync::Arc::new(std::sync::OnceLock::new()),
                cached_topology_summary: std::sync::Arc::new(std::sync::OnceLock::new()),
            }),
            bindings,
        }
    }
}

fn encode_split_body_key(
    document: DocumentGuid,
    feature: FeatureId,
    index: usize,
    body_parent: &[u8],
) -> Result<Vec<u8>, String> {
    let tag = format!("split-{}", index + 1);
    DerivedReferenceName::new(
        document,
        feature.0,
        4,
        &tag,
        std::slice::from_ref(&body_parent.to_vec()),
    )?
    .encode()
}

fn partition_lump_entries(
    solid: &Shape,
    body_key: &[u8],
    all_entries: &[(Vec<u8>, Shape)],
) -> Result<Vec<(Vec<u8>, Shape)>, String> {
    let lump_map = collect_lump_entities(solid)?;
    let mut entries = vec![(body_key.to_vec(), solid.clone())];
    for (key, entity) in all_entries {
        if lump_map.find_index(entity) > 0 {
            entries.push((key.clone(), entity.clone()));
        }
    }
    Ok(entries)
}

fn collect_lump_entities(solid: &Shape) -> Result<IndexedMapOfShape, String> {
    let mut map = IndexedMapOfShape::default();
    for kind in [ShapeEnum::Face, ShapeEnum::Edge, ShapeEnum::Vertex] {
        topexp::map_shapes_of_type(solid, kind, &mut map).map_err(|cause| cause.to_string())?;
    }
    Ok(map)
}

fn filter_lump_splits(
    all_splits: &SplitTopologyNames,
    live_keys: &[Vec<u8>],
) -> SplitTopologyNames {
    let live: BTreeSet<&[u8]> = live_keys.iter().map(Vec::as_slice).collect();
    let mut filtered = SplitTopologyNames::new();
    for (parent, children) in all_splits {
        let kept: Vec<Vec<u8>> = children
            .iter()
            .filter(|child| live.contains(child.as_slice()))
            .cloned()
            .collect();
        if !kept.is_empty() {
            filtered.insert(parent.clone(), kept);
        }
    }
    filtered
}

fn sort_split_solids(
    solids: Vec<Shape>,
) -> Result<Vec<(Shape, crate::kernel::ReleaseProbeProperties)>, String> {
    let mut measured = Vec::with_capacity(solids.len());
    for solid in solids {
        let props =
            crate::kernel::checked_shape::analytic_properties(&solid, "boolean split solid")
                .map_err(|cause| cause.to_string())?;
        measured.push((solid, props));
    }
    measured.sort_by(|a, b| compare_lump_properties(&a.1, &b.1));
    Ok(measured)
}

fn compare_lump_properties(
    a: &crate::kernel::ReleaseProbeProperties,
    b: &crate::kernel::ReleaseProbeProperties,
) -> std::cmp::Ordering {
    b.volume
        .total_cmp(&a.volume)
        .then_with(|| a.centroid[0].total_cmp(&b.centroid[0]))
        .then_with(|| a.centroid[1].total_cmp(&b.centroid[1]))
        .then_with(|| a.centroid[2].total_cmp(&b.centroid[2]))
}
