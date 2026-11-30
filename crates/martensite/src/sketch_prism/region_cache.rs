// SPDX-License-Identifier: GPL-2.0-only
//! Bounded thread-local cache of certified 2D planar region arrangements (#4217).
use super::intersecting::ResolvedRegionList;
use martensite_tkbo::profile_extrusion::{
    ArcSense, ProfileCurve, Resolution, SketchProfile, ToleranceCap,
};
use std::{cell::RefCell, collections::VecDeque, rc::Rc};

const MAX_CACHED_ARRANGEMENTS: usize = 64;

#[derive(Clone, PartialEq, Eq)]
struct RegionCacheKey(Vec<u64>);

impl RegionCacheKey {
    fn from_inputs(profile: &SketchProfile, resolution: Resolution) -> Self {
        let mut words =
            Vec::with_capacity(16 + profile.vertices.len() * 3 + profile.curves.len() * 8);
        push_vec3(&mut words, profile.plane.origin);
        push_vec3(&mut words, profile.plane.x_direction);
        push_vec3(&mut words, profile.plane.normal);
        words.push(resolution.weld.to_bits());
        words.push(resolution.sew.to_bits());
        words.push(resolution.angular.to_bits());
        match resolution.cap {
            ToleranceCap::Refuse(max) => {
                words.push(1);
                words.push(max.to_bits());
            }
            ToleranceCap::Report(max) => {
                words.push(0);
                words.push(max.to_bits());
            }
            ToleranceCap::NoLimit => {
                words.push(2);
                words.push(0);
            }
        }
        words.push(profile.vertices.len() as u64);
        for vertex in &profile.vertices {
            words.push(vertex.id.0);
            words.push(vertex.point[0].to_bits());
            words.push(vertex.point[1].to_bits());
        }
        words.push(profile.curves.len() as u64);
        for curve in &profile.curves {
            push_curve(&mut words, curve);
        }
        Self(words)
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
        ProfileCurve::Arc {
            id,
            start,
            end,
            center,
            sense,
        } => {
            words.extend_from_slice(&[
                2,
                id.0,
                start.0,
                end.0,
                center[0].to_bits(),
                center[1].to_bits(),
            ]);
            push_sense(words, *sense);
        }
        ProfileCurve::Circle { id, center, radius } => {
            words.extend_from_slice(&[
                3,
                id.0,
                center[0].to_bits(),
                center[1].to_bits(),
                radius.to_bits(),
            ]);
        }
        ProfileCurve::Ellipse {
            id,
            center,
            major_axis,
            minor_radius,
        } => {
            words.extend_from_slice(&[
                4,
                id.0,
                center[0].to_bits(),
                center[1].to_bits(),
                major_axis[0].to_bits(),
                major_axis[1].to_bits(),
                minor_radius.to_bits(),
            ]);
        }
        ProfileCurve::EllipticArc {
            id,
            start,
            end,
            center,
            major_axis,
            minor_radius,
            sense,
        } => {
            words.extend_from_slice(&[
                5,
                id.0,
                start.0,
                end.0,
                center[0].to_bits(),
                center[1].to_bits(),
                major_axis[0].to_bits(),
                major_axis[1].to_bits(),
                minor_radius.to_bits(),
            ]);
            push_sense(words, *sense);
        }
        ProfileCurve::Spline {
            id,
            start,
            end,
            degree,
            poles,
            weights,
            knots,
        } => {
            words.extend_from_slice(&[6, id.0, start.0, end.0, u64::from(*degree)]);
            words.push(poles.len() as u64);
            for pole in poles {
                words.push(pole[0].to_bits());
                words.push(pole[1].to_bits());
            }
            match weights {
                Some(values) => {
                    words.push(1);
                    words.push(values.len() as u64);
                    words.extend(values.iter().map(|v| v.to_bits()));
                }
                None => words.push(0),
            }
            words.push(knots.len() as u64);
            words.extend(knots.iter().map(|k| k.to_bits()));
        }
    }
}

thread_local! {
    static REGION_CACHE: RefCell<VecDeque<(RegionCacheKey, Rc<ResolvedRegionList>)>> =
        const { RefCell::new(VecDeque::new()) };
}

pub(crate) fn get_or_build(
    profile: &SketchProfile,
    resolution: Resolution,
    build: impl FnOnce() -> Result<ResolvedRegionList, crate::EvaluationFailure>,
) -> Result<Rc<ResolvedRegionList>, crate::EvaluationFailure> {
    let key = RegionCacheKey::from_inputs(profile, resolution);
    let hit = REGION_CACHE.with(|cache| {
        let mut entries = cache.borrow_mut();
        let position = entries.iter().position(|(stored, _)| stored == &key)?;
        let entry = entries.remove(position)?;
        let value = Rc::clone(&entry.1);
        entries.push_back(entry);
        Some(value)
    });
    if let Some(cached) = hit {
        return Ok(cached);
    }
    let built = Rc::new(build()?);
    REGION_CACHE.with(|cache| {
        let mut entries = cache.borrow_mut();
        if entries.len() >= MAX_CACHED_ARRANGEMENTS {
            entries.pop_front();
        }
        entries.push_back((key, Rc::clone(&built)));
    });
    Ok(built)
}
