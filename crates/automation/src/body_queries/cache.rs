// SPDX-License-Identifier: GPL-2.0-only
//! Bounded generation-keyed cache for body validation, range boxes, facets, and strokes (#4217).
use oblikovati_api::wire::{
    BodyRangeBoxResult, FacetSetResult, StrokeSetResult, ValidateBodyResult,
};
use oblikovati_model::identity::DocumentGuid;
use std::{
    collections::BTreeMap,
    sync::{LazyLock, Mutex, MutexGuard},
};

const MAX_CACHE_ENTRIES: usize = 256;

/// Stable cache key for one evaluated body at a specific document edit generation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct BodyCacheKey {
    pub(crate) session_addr: usize,
    pub(crate) document: DocumentGuid,
    pub(crate) generation: u64,
    pub(crate) body_index: usize,
}

#[derive(Default)]
pub(crate) struct BodyQueryCache {
    validate: BTreeMap<(BodyCacheKey, i64), ValidateBodyResult>,
    range_box: BTreeMap<(BodyCacheKey, bool, bool), BodyRangeBoxResult>,
    facets: BTreeMap<(BodyCacheKey, u64), FacetSetResult>,
    strokes: BTreeMap<(BodyCacheKey, u64), StrokeSetResult>,
}

static SHARED_BODY_CACHE: LazyLock<Mutex<BodyQueryCache>> =
    LazyLock::new(|| Mutex::new(BodyQueryCache::default()));

pub(crate) fn lock_cache() -> MutexGuard<'static, BodyQueryCache> {
    match SHARED_BODY_CACHE.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    }
}

impl BodyQueryCache {
    pub(crate) fn get_validate(
        &self,
        key: BodyCacheKey,
        check_level: i64,
    ) -> Option<ValidateBodyResult> {
        self.validate.get(&(key, check_level)).cloned()
    }

    pub(crate) fn insert_validate(
        &mut self,
        key: BodyCacheKey,
        check_level: i64,
        result: ValidateBodyResult,
    ) {
        bound_map(&mut self.validate);
        self.validate.insert((key, check_level), result);
    }

    pub(crate) fn get_range_box(
        &self,
        key: BodyCacheKey,
        precise: bool,
        oriented: bool,
    ) -> Option<BodyRangeBoxResult> {
        self.range_box.get(&(key, precise, oriented)).cloned()
    }

    pub(crate) fn insert_range_box(
        &mut self,
        key: BodyCacheKey,
        precise: bool,
        oriented: bool,
        result: BodyRangeBoxResult,
    ) {
        bound_map(&mut self.range_box);
        self.range_box.insert((key, precise, oriented), result);
    }

    pub(crate) fn get_facets(
        &self,
        key: BodyCacheKey,
        tolerance: f64,
        include_texture_map: bool,
    ) -> Option<FacetSetResult> {
        let cached = self.facets.get(&(key, tolerance.to_bits()))?;
        Some(project_facets(cached, include_texture_map))
    }

    pub(crate) fn insert_facets(
        &mut self,
        key: BodyCacheKey,
        tolerance: f64,
        facets: FacetSetResult,
    ) {
        bound_map(&mut self.facets);
        self.facets.insert((key, tolerance.to_bits()), facets);
    }

    pub(crate) fn facet_tolerances(&self, key: BodyCacheKey) -> Vec<f64> {
        collect_tolerances(&self.facets, key)
    }

    pub(crate) fn get_strokes(&self, key: BodyCacheKey, tolerance: f64) -> Option<StrokeSetResult> {
        self.strokes.get(&(key, tolerance.to_bits())).cloned()
    }

    pub(crate) fn insert_strokes(
        &mut self,
        key: BodyCacheKey,
        tolerance: f64,
        strokes: StrokeSetResult,
    ) {
        bound_map(&mut self.strokes);
        self.strokes.insert((key, tolerance.to_bits()), strokes);
    }

    pub(crate) fn stroke_tolerances(&self, key: BodyCacheKey) -> Vec<f64> {
        collect_tolerances(&self.strokes, key)
    }
}

pub(crate) fn project_facets(cached: &FacetSetResult, include_texture_map: bool) -> FacetSetResult {
    let mut out = cached.clone();
    if !include_texture_map {
        out.texture_coordinates = None;
    }
    out
}

/// Returns `true` when `point` lies strictly outside `[min - tol, max + tol]` in any axis.
pub(crate) fn outside_aabb(box_result: &BodyRangeBoxResult, point: [f64; 3], tol: f64) -> bool {
    let (Some(min), Some(max)) = (box_result.min.as_deref(), box_result.max.as_deref()) else {
        return false;
    };
    if min.len() != 3 || max.len() != 3 {
        return false;
    }
    point[0] < min[0] - tol
        || point[0] > max[0] + tol
        || point[1] < min[1] - tol
        || point[1] > max[1] + tol
        || point[2] < min[2] - tol
        || point[2] > max[2] + tol
}

fn collect_tolerances<V>(map: &BTreeMap<(BodyCacheKey, u64), V>, key: BodyCacheKey) -> Vec<f64> {
    let mut tols: Vec<f64> = map
        .keys()
        .filter(|(k, _)| *k == key)
        .map(|(_, bits)| f64::from_bits(*bits))
        .collect();
    tols.sort_by(f64::total_cmp);
    tols.dedup();
    tols
}

fn bound_map<K: Ord, V>(map: &mut BTreeMap<K, V>) {
    if map.len() >= MAX_CACHE_ENTRIES {
        map.clear();
    }
}
