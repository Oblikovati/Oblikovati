// SPDX-License-Identifier: GPL-2.0-only
//! Viewport geometry picking (vertices, edges, faces, work planes) for Work Plane creation (#3918).

use oblikovati_gui::{GuiWorkPlaneMode, GuiWorkPlanePick, GuiWorkPlaneViewportPick};

impl_desktop_owner! {
    pub(in crate::owner) fn pick_work_plane_geometry(
        &mut self,
        document: u64,
        ray: [[f64; 3]; 2],
        depth_window: Option<f64>,
    ) -> Result<Option<bool>, String> {
        let Some(mode) = self.create_features.work_plane.active_mode else {
            return Ok(None);
        };
        let tolerance = depth_window.unwrap_or(0.5).max(0.35);
        let mut picks = Vec::new();
        match mode {
            GuiWorkPlaneMode::ThreePoints => {
                self.append_vertex_picks(document, ray, tolerance, &mut picks)?;
            }
            GuiWorkPlaneMode::TwoCoplanarEdges => {
                self.append_edge_picks(document, ray, tolerance, &mut picks)?;
            }
            GuiWorkPlaneMode::MidplaneTwoPlanes => {
                self.append_plane_or_face_picks(document, ray, &mut picks)?;
            }
            GuiWorkPlaneMode::ParallelThroughPoint => {
                self.append_vertex_picks(document, ray, tolerance, &mut picks)?;
                self.append_plane_or_face_picks(document, ray, &mut picks)?;
            }
            GuiWorkPlaneMode::NormalToAxisThroughPoint | GuiWorkPlaneMode::LineThroughPoint => {
                self.append_vertex_picks(document, ray, tolerance, &mut picks)?;
                self.append_edge_picks(document, ray, tolerance, &mut picks)?;
            }
            GuiWorkPlaneMode::AngleToPlaneAroundEdge => {
                self.append_edge_picks(document, ray, tolerance, &mut picks)?;
                self.append_plane_or_face_picks(document, ray, &mut picks)?;
            }
            GuiWorkPlaneMode::MidplaneOfTorus => {
                self.append_face_picks(document, ray, &mut picks)?;
            }
            GuiWorkPlaneMode::TangentThroughEdge => {
                self.append_edge_picks(document, ray, tolerance, &mut picks)?;
                self.append_face_picks(document, ray, &mut picks)?;
            }
            GuiWorkPlaneMode::TangentThroughPoint => {
                self.append_vertex_picks(document, ray, tolerance, &mut picks)?;
                self.append_face_picks(document, ray, &mut picks)?;
            }
            GuiWorkPlaneMode::TangentParallelToPlane => {
                self.append_plane_or_face_picks(document, ray, &mut picks)?;
            }
            GuiWorkPlaneMode::NormalToCurveAtPoint => {
                self.append_spatial_curve_picks(document, ray, tolerance, &mut picks)?;
            }
            GuiWorkPlaneMode::General => {
                self.append_vertex_picks(document, ray, tolerance, &mut picks)?;
                self.append_edge_picks(document, ray, tolerance, &mut picks)?;
                self.append_plane_or_face_picks(document, ray, &mut picks)?;
            }
        }
        if picks.is_empty() {
            return Ok(Some(false));
        }
        self.create_features.work_plane.pick_seq += 1;
        let sequence = self.create_features.work_plane.pick_seq;
        self.create_features.work_plane.last_pick = Some(GuiWorkPlaneViewportPick {
            sequence,
            document,
            candidates: picks,
        });
        Ok(Some(true))
    }

    fn append_sorted_topology_picks(
        &self,
        document: u64,
        out: &mut Vec<GuiWorkPlanePick>,
        mut collect: impl FnMut(
            &oblikovati_martensite::NamedSolid,
            &oblikovati_model::history::DocumentEditHistory,
            oblikovati_model::identity::DocumentGuid,
            &mut Vec<(f64, f64, Vec<u8>)>,
        ) -> Result<(), String>,
        wrap: impl Fn(Vec<u8>) -> GuiWorkPlanePick,
    ) -> Result<(), String> {
        let (session, guid) = self.workspace_session_and_guid(document)?;
        let mut hits = Vec::new();
        for (_, body) in self.part_scenes.current(session)?.ordered_body_outputs() {
            collect(body, session.history(), guid, &mut hits)?;
        }
        hits.sort_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.total_cmp(&b.1)));
        out.extend(hits.into_iter().map(|(_, _, key)| wrap(key)));
        Ok(())
    }

    fn append_vertex_picks(
        &self,
        document: u64,
        ray: [[f64; 3]; 2],
        tolerance: f64,
        out: &mut Vec<GuiWorkPlanePick>,
    ) -> Result<(), String> {
        self.append_sorted_topology_picks(
            document,
            out,
            |body, history, guid, hits| {
                for hit in body.named_vertex_hits_on_ray(history, guid, ray, tolerance)? {
                    hits.push((hit.distance, hit.reach, hit.key));
                }
                Ok(())
            },
            GuiWorkPlanePick::TopologyVertex,
        )
    }

    fn append_edge_picks(
        &self,
        document: u64,
        ray: [[f64; 3]; 2],
        tolerance: f64,
        out: &mut Vec<GuiWorkPlanePick>,
    ) -> Result<(), String> {
        self.append_sorted_topology_picks(
            document,
            out,
            |body, history, guid, hits| {
                for hit in body.edge_hits_on_ray(history, guid, ray, tolerance)? {
                    if hit.distance <= tolerance {
                        hits.push((hit.distance, hit.reach, hit.key));
                    }
                }
                Ok(())
            },
            GuiWorkPlanePick::TopologyEdge,
        )
    }

    fn append_part_pick_targets(
        &self,
        document: u64,
        ray: [[f64; 3]; 2],
        kinds: impl IntoIterator<Item = oblikovati_session::selection::SelectionKind>,
        include_planes: bool,
        out: &mut Vec<GuiWorkPlanePick>,
    ) -> Result<(), String> {
        let allowed = oblikovati_session::selection::SelectionFilter::only(kinds);
        let mut candidates = self
            .part_scenes
            .part_candidates(&self.files, document, ray, &allowed)?;
        if include_planes {
            self.append_visible_plane_hits(document, ray, &mut candidates)?;
        }
        for target in candidates.into_sorted_targets() {
            match target {
                crate::part_scene::pick_candidates::PickTarget::WorkPlane(id) if include_planes => {
                    out.push(GuiWorkPlanePick::WorkPlane(id));
                }
                crate::part_scene::pick_candidates::PickTarget::Face(_, key) => {
                    out.push(GuiWorkPlanePick::TopologyFace(key));
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn append_face_picks(
        &self,
        document: u64,
        ray: [[f64; 3]; 2],
        out: &mut Vec<GuiWorkPlanePick>,
    ) -> Result<(), String> {
        self.append_part_pick_targets(
            document,
            ray,
            [oblikovati_session::selection::SelectionKind::Face],
            false,
            out,
        )
    }

    fn append_plane_or_face_picks(
        &self,
        document: u64,
        ray: [[f64; 3]; 2],
        out: &mut Vec<GuiWorkPlanePick>,
    ) -> Result<(), String> {
        self.append_part_pick_targets(
            document,
            ray,
            [
                oblikovati_session::selection::SelectionKind::WorkPlane,
                oblikovati_session::selection::SelectionKind::Face,
            ],
            true,
            out,
        )
    }

    fn append_spatial_curve_picks(
        &self,
        document: u64,
        ray: [[f64; 3]; 2],
        tolerance: f64,
        out: &mut Vec<GuiWorkPlanePick>,
    ) -> Result<(), String> {
        let session = self.workspace_session(document)?;
        for spatial in session.snapshot().sketches.spatial_sketches() {
            if !spatial.visible() {
                continue;
            }
            for helix in spatial.helices() {
                let mut hit_endpoint = false;
                for at_end in [false, true] {
                    if let Ok((pt, _)) = helix.endpoint(at_end)
                        && super::super::owner_sweep::ray_hits_segment(ray, [pt, pt], tolerance)
                    {
                        out.push(GuiWorkPlanePick::SpatialCurveEndpoint(
                            spatial.id(),
                            helix.id,
                            at_end,
                        ));
                        hit_endpoint = true;
                    }
                }
                if hit_endpoint
                    || super::super::owner_spatial_sketch::ray_hits_helix(ray, helix, tolerance)
                {
                    out.push(GuiWorkPlanePick::SpatialCurve(spatial.id(), helix.id));
                }
            }
        }
        Ok(())
    }
}
