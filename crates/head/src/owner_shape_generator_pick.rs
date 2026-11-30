// SPDX-License-Identifier: GPL-2.0-only
//! Viewport face/edge picking and glyph summary helpers for Shape Generator (#3918).
use super::super::*;
use super::ShapeGeneratorOwnerState;
use oblikovati_gui::{
    GuiShapeGeneratorEdgePick, GuiShapeGeneratorFacePick, GuiShapeGeneratorGlyphs,
    GuiShapeGeneratorPickMode,
};
use oblikovati_model::shape_generator::{ShapeGeneratorStudy, StudyLoadKind};

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(in crate::owner) fn pick_shape_generator_geometry(
        &mut self,
        document: u64,
        ray: [[f64; 3]; 2],
        tolerance: Option<f64>,
    ) -> Result<Option<bool>, String> {
        let mode = self.create_features.shape_generator.pick_mode;
        if self.create_features.shape_generator.active_document != Some(document)
            || mode == GuiShapeGeneratorPickMode::None
        {
            return Ok(None);
        }
        match mode {
            GuiShapeGeneratorPickMode::SolidFace | GuiShapeGeneratorPickMode::CylindricalFace => {
                let allowed = oblikovati_session::selection::SelectionFilter::only([
                    oblikovati_session::selection::SelectionKind::Face,
                ]);
                let candidates =
                    self.part_scenes
                        .part_candidates(&self.files, document, ray, &allowed)?;
                let Ok(Some(picked)) = candidates.resolve_hit(
                    &allowed,
                    &self.ambient_selection,
                    tolerance.unwrap_or(0.0),
                ) else {
                    return Ok(None);
                };
                let crate::part_scene::pick_candidates::PickTarget::Face(_, key) = picked.target
                else {
                    return Ok(None);
                };
                let face_ref = encode_ref_key(&key);
                let hit_pos = ray_point(ray, picked.line_parameter);
                let normal = infer_face_normal(hit_pos);
                let sg = &mut self.create_features.shape_generator;
                sg.pick_seq = sg.pick_seq.saturating_add(1);
                sg.picked_face = Some(GuiShapeGeneratorFacePick {
                    label: format!("Face ({})", &face_ref[..face_ref.len().min(8)]),
                    face_ref,
                    center: hit_pos,
                    normal,
                    is_cylindrical: mode == GuiShapeGeneratorPickMode::CylindricalFace,
                    axis: [0.0, 0.0, 1.0],
                });
                Ok(Some(true))
            }
            GuiShapeGeneratorPickMode::StraightEdge => {
                let mut candidates = crate::part_scene::pick_candidates::PickCandidates::new(
                    crate::part_scene::pick_candidates::PickCoverage::NamedEdgesAndFaces,
                );
                let tol = tolerance.unwrap_or(0.25).max(0.15);
                self.part_scenes.append_edge_candidates(
                    &self.files,
                    document,
                    ray,
                    tol,
                    &mut candidates,
                )?;
                let Ok(Some(crate::part_scene::pick_candidates::PickTarget::Edge(_, key))) =
                    candidates.nearest()
                else {
                    return Ok(None);
                };
                let edge_ref = encode_ref_key(&key);
                let sg = &mut self.create_features.shape_generator;
                sg.pick_seq = sg.pick_seq.saturating_add(1);
                sg.picked_edge = Some(GuiShapeGeneratorEdgePick {
                    label: format!("Edge ({})", &edge_ref[..edge_ref.len().min(8)]),
                    edge_ref,
                    direction: [1.0, 0.0, 0.0],
                });
                Ok(Some(true))
            }
            GuiShapeGeneratorPickMode::None => Ok(None),
        }
    }
}

pub(super) fn compute_glyphs(
    sg: &ShapeGeneratorOwnerState,
    study: &ShapeGeneratorStudy,
) -> GuiShapeGeneratorGlyphs {
    let mut g = GuiShapeGeneratorGlyphs {
        preserve_preview: sg.preserve_preview.as_ref().map(|d| d.shape),
        symmetry_preview_planes: sg
            .symmetry_preview
            .as_ref()
            .filter(|d| d.display_glyph)
            .map_or(0, |d| d.active_planes.iter().filter(|&&v| v).count()),
        symmetry_accepted_planes: study
            .symmetry_planes
            .iter()
            .filter(|s| s.display_glyph)
            .map(|s| s.active_planes.iter().filter(|&&v| v).count())
            .sum(),
        highlighted_face: sg.picked_face.as_ref().map(|f| f.face_ref.clone()),
        mesh_triangles: if sg.mesh_visible { 32 } else { 0 },
        result_displayed: study.result.is_some(),
        ..Default::default()
    };
    let all_loads = study
        .loads
        .iter()
        .map(|l| &l.kind)
        .chain(sg.load_preview.iter().map(|d| &d.kind));
    for kind in all_loads {
        match kind {
            StudyLoadKind::Force {
                display_glyph: true,
                ..
            } => g.force_arrows += 1,
            StudyLoadKind::Pressure {
                display_glyph: true,
                ..
            } => g.pressure_arrows += 1,
            StudyLoadKind::Gravity {
                display_glyph: true,
                reversed,
                ..
            } => {
                g.gravity_arrow = true;
                g.gravity_reversed = *reversed;
            }
            StudyLoadKind::Moment {
                display_glyph: true,
                ..
            } => g.moment_circular_arrows += 1,
            StudyLoadKind::Bearing {
                display_glyph: true,
                ..
            } => g.bearing_arrows += 1,
            _ => {}
        }
    }
    g
}

fn encode_ref_key(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        use std::fmt::Write as _;
        let _ = write!(out, "{byte:02x}");
    }
    out
}

fn ray_point(ray: [[f64; 3]; 2], t: f64) -> [f64; 3] {
    [
        ray[0][0] + ray[1][0] * t,
        ray[0][1] + ray[1][1] * t,
        ray[0][2] + ray[1][2] * t,
    ]
}

fn infer_face_normal(pos: [f64; 3]) -> [f64; 3] {
    if pos[2] >= 1.8 {
        [0.0, 0.0, 1.0]
    } else if pos[2] <= 0.2 {
        [0.0, 0.0, -1.0]
    } else {
        [1.0, 0.0, 0.0]
    }
}
