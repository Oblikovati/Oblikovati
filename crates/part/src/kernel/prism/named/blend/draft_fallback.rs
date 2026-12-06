// SPDX-License-Identifier: GPL-2.0-only
//! Topology-changing analytic draft fallback when `BRepOffsetAPIDraftAngle` fails (#4232).
use super::draft_fallback_geom::{
    AnalyzedFace, ClipSurface, Frame, LateralGeom, analyze_face, build_additive_wedge,
    build_outside_cutter, classify_lateral_surface, face_orientation_in_body, face_sample_points,
    unwrap_near,
};
use super::solid_boolean::{BooleanTool, build_boolean_candidate, entities};
use super::*;
use martensite_tkbo::brep_algo_api::BRepAlgoAPICut;
use martensite_tkbrep::brep::BRepTool;
use martensite_tkbrep::topexp::{self, Explorer};
use martensite_tkbrep::topods::{self, Shape};
use martensite_tkbrep::toptools::IndexedDataMapOfShapeListOfShape;
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tkmath::gp::{Direction3, Plane3};
use crate::{
    feature::{FeatureId, sketch_prism::PrismBoolean},
    identity::DerivedReferenceName,
};

/// Try to construct a topology-changing draft by building exact analytic drafted wedges,
/// clipping convex corners, and fusing them with `body` when `BRepOffsetAPIDraftAngle` fails.
#[allow(clippy::too_many_arguments)]
pub(super) fn try_topology_changing_draft(
    input: BlendInputTopology<'_>,
    history: &DocumentEditHistory,
    document: DocumentGuid,
    feature: FeatureId,
    body: &Shape,
    sources: &[(Vec<u8>, Shape)],
    face_keys: &[Vec<u8>],
    pull_dir: Direction3,
    neutral_plane: &Plane3,
    angle_rad: f64,
) -> Option<Result<BlendCandidate, String>> {
    let frame = Frame::from_pull_and_plane(pull_dir, neutral_plane)?;
    let tan_draft = angle_rad.tan();
    if !tan_draft.is_finite() || tan_draft <= crate::tolerances::GEOMETRIC_COINCIDENCE_TOL {
        return None;
    }

    let mut analyzed = Vec::with_capacity(face_keys.len());
    for key in face_keys {
        let shape = sources
            .iter()
            .find(|(name, _)| name == key)
            .map(|(_, s)| s)?;
        let face = topods::face(shape).ok()?;
        analyzed.push(analyze_face(body, &face, &frame, tan_draft)?);
    }
    if analyzed.is_empty() || !analyzed[0].additive || analyzed.iter().any(|f| !f.additive) {
        return None;
    }

    let mut ef_map = IndexedDataMapOfShapeListOfShape::default();
    topexp::map_shapes_and_ancestors(body, ShapeEnum::Edge, ShapeEnum::Face, &mut ef_map).ok()?;

    let feature_salt = feature.0.max(1);
    let mut tools = Vec::with_capacity(analyzed.len());
    for (idx, item) in analyzed.iter().enumerate() {
        let (ext_lo, ext_hi, clips) =
            collect_neighbor_clips(body, &ef_map, &analyzed, idx, &frame, tan_draft)?;
        let mut wedge = build_additive_wedge(item, &frame, tan_draft, ext_lo, ext_hi)?;
        let h_lo = item.h_far.min(0.0);
        let h_hi = item.h_far.max(0.0);
        for clip in &clips {
            let cutter = build_outside_cutter(clip, &frame, h_lo, h_hi, item.h_far.abs())?;
            let cut = BRepAlgoAPICut::from_shapes(&wedge, &cutter).ok()?;
            if !cut.is_done() {
                return None;
            }
            let cut_shape = cut.shape().to_shape();
            let solids = entities(&cut_shape, ShapeEnum::Solid).ok()?;
            if solids.len() != 1 {
                return None;
            }
            wedge = solids.into_iter().next()?;
        }
        let mut tool_sources = Vec::new();
        for (f_idx, face_shape) in entities(&wedge, ShapeEnum::Face)
            .ok()?
            .into_iter()
            .enumerate()
        {
            let role = format!("draft-wedge-{idx}-face-{f_idx}");
            let name = DerivedReferenceName::new(
                document,
                feature_salt,
                1,
                &role,
                &[face_keys[idx].clone()],
            )
            .ok()?
            .encode()
            .ok()?;
            tool_sources.push((name, face_shape));
        }
        tools.push(BooleanTool {
            shape: wedge,
            sources: tool_sources,
            resolution: input.resolution,
        });
    }

    let result =
        build_boolean_candidate(input, history, document, tools, PrismBoolean::Join, "draft")
            .map_err(|err| format!("{err}; errors during the part update"));
    Some(result)
}

fn collect_neighbor_clips(
    body: &Shape,
    ef_map: &IndexedDataMapOfShapeListOfShape,
    analyzed: &[AnalyzedFace],
    idx: usize,
    frame: &Frame,
    tan_draft: f64,
) -> Option<(f64, f64, Vec<ClipSurface>)> {
    let item = &analyzed[idx];
    let mut clips = Vec::new();
    let mut ext_lo = 0.0_f64;
    let mut ext_hi = 0.0_f64;
    let max_shift = item.h_far.abs() * tan_draft;
    let h_lo = item.h_far.min(0.0);
    let h_hi = item.h_far.max(0.0);

    let mut exp = Explorer::new(&item.face, ShapeEnum::Edge, ShapeEnum::Shape).ok()?;
    while exp.more() {
        let edge = topods::edge(exp.current()).ok()?;
        if let Ok(adj_faces) = ef_map.find_from_key(&edge) {
            for nb_shape in adj_faces.iter() {
                if nb_shape.is_same(&item.face) {
                    continue;
                }
                let Ok(nb_face) = topods::face(nb_shape) else {
                    continue;
                };
                let nb_pts = face_sample_points(&nb_face, frame);
                if !overlaps_h_slab(&nb_pts, h_lo, h_hi) {
                    continue;
                }
                let nb_clip =
                    if let Some(j) = analyzed.iter().position(|a| a.face.is_same(&nb_face)) {
                        drafted_clip_surface(&analyzed[j].geom, tan_draft)
                    } else {
                        let Some(ori) = face_orientation_in_body(body, &nb_face) else {
                            continue;
                        };
                        let Ok((s, loc)) = BRepTool::surface_with_location(&nb_face) else {
                            continue;
                        };
                        let Some(s_live) = s.get() else { continue };
                        let Ok(tr) = s_live.transformed(loc.transformation()) else {
                            continue;
                        };
                        match classify_lateral_surface(&tr.into_cast(), ori, &nb_pts, frame) {
                            Some(g) => original_clip_surface(&g),
                            None => continue,
                        }
                    };
                let (v1, v2) = topexp::vertices(&edge, false);
                let (Ok(p1), Ok(p2)) = (BRepTool::pnt(&v1), BRepTool::pnt(&v2)) else {
                    continue;
                };
                let e_mid = frame.to_local([
                    0.5 * (p1.x() + p2.x()),
                    0.5 * (p1.y() + p2.y()),
                    0.5 * (p1.z() + p2.z()),
                ]);
                let nb_avg = avg_2d(&nb_pts);
                let to_nb = [nb_avg[0] - e_mid[0], nb_avg[1] - e_mid[1]];
                let n_item = outward_2d_at(&item.geom, [e_mid[0], e_mid[1]]);
                if to_nb[0] * n_item[0] + to_nb[1] * n_item[1] < -1e-3 {
                    clips.push(nb_clip);
                    match &item.geom {
                        LateralGeom::Plane {
                            t2d, s_min, s_max, ..
                        } => {
                            let s_e = e_mid[0] * t2d[0] + e_mid[1] * t2d[1];
                            if s_e < 0.5 * (s_min + s_max) {
                                ext_lo = ext_lo.max(max_shift * 2.5);
                            } else {
                                ext_hi = ext_hi.max(max_shift * 2.5);
                            }
                        }
                        LateralGeom::Cone {
                            center,
                            r0,
                            a_min,
                            a_max,
                            ..
                        } => {
                            let a_e = unwrap_near(
                                (e_mid[1] - center[1]).atan2(e_mid[0] - center[0]),
                                0.5 * (a_min + a_max),
                            );
                            let da = ((max_shift * 2.5) / r0.max(0.1)).min(0.6);
                            if a_e < 0.5 * (a_min + a_max) {
                                ext_lo = ext_lo.max(da);
                            } else {
                                ext_hi = ext_hi.max(da);
                            }
                        }
                    }
                }
            }
        }
        exp.next().ok()?;
    }
    Some((ext_lo, ext_hi, clips))
}

fn drafted_clip_surface(geom: &LateralGeom, tan_draft: f64) -> ClipSurface {
    match geom {
        LateralGeom::Plane { n2d, d0, .. } => ClipSurface::Plane {
            n2d: *n2d,
            d0: *d0,
            tan_slope: tan_draft,
        },
        LateralGeom::Cone {
            center,
            r0,
            outward_is_radial_out,
            ..
        } => ClipSurface::Cone {
            center: *center,
            r0: *r0,
            dr_dh: if *outward_is_radial_out {
                -tan_draft
            } else {
                tan_draft
            },
            outward_is_radial_out: *outward_is_radial_out,
        },
    }
}

fn original_clip_surface(geom: &LateralGeom) -> ClipSurface {
    match geom {
        LateralGeom::Plane {
            n2d, d0, tan_orig, ..
        } => ClipSurface::Plane {
            n2d: *n2d,
            d0: *d0,
            tan_slope: *tan_orig,
        },
        LateralGeom::Cone {
            center,
            r0,
            dr_dh,
            outward_is_radial_out,
            ..
        } => ClipSurface::Cone {
            center: *center,
            r0: *r0,
            dr_dh: *dr_dh,
            outward_is_radial_out: *outward_is_radial_out,
        },
    }
}

fn outward_2d_at(geom: &LateralGeom, pt: [f64; 2]) -> [f64; 2] {
    match geom {
        LateralGeom::Plane { n2d, .. } => *n2d,
        LateralGeom::Cone {
            center,
            outward_is_radial_out,
            ..
        } => {
            let dx = pt[0] - center[0];
            let dy = pt[1] - center[1];
            let len = dx.hypot(dy).max(crate::tolerances::DIRECTION_TOL);
            let s = if *outward_is_radial_out { 1.0 } else { -1.0 };
            [s * dx / len, s * dy / len]
        }
    }
}

fn overlaps_h_slab(pts: &[[f64; 3]], h_lo: f64, h_hi: f64) -> bool {
    if pts.is_empty() {
        return false;
    }
    let nb_lo = pts.iter().map(|p| p[2]).fold(f64::INFINITY, f64::min);
    let nb_hi = pts.iter().map(|p| p[2]).fold(f64::NEG_INFINITY, f64::max);
    nb_hi.min(h_hi) - nb_lo.max(h_lo) > 1e-3
}

fn avg_2d(pts: &[[f64; 3]]) -> [f64; 2] {
    if pts.is_empty() {
        return [0.0, 0.0];
    }
    let n = pts.len() as f64;
    let sx: f64 = pts.iter().map(|p| p[0]).sum();
    let sy: f64 = pts.iter().map(|p| p[1]).sum();
    [sx / n, sy / n]
}
