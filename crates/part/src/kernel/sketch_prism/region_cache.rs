// SPDX-License-Identifier: GPL-2.0-only
//! Bounded shared cache of certified 2D planar region arrangements with in-flight deduplication (#4217).
use super::intersecting::ResolvedRegionList;
use martensite_tkbo::profile_extrusion::{
    ArcSense, ProfileCurve, Resolution, SketchProfile, ToleranceCap,
};
use std::{
    collections::VecDeque,
    sync::{Arc, Condvar, Mutex, OnceLock},
};

const MAX_CACHED_ARRANGEMENTS: usize = 128;

#[derive(Clone, PartialEq, Eq)]
struct RegionCacheKey(Vec<u64>);

impl RegionCacheKey {
    fn from_inputs(profile: &SketchProfile, resolution: Resolution) -> Self {
        let mut words =
            Vec::with_capacity(16 + profile.vertices.len() * 3 + profile.curves.len() * 8);
        push_vec3(&mut words, profile.plane.origin);
        push_vec3(&mut words, profile.plane.x_direction);
        push_vec3(&mut words, profile.plane.normal);
        push_resolution(&mut words, resolution);
        push_vertices(&mut words, &profile.vertices);
        words.push(profile.curves.len() as u64);
        for curve in &profile.curves {
            push_curve(&mut words, curve);
        }
        Self(words)
    }
}

fn push_resolution(words: &mut Vec<u64>, resolution: Resolution) {
    words.push(resolution.weld.to_bits());
    words.push(resolution.sew.to_bits());
    words.push(resolution.angular.to_bits());
    let (tag, value) = match resolution.cap {
        ToleranceCap::Refuse(max) => (1, max.to_bits()),
        ToleranceCap::Report(max) => (0, max.to_bits()),
        ToleranceCap::NoLimit => (2, 0),
    };
    words.extend_from_slice(&[tag, value]);
}

fn push_vertices(
    words: &mut Vec<u64>,
    vertices: &[martensite_tkbo::profile_extrusion::ProfileVertex],
) {
    words.push(vertices.len() as u64);
    for vertex in vertices {
        words.push(vertex.id.0);
        words.push(vertex.point[0].to_bits());
        words.push(vertex.point[1].to_bits());
    }
}

fn push_vec3(words: &mut Vec<u64>, values: [f64; 3]) {
    words.push(values[0].to_bits());
    words.push(values[1].to_bits());
    words.push(values[2].to_bits());
}

fn push_sense(words: &mut Vec<u64>, sense: ArcSense) {
    words.push(match sense {
        ArcSense::CounterClockwise => 0,
        ArcSense::Clockwise => 1,
    });
}

fn push_curve(words: &mut Vec<u64>, curve: &ProfileCurve) {
    match curve {
        ProfileCurve::Line { id, start, end } => {
            words.extend_from_slice(&[1, id.0, start.0, end.0]);
        }
        ProfileCurve::Arc { .. } => push_arc_curve(words, curve),
        ProfileCurve::Circle { id, center, radius } => {
            words.extend_from_slice(&[
                3,
                id.0,
                center[0].to_bits(),
                center[1].to_bits(),
                radius.to_bits(),
            ]);
        }
        ProfileCurve::Ellipse { .. } => push_ellipse_curve(words, curve),
        ProfileCurve::EllipticArc { .. } => push_elliptic_arc_curve(words, curve),
        ProfileCurve::Spline { .. } => push_spline_curve(words, curve),
    }
}

fn push_pt2(words: &mut Vec<u64>, pt: [f64; 2]) {
    words.extend_from_slice(&[pt[0].to_bits(), pt[1].to_bits()]);
}

fn push_arc_curve(words: &mut Vec<u64>, curve: &ProfileCurve) {
    if let ProfileCurve::Arc {
        id,
        start,
        end,
        center,
        sense,
    } = curve
    {
        words.extend_from_slice(&[2, id.0, start.0, end.0]);
        push_pt2(words, *center);
        push_sense(words, *sense);
    }
}

fn push_ellipse_curve(words: &mut Vec<u64>, curve: &ProfileCurve) {
    if let ProfileCurve::Ellipse {
        id,
        center,
        major_axis,
        minor_radius,
    } = curve
    {
        words.extend_from_slice(&[4, id.0]);
        push_pt2(words, *center);
        push_pt2(words, *major_axis);
        words.push(minor_radius.to_bits());
    }
}

fn push_elliptic_arc_curve(words: &mut Vec<u64>, curve: &ProfileCurve) {
    if let ProfileCurve::EllipticArc {
        id,
        start,
        end,
        center,
        major_axis,
        minor_radius,
        sense,
    } = curve
    {
        words.extend_from_slice(&[5, id.0, start.0, end.0]);
        push_pt2(words, *center);
        push_pt2(words, *major_axis);
        words.push(minor_radius.to_bits());
        push_sense(words, *sense);
    }
}

fn push_spline_curve(words: &mut Vec<u64>, curve: &ProfileCurve) {
    if let ProfileCurve::Spline {
        id,
        start,
        end,
        degree,
        poles,
        weights,
        knots,
    } = curve
    {
        words.extend_from_slice(&[6, id.0, start.0, end.0, u64::from(*degree)]);
        push_spline_payload(words, poles, weights.as_deref(), knots);
    }
}

fn push_spline_payload(
    words: &mut Vec<u64>,
    poles: &[[f64; 2]],
    weights: Option<&[f64]>,
    knots: &[f64],
) {
    words.push(poles.len() as u64);
    for pole in poles {
        push_pt2(words, *pole);
    }
    push_optional_f64_slice(words, weights);
    words.push(knots.len() as u64);
    words.extend(knots.iter().map(|k| k.to_bits()));
}

fn push_optional_f64_slice(words: &mut Vec<u64>, values: Option<&[f64]>) {
    match values {
        Some(slice) => {
            words.extend_from_slice(&[1, slice.len() as u64]);
            words.extend(slice.iter().map(|v| v.to_bits()));
        }
        None => words.push(0),
    }
}

struct InFlightSlot {
    done: Mutex<Option<Option<Arc<ResolvedRegionList>>>>,
    ready: Condvar,
}

impl InFlightSlot {
    fn new() -> Self {
        Self {
            done: Mutex::new(None),
            ready: Condvar::new(),
        }
    }

    fn wait(&self) -> Option<Arc<ResolvedRegionList>> {
        let mut guard = self.done.lock().unwrap_or_else(|e| e.into_inner());
        while guard.is_none() {
            guard = self.ready.wait(guard).unwrap_or_else(|e| e.into_inner());
        }
        guard.as_ref().and_then(|value| value.clone())
    }

    fn complete(&self, value: Option<Arc<ResolvedRegionList>>) {
        let mut guard = self.done.lock().unwrap_or_else(|e| e.into_inner());
        *guard = Some(value);
        self.ready.notify_all();
    }
}

#[derive(Default)]
struct RegionCacheState {
    entries: VecDeque<(RegionCacheKey, Arc<ResolvedRegionList>)>,
    in_flight: Vec<(RegionCacheKey, Arc<InFlightSlot>)>,
}

fn cache_state() -> &'static Mutex<RegionCacheState> {
    static STATE: OnceLock<Mutex<RegionCacheState>> = OnceLock::new();
    STATE.get_or_init(|| Mutex::new(RegionCacheState::default()))
}

enum LookupOutcome {
    Hit(Arc<ResolvedRegionList>),
    Wait(Arc<InFlightSlot>),
    Compute(Arc<InFlightSlot>),
}

pub(crate) fn get_or_build(
    profile: &SketchProfile,
    resolution: Resolution,
    build: impl FnOnce() -> Result<ResolvedRegionList, crate::kernel::EvaluationFailure>,
) -> Result<Arc<ResolvedRegionList>, crate::kernel::EvaluationFailure> {
    let key = RegionCacheKey::from_inputs(profile, resolution);
    match lookup_or_claim(&key) {
        LookupOutcome::Hit(cached) => Ok(cached),
        LookupOutcome::Wait(slot) => slot.wait().map_or_else(|| build().map(Arc::new), Ok),
        LookupOutcome::Compute(slot) => finish_compute(key, &slot, build),
    }
}

fn lookup_or_claim(key: &RegionCacheKey) -> LookupOutcome {
    let mut guard = cache_state().lock().unwrap_or_else(|e| e.into_inner());
    if let Some(pos) = guard.entries.iter().position(|(stored, _)| stored == key)
        && let Some(entry) = guard.entries.remove(pos)
    {
        let value = Arc::clone(&entry.1);
        guard.entries.push_back(entry);
        return LookupOutcome::Hit(value);
    }
    if let Some((_, slot)) = guard.in_flight.iter().find(|(stored, _)| stored == key) {
        return LookupOutcome::Wait(Arc::clone(slot));
    }
    let slot = Arc::new(InFlightSlot::new());
    guard.in_flight.push((key.clone(), Arc::clone(&slot)));
    LookupOutcome::Compute(slot)
}

fn finish_compute(
    key: RegionCacheKey,
    slot: &InFlightSlot,
    build: impl FnOnce() -> Result<ResolvedRegionList, crate::kernel::EvaluationFailure>,
) -> Result<Arc<ResolvedRegionList>, crate::kernel::EvaluationFailure> {
    let result = build().map(Arc::new);
    let value_for_waiters = result.as_ref().ok().cloned();
    {
        let mut guard = cache_state().lock().unwrap_or_else(|e| e.into_inner());
        guard.in_flight.retain(|(stored, _)| stored != &key);
        if let Some(built) = &value_for_waiters {
            if guard.entries.len() >= MAX_CACHED_ARRANGEMENTS {
                guard.entries.pop_front();
            }
            guard.entries.push_back((key, Arc::clone(built)));
        }
    }
    slot.complete(value_for_waiters);
    result
}
