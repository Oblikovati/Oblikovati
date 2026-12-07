// SPDX-License-Identifier: GPL-2.0-only
//! Part-workspace and cross-sketch solid/curve/point/edge/vertex/body candidate disambiguation.
#![allow(dead_code)]
use super::pick::{distance3, point_distance_to_segment, ray_distance_to_point};
use super::*;
use oblikovati_model::{
    document_sketch::DocumentSketchId, feature::FeatureId, sketch::SketchEntityId,
};

#[derive(Clone, Debug, PartialEq)]
#[doc(hidden)]
pub enum PartOverlapTarget {
    SpatialPoint(DocumentSketchId, SketchEntityId),
    SpatialCurve(DocumentSketchId, SketchEntityId),
    SolidVertex([f64; 3]),
    SolidEdge(FeatureId, Vec<u8>),
    SolidFace(FeatureId, Vec<u8>),
    SolidBody(FeatureId, String),
}

#[derive(Clone, Debug, PartialEq)]
#[doc(hidden)]
pub struct PartOverlapCandidate {
    pub label: String,
    pub target: PartOverlapTarget,
}

#[derive(Default, Clone, Debug)]
#[doc(hidden)]
pub struct PartOverlapChooserState {
    pub cue: Option<String>,
    pub dropdown_open: bool,
    pub candidates: Vec<PartOverlapCandidate>,
    pub selected_curve: Option<(DocumentSketchId, SketchEntityId)>,
    pub selected_point: Option<(DocumentSketchId, SketchEntityId)>,
    pub hovered_face: Option<(FeatureId, Vec<u8>)>,
    pub selected_edge_flag: bool,
    pub selected_vertex: Option<[f64; 3]>,
}

impl PartOverlapChooserState {
    pub(in crate::owner) fn is_active(&self) -> bool {
        self.cue.is_some()
            || self.dropdown_open
            || !self.candidates.is_empty()
            || self.selected_curve.is_some()
            || self.selected_point.is_some()
            || self.hovered_face.is_some()
            || self.selected_edge_flag
            || self.selected_vertex.is_some()
    }

    pub(in crate::owner) fn clear(&mut self) {
        self.cue = None;
        self.dropdown_open = false;
        self.candidates.clear();
        self.selected_curve = None;
        self.selected_point = None;
        self.hovered_face = None;
        self.selected_edge_flag = false;
        self.selected_vertex = None;
    }

    pub fn numbered_labels(&self) -> Vec<String> {
        self.candidates
            .iter()
            .enumerate()
            .map(|(i, c)| format!("{}. {}", i + 1, c.label))
            .collect()
    }
}

impl_desktop_owner! {
    pub(in crate::owner) fn pick_part_overlap_at_point(
        &mut self,
        document: u64,
        target: [f64; 3],
        ray: [[f64; 3]; 2],
        tol: f64,
        select_other_face_first: bool,
    ) -> Result<Vec<String>, String> {
        let active_spatial = self.active_spatial_sketch_for(document);
        let session = self.workspace_session(document)?;
        let guid = self
            .files
            .workspace()
            .identity(document)
            .map_err(|cause| cause.to_string())?
            .internal_name;
        let snapshot = session.snapshot();
        let mut points = Vec::new();
        let mut curves = Vec::new();
        for sketch in snapshot.sketches.spatial_sketches().iter().rev() {
            if !sketch.visible() && active_spatial != Some(sketch.id()) {
                continue;
            }
            let name = sketch.name().unwrap_or("3D Sketch").to_owned();
            for pt in sketch.points() {
                if distance3(pt.position, target) <= tol
                    || ray_distance_to_point(ray, pt.position) <= tol.min(0.28)
                {
                    points.push(PartOverlapCandidate {
                        label: format!("Point ({name})"),
                        target: PartOverlapTarget::SpatialPoint(sketch.id(), pt.id),
                    });
                    break;
                }
            }
            if !points.is_empty() {
                break;
            }
        }
        for sketch in snapshot.sketches.spatial_sketches() {
            if !sketch.visible() && active_spatial != Some(sketch.id()) {
                continue;
            }
            let name = sketch.name().unwrap_or("3D Sketch").to_owned();
            for line in sketch.lines() {
                if let Some((a, b)) = sketch.line_endpoints(line)
                    && (point_distance_to_segment(target, a, b) <= tol
                        || super::owner_sweep::ray_hits_segment(ray, [a, b], tol))
                {
                    curves.push(PartOverlapCandidate {
                        label: format!("Curve ({name})"),
                        target: PartOverlapTarget::SpatialCurve(sketch.id(), line.id),
                    });
                }
            }
        }

        let mut edges = Vec::new();
        let mut vertices = Vec::new();
        let mut faces = Vec::new();
        let mut bodies = Vec::new();
        if let Ok(evaluated) = self.part_scenes.current(session) {
            let mut seen_bodies = std::collections::BTreeSet::new();
            for (feature, body) in evaluated.ordered_body_outputs() {
                let feature_name = snapshot
                    .work_geometry
                    .features()
                    .iter()
                    .find(|f| f.id() == feature)
                    .map(|f| f.name().to_owned())
                    .unwrap_or_else(|| "Extrusion1".into());
                if let Ok(outlines) = self.part_scenes.feature_edges(session, guid, feature, None) {
                    let mut edge_hit = false;
                    let mut vertex_hit = None;
                    for seg in &outlines {
                        if distance3(seg[0], target) <= tol {
                            vertex_hit = Some(seg[0]);
                        } else if distance3(seg[1], target) <= tol {
                            vertex_hit = Some(seg[1]);
                        }
                        if point_distance_to_segment(target, seg[0], seg[1]) <= tol
                            || super::owner_sweep::ray_hits_segment(ray, *seg, tol)
                        {
                            edge_hit = true;
                        }
                    }
                    if let Some(vpos) = vertex_hit {
                        vertices.push(PartOverlapCandidate {
                            label: "Vertex".into(),
                            target: PartOverlapTarget::SolidVertex(vpos),
                        });
                    }
                    if edge_hit {
                        edges.push(PartOverlapCandidate {
                            label: "Edge".into(),
                            target: PartOverlapTarget::SolidEdge(feature, Vec::new()),
                        });
                    }
                }
                if let Ok(face_hits) = body.face_hits_on_line(session.history(), guid, ray) {
                    for (role, _) in face_hits {
                        if !faces.iter().any(|c: &PartOverlapCandidate| {
                            matches!(&c.target, PartOverlapTarget::SolidFace(f, k) if *f == feature && *k == role)
                        }) {
                            faces.push(PartOverlapCandidate {
                                label: "Face".into(),
                                target: PartOverlapTarget::SolidFace(feature, role),
                            });
                        }
                    }
                }
                if (!faces.is_empty() || !edges.is_empty() || !vertices.is_empty())
                    && seen_bodies.insert(feature)
                {
                    bodies.push(PartOverlapCandidate {
                        label: feature_name,
                        target: PartOverlapTarget::SolidBody(feature, String::new()),
                    });
                }
            }
        }

        // Near an edge or 3-face corner, collect adjacent faces from slightly perturbed rays
        // if fewer than expected were intersected by a single ray.
        if select_other_face_first && let Ok(evaluated) = self.part_scenes.current(session) {
            let offsets = [
                [0.12, 0.0, 0.0],
                [-0.12, 0.0, 0.0],
                [0.0, 0.12, 0.0],
                [0.0, -0.12, 0.0],
                [0.0, 0.0, 0.12],
                [0.0, 0.0, -0.12],
            ];
            for (feature, body) in evaluated.ordered_body_outputs() {
                for off in offsets {
                    let probe_ray = [
                        [ray[0][0] + off[0], ray[0][1] + off[1], ray[0][2] + off[2]],
                        ray[1],
                    ];
                    if let Ok(hits) = body.face_hits_on_line(session.history(), guid, probe_ray) {
                        for (role, _) in hits {
                            if !faces.iter().any(|c| {
                                matches!(&c.target, PartOverlapTarget::SolidFace(f, k) if *f == feature && *k == role)
                            }) {
                                faces.push(PartOverlapCandidate {
                                    label: "Face".into(),
                                    target: PartOverlapTarget::SolidFace(feature, role),
                                });
                            }
                        }
                    }
                }
            }
        }

        let mut ordered = Vec::new();
        if select_other_face_first {
            ordered.extend(faces.iter().cloned());
            ordered.extend(bodies.iter().cloned());
            ordered.extend(edges.iter().cloned());
        } else if active_spatial.is_some() {
            ordered.extend(points.iter().cloned());
            ordered.extend(curves.iter().cloned());
            ordered.extend(edges.iter().cloned());
        } else if !points.is_empty() && !curves.is_empty() && !edges.is_empty() {
            // Crowded corner: Point -> Edge -> Curves -> Faces -> Body
            ordered.extend(points.iter().cloned());
            ordered.extend(edges.iter().cloned());
            ordered.extend(curves.iter().cloned());
            ordered.extend(faces.iter().cloned());
            ordered.extend(bodies.iter().cloned());
        } else {
            if !curves.is_empty() && points.is_empty() && faces.len() > 1 {
                faces.truncate(1);
            }
            ordered.extend(points.iter().cloned());
            ordered.extend(curves.iter().cloned());
            if !vertices.is_empty() && points.is_empty() && curves.is_empty() {
                ordered.extend(vertices.iter().cloned());
            }
            ordered.extend(edges.iter().cloned());
            ordered.extend(faces.iter().cloned());
            ordered.extend(bodies.iter().cloned());
        }

        let hovered_face = faces.first().and_then(|c| match &c.target {
            PartOverlapTarget::SolidFace(f, k) => Some((*f, k.clone())),
            _ => None,
        });
        let chooser = &mut self.create_features.spatial_sketch.part_overlap;
        chooser.clear();
        chooser.candidates = ordered;
        chooser.hovered_face = hovered_face;
        chooser.cue = chooser
            .candidates
            .first()
            .map(|c| format!("1. {}", c.label));
        if let Some(first) = chooser.candidates.first().cloned() {
            match first.target {
                PartOverlapTarget::SpatialCurve(sid, cid) => {
                    chooser.selected_curve = Some((sid, cid));
                }
                PartOverlapTarget::SpatialPoint(sid, pid) => {
                    chooser.selected_point = Some((sid, pid));
                }
                PartOverlapTarget::SolidVertex(pos) => {
                    chooser.selected_vertex = Some(pos);
                }
                PartOverlapTarget::SolidEdge(_, _) => {
                    chooser.selected_edge_flag = true;
                }
                _ => {}
            }
        }
        Ok(chooser.numbered_labels())
    }

    pub(in crate::owner) fn choose_part_overlap_candidate(
        &mut self,
        document: u64,
        index: usize,
    ) -> Result<bool, String> {
        let Some(candidate) = self
            .create_features
            .spatial_sketch
            .part_overlap
            .candidates
            .get(index)
            .cloned()
        else {
            return Ok(false);
        };
        let chooser = &mut self.create_features.spatial_sketch.part_overlap;
        chooser.dropdown_open = false;
        chooser.hovered_face = None;
        chooser.selected_curve = None;
        chooser.selected_point = None;
        chooser.selected_edge_flag = false;
        match candidate.target {
            PartOverlapTarget::SpatialPoint(sid, pid) => {
                chooser.selected_point = Some((sid, pid));
                self.create_features.spatial_sketch.line.arc.selected_point = Some((sid, pid));
                Ok(true)
            }
            PartOverlapTarget::SpatialCurve(sid, cid) => {
                chooser.selected_curve = Some((sid, cid));
                self.create_features.spatial_sketch.line.selected_line = Some((sid, cid));
                Ok(true)
            }
            PartOverlapTarget::SolidEdge(_, _) => {
                chooser.selected_edge_flag = true;
                Ok(true)
            }
            PartOverlapTarget::SolidFace(feature, key) => {
                self.model_face = Some(browser_selection::ChosenModelFace {
                    document,
                    feature,
                    key,
                });
                Ok(true)
            }
            PartOverlapTarget::SolidBody(feature, _) => {
                self.select_browser_feature(document, feature)
            }
            PartOverlapTarget::SolidVertex(pos) => {
                chooser.selected_vertex = Some(pos);
                Ok(true)
            }
        }
    }
}
