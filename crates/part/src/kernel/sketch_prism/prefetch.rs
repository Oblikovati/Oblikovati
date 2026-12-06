// SPDX-License-Identifier: GPL-2.0-only
//! Concurrent pre-warming of independent canonical 2D sketch region proofs during cold replay (#4217).
use super::{intersecting::ResolvedRegionList, region_cache};
use martensite_tkbo::profile_extrusion::{ProfileCurve, Resolution, SketchProfile};
use crate::{
    feature::part::PartFeatureDefinition, history::DocumentSnapshot, sketch::SketchPlane,
};
use std::{
    collections::BTreeSet,
    sync::atomic::{AtomicBool, AtomicUsize, Ordering},
};

const MAX_PREFETCH_WORKERS: usize = 6;

/// Run `body` while background worker threads concurrently certify uncached non-line 2D sketch
/// region arrangements referenced by `SketchPrism` features in `snapshot`.
///
/// Every sketch is canonicalized onto world XY exactly as `CertifiedPrismRegions::new` does,
/// so results populate the shared `region_cache` with in-flight deduplication and zero wasted
/// duplicate proofs. All worker threads are joined before this function returns.
pub fn with_prewarmed_sketch_regions<S: crate::eval_source::PartEvalSource + ?Sized, R>(
    snapshot: &S,
    policy: crate::kernel::PrismResolutionPolicy,
    body: impl FnOnce() -> R,
) -> R {
    let snapshot = snapshot.to_part_eval_snapshot();
    let tasks = collect_prefetch_tasks(&snapshot, policy);
    if tasks.len() < 2 {
        return body();
    }
    let available = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1);
    let workers = available
        .saturating_sub(1)
        .clamp(1, MAX_PREFETCH_WORKERS)
        .min(tasks.len());
    let next_index = AtomicUsize::new(0);
    let stop = AtomicBool::new(false);

    std::thread::scope(|scope| {
        for _ in 0..workers {
            let tasks_ref = &tasks;
            let next_ref = &next_index;
            let stop_ref = &stop;
            scope.spawn(move || {
                while !stop_ref.load(Ordering::Relaxed) {
                    let idx = next_ref.fetch_add(1, Ordering::Relaxed);
                    let Some((profile, resolution)) = tasks_ref.get(idx) else {
                        break;
                    };
                    let _ = ResolvedRegionList::build(profile, *resolution);
                }
            });
        }
        let outcome = body();
        stop.store(true, Ordering::Relaxed);
        outcome
    })
}

fn collect_prefetch_tasks(
    snapshot: &DocumentSnapshot,
    policy: crate::kernel::PrismResolutionPolicy,
) -> Vec<(SketchProfile, Resolution)> {
    let mut seen = BTreeSet::new();
    let mut tasks = Vec::new();
    let xy = SketchPlane::xy();

    for feature in snapshot.effective_work_geometry().features() {
        let PartFeatureDefinition::SketchPrism(def) = feature.definition() else {
            continue;
        };
        let sketch_id = def.sketch();
        if !seen.insert(sketch_id.0) {
            continue;
        }
        let Ok(resolved) = snapshot.require_converged_resolved_sketch(sketch_id) else {
            continue;
        };
        let Ok(prism_resolution) = policy.for_sketch(&resolved) else {
            continue;
        };
        let resolution = prism_resolution.kernel();
        let Ok((profile, _)) = super::regions::input::profile(resolved.sketch.geometry(), xy)
        else {
            continue;
        };
        let has_curved = profile
            .curves
            .iter()
            .any(|curve| !matches!(curve, ProfileCurve::Line { .. }));
        if !has_curved || profile.curves.len() < 2 {
            continue;
        }
        if region_cache::is_cached(&profile, resolution) {
            continue;
        }
        tasks.push((profile, resolution));
    }

    // Longest-processing-time-first: largest curved sketches start immediately on worker 0.
    tasks.sort_by_key(|a| std::cmp::Reverse(a.0.curves.len()));
    tasks
}
