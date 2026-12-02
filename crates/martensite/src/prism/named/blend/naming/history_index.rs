// SPDX-License-Identifier: GPL-2.0-only
//! O(1) `is_same`-indexed history and incidence lookups for blend naming (#4217).
use super::*;
use martensite_tkbrep::toptools::IndexedMapOfShape;
use oblikovati_model::identity::ReferenceEnvelope;

pub(super) struct HistoryIndex<'a> {
    history: &'a [BlendHistoryRecord],
    shapes: IndexedMapOfShape,
    retained: Vec<Vec<(u32, usize)>>,
    generated: Vec<Vec<usize>>,
    contributors: Vec<Vec<usize>>,
}

impl<'a> HistoryIndex<'a> {
    pub(super) fn build(history: &'a [BlendHistoryRecord]) -> Result<Self, String> {
        let mut index = Self {
            history,
            shapes: IndexedMapOfShape::default(),
            retained: Vec::new(),
            generated: Vec::new(),
            contributors: Vec::new(),
        };
        for (record_idx, record) in history.iter().enumerate() {
            let source_kind = ReferenceEnvelope::decode(&record.name)
                .map_err(|cause| cause.to_string())?
                .kind;
            index.insert_retained(&record.source, source_kind, record_idx);
            for shape in &record.modified {
                index.insert_retained(shape, source_kind, record_idx);
            }
            for shape in &record.generated {
                index.insert_generated(shape, record_idx);
            }
        }
        Ok(index)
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
        let slot = raw - 1;
        let mut retained: Vec<&BlendHistoryRecord> = self.retained[slot]
            .iter()
            .filter(|(source_kind, _)| *source_kind == kind)
            .map(|(_, idx)| &self.history[*idx])
            .collect();
        let generated: Vec<Vec<u8>> = self.generated[slot]
            .iter()
            .map(|idx| self.history[*idx].name.clone())
            .collect();
        if generated.is_empty() && retained.len() > 1 {
            let mut persistent = retained.iter().filter(|record| !record.transient);
            if let (Some(target), None) = (persistent.next(), persistent.next()) {
                return Ok(Some(target.name.clone()));
            }
            if retained.iter().all(|record| record.transient) {
                let mut parents: Vec<Vec<u8>> =
                    retained.iter().map(|record| record.name.clone()).collect();
                parents.sort();
                parents.dedup();
                if parents.len() == 1 {
                    return Ok(parents.pop());
                }
                return DerivedReferenceName::new(document, feature.0, kind, "merged", &parents)?
                    .encode()
                    .map(Some);
            }
        }
        match (retained.len(), generated.is_empty()) {
            (1, true) => Ok(retained.pop().map(|record| record.name.clone())),
            (0, false) => {
                DerivedReferenceName::new(document, feature.0, kind, "generated", &generated)?
                    .encode()
                    .map(Some)
            }
            (0, true) => Ok(None),
            _ => Err(format!(
                "blend result kind {kind}, retained {}, generated {}: expected one unambiguous history",
                retained.len(),
                generated.len()
            )),
        }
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
            for child in shapes(entity, child_kind)? {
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
        if record.transient {
            continue;
        }
        if live.contains(&record.name) || splits.contains_key(&record.name) {
            continue;
        }
        if !record.deleted {
            let present = match result_shapes.as_ref() {
                Some(set) => set,
                None => result_shapes.insert(ResultShapeSet::build(shape)?),
            };
            if present.contains_record(record) {
                return Err(format!(
                    "blend input {}: expected a preserved name, a split, or kernel deletion",
                    super::super::diagnostics::format_shape_label(
                        None,
                        &record.name,
                        &record.source
                    )
                ));
            }
        }
        deleted.insert(record.name.clone());
    }
    Ok(deleted.into_iter().collect())
}
