// SPDX-License-Identifier: GPL-2.0-only
//! O(1) `is_same`-indexed history and incidence lookups for blend naming (#4217).
use super::*;
use crate::identity::ReferenceEnvelope;
use martensite_tkbrep::{topexp::Explorer, toptools::IndexedMapOfShape};

pub(super) struct HistoryIndex<'a> {
    history: &'a [BlendHistoryRecord],
    shapes: IndexedMapOfShape,
    retained: Vec<Vec<(u32, usize)>>,
    generated: Vec<Vec<usize>>,
    contributors: Vec<Vec<usize>>,
}

impl<'a> HistoryIndex<'a> {
    pub(super) fn build(history: &'a [BlendHistoryRecord]) -> Result<Self, String> {
        let mut index = Self::empty(history);
        for (record_idx, record) in history.iter().enumerate() {
            index.index_record(record_idx, record)?;
        }
        Ok(index)
    }

    fn empty(history: &'a [BlendHistoryRecord]) -> Self {
        Self {
            history,
            shapes: IndexedMapOfShape::default(),
            retained: Vec::new(),
            generated: Vec::new(),
            contributors: Vec::new(),
        }
    }

    fn index_record(
        &mut self,
        record_idx: usize,
        record: &BlendHistoryRecord,
    ) -> Result<(), String> {
        let source_kind = ReferenceEnvelope::decode(&record.name)
            .map_err(|cause| cause.to_string())?
            .kind;
        self.insert_retained(&record.source, source_kind, record_idx);
        for shape in &record.modified {
            self.insert_retained(shape, source_kind, record_idx);
        }
        for shape in &record.generated {
            self.insert_generated(shape, record_idx);
        }
        Ok(())
    }

    fn slot(&mut self, shape: &Shape) -> usize {
        let idx = self.shapes.add(shape.clone()).saturating_sub(1);
        if idx >= self.retained.len() {
            self.retained.resize_with(idx + 1, Vec::new);
            self.generated.resize_with(idx + 1, Vec::new);
            self.contributors.resize_with(idx + 1, Vec::new);
        }
        idx
    }

    fn insert_retained(&mut self, shape: &Shape, source_kind: u32, record_idx: usize) {
        let slot = self.slot(shape);
        let entry = (source_kind, record_idx);
        if !self.retained[slot].contains(&entry) {
            self.retained[slot].push(entry);
        }
        if !self.contributors[slot].contains(&record_idx) {
            self.contributors[slot].push(record_idx);
        }
    }

    fn insert_generated(&mut self, shape: &Shape, record_idx: usize) {
        let slot = self.slot(shape);
        if !self.generated[slot].contains(&record_idx) {
            self.generated[slot].push(record_idx);
        }
        if !self.contributors[slot].contains(&record_idx) {
            self.contributors[slot].push(record_idx);
        }
    }

    pub(super) fn direct_name(
        &self,
        output: &Shape,
        kind: u32,
        document: DocumentGuid,
        feature: FeatureId,
    ) -> Result<Option<Vec<u8>>, String> {
        let raw = self.shapes.find_index(output);
        if raw == 0 {
            return Ok(None);
        }
        let (retained, generated) = self.slot_records(raw - 1, kind);
        if generated.is_empty()
            && retained.len() > 1
            && let Some(name) = resolve_multi_retained(&retained, kind, document, feature)?
        {
            return Ok(Some(name));
        }
        resolve_direct_outcome(retained, generated, kind, document, feature)
    }

    fn slot_records(&self, slot: usize, kind: u32) -> (Vec<&BlendHistoryRecord>, Vec<Vec<u8>>) {
        let retained = self.retained[slot]
            .iter()
            .filter(|(sk, _)| *sk == kind)
            .map(|(_, idx)| &self.history[*idx])
            .collect();
        let generated = self.generated[slot]
            .iter()
            .map(|idx| self.history[*idx].name.clone())
            .collect();
        (retained, generated)
    }

    pub(super) fn contributing_names(&self, entity: &Shape, out: &mut BTreeSet<Vec<u8>>) {
        let raw = self.shapes.find_index(entity);
        if raw == 0 {
            return;
        }
        let slot = raw - 1;
        for &idx in &self.contributors[slot] {
            out.insert(self.history[idx].name.clone());
        }
    }
}

pub(super) struct UpperIncidenceIndex {
    children: IndexedMapOfShape,
    parents: Vec<Vec<usize>>,
}

impl UpperIncidenceIndex {
    pub(super) fn build(upper: &[(Vec<u8>, Shape)], child_kind: ShapeEnum) -> Result<Self, String> {
        let mut children = IndexedMapOfShape::default();
        let mut parents: Vec<Vec<usize>> = Vec::new();
        for (upper_idx, (_, entity)) in upper.iter().enumerate() {
            // A child that comes two times in one entity gets its parent one time.
            let found = Explorer::new(entity, child_kind, ShapeEnum::Shape);
            for child in found.map_err(|cause| cause.to_string())? {
                let slot = children.add(child).saturating_sub(1);
                if slot >= parents.len() {
                    parents.resize_with(slot + 1, Vec::new);
                }
                if parents[slot].last().copied() != Some(upper_idx) {
                    parents[slot].push(upper_idx);
                }
            }
        }
        Ok(Self { children, parents })
    }

    pub(super) fn parent_indices(&self, shape: &Shape) -> &[usize] {
        let raw = self.children.find_index(shape);
        if raw == 0 {
            return &[];
        }
        self.parents.get(raw - 1).map_or(&[], Vec::as_slice)
    }
}

pub(super) struct ResultShapeSet {
    shapes: IndexedMapOfShape,
}

impl ResultShapeSet {
    pub(super) fn build(root: &Shape) -> Result<Self, String> {
        let mut shapes = IndexedMapOfShape::default();
        for kind in [ShapeEnum::Face, ShapeEnum::Edge, ShapeEnum::Vertex] {
            martensite_tkbrep::topexp::map_shapes_of_type(root, kind, &mut shapes)
                .map_err(|cause| cause.to_string())?;
        }
        Ok(Self { shapes })
    }

    pub(super) fn contains_record(&self, record: &BlendHistoryRecord) -> bool {
        self.shapes.find_index(&record.source) != 0
            || record
                .modified
                .iter()
                .any(|shape| self.shapes.find_index(shape) != 0)
    }
}

pub(super) fn deleted_inputs_for(
    shape: &Shape,
    history: &[BlendHistoryRecord],
    inherited_deleted: &[Vec<u8>],
    live: &[Vec<u8>],
    splits: &SplitTopologyNames,
) -> Result<Vec<Vec<u8>>, String> {
    let live: BTreeSet<_> = live.iter().collect();
    let mut deleted: BTreeSet<_> = inherited_deleted.iter().cloned().collect();
    let mut result_shapes: Option<ResultShapeSet> = None;
    for record in history {
        if record.transient || live.contains(&record.name) || splits.contains_key(&record.name) {
            continue;
        }
        verify_input_deleted(shape, record, &mut result_shapes)?;
        deleted.insert(record.name.clone());
    }
    Ok(deleted.into_iter().collect())
}

fn verify_input_deleted(
    shape: &Shape,
    record: &BlendHistoryRecord,
    result_shapes: &mut Option<ResultShapeSet>,
) -> Result<(), String> {
    if record.deleted {
        return Ok(());
    }
    let present = match result_shapes.as_ref() {
        Some(set) => set,
        None => result_shapes.insert(ResultShapeSet::build(shape)?),
    };
    if present.contains_record(record) {
        let lbl = super::super::diagnostics::format_shape_label(None, &record.name, &record.source);
        return Err(format!(
            "blend input {lbl}: expected a preserved name, a split, or kernel deletion"
        ));
    }
    Ok(())
}

fn resolve_multi_retained(
    retained: &[&BlendHistoryRecord],
    kind: u32,
    document: DocumentGuid,
    feature: FeatureId,
) -> Result<Option<Vec<u8>>, String> {
    let mut persistent = retained.iter().filter(|r| !r.transient);
    if let (Some(target), None) = (persistent.next(), persistent.next()) {
        return Ok(Some(target.name.clone()));
    }
    if !retained.iter().all(|r| r.transient) {
        return Ok(None);
    }
    merged_transient_name(retained, kind, document, feature)
}

fn merged_transient_name(
    retained: &[&BlendHistoryRecord],
    kind: u32,
    document: DocumentGuid,
    feature: FeatureId,
) -> Result<Option<Vec<u8>>, String> {
    let mut parents: Vec<Vec<u8>> = retained.iter().map(|r| r.name.clone()).collect();
    parents.sort();
    parents.dedup();
    if parents.len() == 1 {
        return Ok(parents.pop());
    }
    DerivedReferenceName::new(document, feature.0, kind, "merged", &parents)?
        .encode()
        .map(Some)
}

fn resolve_direct_outcome(
    mut retained: Vec<&BlendHistoryRecord>,
    generated: Vec<Vec<u8>>,
    kind: u32,
    document: DocumentGuid,
    feature: FeatureId,
) -> Result<Option<Vec<u8>>, String> {
    match (retained.len(), generated.is_empty()) {
        (1, true) => Ok(retained.pop().map(|r| r.name.clone())),
        (0, false) => encode_generated_name(document, feature, kind, &generated),
        (0, true) => Ok(None),
        (r, _) => {
            let g = generated.len();
            Err(format!(
                "blend result kind {kind}, retained {r}, generated {g}: expected one unambiguous history"
            ))
        }
    }
}

fn encode_generated_name(
    document: DocumentGuid,
    feature: FeatureId,
    kind: u32,
    generated: &[Vec<u8>],
) -> Result<Option<Vec<u8>>, String> {
    DerivedReferenceName::new(document, feature.0, kind, "generated", generated)?
        .encode()
        .map(Some)
}
