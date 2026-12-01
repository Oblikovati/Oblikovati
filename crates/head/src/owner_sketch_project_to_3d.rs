// SPDX-License-Identifier: GPL-2.0-only
//! Interactive 2D Sketch `Project to 3D Sketch` command, target picking, overlays, and Break Link.
use super::super::super::*;
use super::SketchProjectGeometryState;
use crate::{HeadWindow, sketch_tool::SketchToolState};
use oblikovati_gui::{
    GuiBrowserProjected2dSketch, GuiOriginPlaneKind, GuiProjectTo3dTarget,
    GuiSketchProjectGeometryMode, GuiSketchProjectTo3dStatus,
};
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    history::DocumentSnapshot,
    sketch::SketchEntityId,
    spatial_sketch::{
        SpatialProjectFacePlane, SpatialSketch, SpatialSketchProjectedFrom2d,
        project_2d_circle_onto_plane,
    },
    theme::Rgba,
};
use oblikovati_viewport::{ViewportDatumAxis, ViewportDatumPlane};

const PROJECT_TO_3D_PROMPT: &str = "Select faces or work planes to project onto";
const FACE_HIGHLIGHT_FILL: Rgba = Rgba {
    r: 0.20,
    g: 0.55,
    b: 1.0,
    a: 0.30,
};
const FACE_HIGHLIGHT_BORDER: Rgba = Rgba {
    r: 0.20,
    g: 0.55,
    b: 1.0,
    a: 0.95,
};
const CIRCLE_DEFAULT_PURPLE: Rgba = Rgba {
    r: 0.68,
    g: 0.32,
    b: 0.92,
    a: 1.0,
};
const CIRCLE_SELECTED_BLUE: Rgba = Rgba {
    r: 0.20,
    g: 0.55,
    b: 1.0,
    a: 1.0,
};

#[derive(Clone, Debug, Default)]
pub(crate) struct SketchProjectTo3dState {
    pub target_face: Option<SpatialProjectFacePlane>,
    pub target_origin_plane: Option<GuiOriginPlaneKind>,
}

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(super) fn start_sketch_project_to_3d(&mut self) -> Result<bool, String> {
        let (edit, generation) = self.capture_sketch_tool_context()?;
        self.require_project_transaction_clear(edit.document)?;
        self.retire_sketch_tool()?;
        self.clear_geometric_picks(edit)?;
        self.sketch_memory.projection_flyout_open = false;
        let status = GuiSketchProjectTo3dStatus {
            faces_selector_active: true,
            target: GuiProjectTo3dTarget::None,
        };
        self.sketch_tool = Some(SketchToolState::ProjectGeometry(Box::new(
            SketchProjectGeometryState {
                edit,
                generation,
                mode: GuiSketchProjectGeometryMode::ProjectTo3d(status),
                replace_target: None,
                project_to_3d: SketchProjectTo3dState::default(),
            },
        )));
        self.placement_notice(PROJECT_TO_3D_PROMPT.into());
        self.part_scenes.invalidate_presentation();
        Ok(true)
    }

    pub(super) fn set_project_to_3d_faces_active(&mut self) -> Result<bool, String> {
        let Some(SketchToolState::ProjectGeometry(tool)) = self.sketch_tool.as_mut() else {
            return Ok(false);
        };
        let GuiSketchProjectGeometryMode::ProjectTo3d(status) = &mut tool.mode else {
            return Ok(false);
        };
        status.faces_selector_active = true;
        self.placement_notice(PROJECT_TO_3D_PROMPT.into());
        Ok(true)
    }

    pub(super) fn pick_project_to_3d_origin_plane(
        &mut self,
        plane: GuiOriginPlaneKind,
    ) -> Result<bool, String> {
        let Some(SketchToolState::ProjectGeometry(tool)) = self.sketch_tool.as_mut() else {
            return Ok(false);
        };
        let GuiSketchProjectGeometryMode::ProjectTo3d(status) = &mut tool.mode else {
            return Ok(false);
        };
        tool.project_to_3d.target_face = None;
        tool.project_to_3d.target_origin_plane = Some(plane);
        status.target = GuiProjectTo3dTarget::OriginPlane(plane);
        self.part_scenes.invalidate_presentation();
        Ok(true)
    }

    pub(super) fn handle_sketch_project_to_3d_click(
        &mut self,
        tool: &mut SketchProjectGeometryState,
        pixel: [i32; 2],
        window: &dyn HeadWindow,
    ) -> Result<bool, String> {
        let Ok(ray) = window.view_line(pixel) else {
            return Ok(false);
        };
        let Some(face) = self.pick_project_to_3d_face(tool.edit.document, ray)? else {
            return Ok(false);
        };
        tool.project_to_3d.target_face = Some(face);
        tool.project_to_3d.target_origin_plane = None;
        if let GuiSketchProjectGeometryMode::ProjectTo3d(status) = &mut tool.mode {
            status.target = GuiProjectTo3dTarget::Face { count: 1 };
        }
        self.part_scenes.invalidate_presentation();
        Ok(true)
    }

    pub(super) fn confirm_sketch_project_to_3d(&mut self) -> Result<bool, String> {
        let Some(SketchToolState::ProjectGeometry(tool)) = self.sketch_tool.as_ref() else {
            return Ok(false);
        };
        if !matches!(tool.mode, GuiSketchProjectGeometryMode::ProjectTo3d(_)) {
            return Ok(false);
        }
        let target_face = match (
            tool.project_to_3d.target_face,
            tool.project_to_3d.target_origin_plane,
        ) {
            (Some(face), _) => face,
            (None, Some(plane)) => origin_plane_as_face(plane),
            (None, None) => return Ok(false),
        };
        let edit = tool.edit;
        let source_normal = edit.plane.normal();
        self.files
            .commands(edit.document)
            .map_err(|cause| cause.to_string())?
            .run("Project to 3D Sketch", |snapshot, ids| {
                let source = snapshot
                    .sketches
                    .sketches()
                    .iter()
                    .find(|s| s.id() == edit.sketch)
                    .ok_or_else(|| format!("source sketch {:?}: not found", edit.sketch))?
                    .clone();
                let source_name = source.name().to_owned();
                let new_sketch_id = ids.allocate_sketch().map_err(|e| e.to_string())?;
                let next_name = next_spatial_sketch_name(snapshot);
                let mut circles = Vec::new();
                let mut circle_ids = Vec::new();
                let mut points = Vec::new();
                let mut point_ids = Vec::new();
                let geom = source.geometry();
                for circle in geom.circles() {
                    let center_2d = geom
                        .point(circle.center)
                        .map_err(|e| e.to_string())?
                        .position;
                    let center_3d = edit.plane.to_model(center_2d).map_err(|e| e.to_string())?;
                    let cid = ids.allocate_sketch_entity().map_err(|e| e.to_string())?;
                    let projected = project_2d_circle_onto_plane(
                        cid,
                        center_3d,
                        source_normal,
                        circle.radius,
                        &target_face,
                        false,
                    )?;
                    if points.is_empty() {
                        let pid = ids.allocate_sketch_entity().map_err(|e| e.to_string())?;
                        points.push(oblikovati_model::spatial_sketch::SpatialSketchPoint {
                            id: pid,
                            position: projected.center,
                        });
                        point_ids.push(pid);
                    }
                    circle_ids.push(cid);
                    circles.push(projected);
                }
                let link_id = ids.allocate_sketch_entity().map_err(|e| e.to_string())?;
                let link = SpatialSketchProjectedFrom2d {
                    id: link_id,
                    source_sketch: edit.sketch,
                    source_sketch_name: source_name,
                    target_face,
                    circle_ids,
                    line_ids: Vec::new(),
                    point_ids,
                };
                let spatial =
                    SpatialSketch::new(new_sketch_id, Some(next_name), points, Vec::new())?
                        .with_circles(circles)?
                        .with_projected_from_2d(vec![link])?;
                snapshot
                    .sketches
                    .add_spatial(spatial)
                    .map_err(|cause| cause.to_string())
            })
            .map_err(|cause| cause.to_string())?;
        self.retire_sketch_tool()?;
        self.command_notice = Some(DesktopCommandNotice::Ready);
        self.part_scenes.invalidate_presentation();
        Ok(true)
    }

    pub(super) fn select_projected_2d_child(
        &mut self,
        sketch: DocumentSketchId,
        feature: SketchEntityId,
    ) -> Result<bool, String> {
        self.create_features
            .spatial_sketch
            .line
            .project_to_surface
            .selected_projected_2d = Some((sketch, feature));
        self.part_scenes.invalidate_presentation();
        Ok(true)
    }

    pub(super) fn break_projected_2d_link(
        &mut self,
        sketch: DocumentSketchId,
        feature: SketchEntityId,
    ) -> Result<bool, String> {
        let Some(document) = self.files.workspace().active_document() else {
            return Ok(false);
        };
        self.files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .run("Break Link", |snapshot, _| {
                let current = snapshot
                    .sketches
                    .spatial(sketch)
                    .ok_or_else(|| format!("3D sketch {sketch:?}: not found"))?
                    .clone();
                let updated = current.without_projected_from_2d(feature)?;
                snapshot
                    .sketches
                    .replace_spatial(updated)
                    .map_err(|cause| cause.to_string())
            })
            .map_err(|cause| cause.to_string())?;
        let sel = &mut self
            .create_features
            .spatial_sketch
            .line
            .project_to_surface
            .selected_projected_2d;
        if *sel == Some((sketch, feature)) {
            *sel = None;
        }
        self.part_scenes.invalidate_presentation();
        Ok(true)
    }

    pub(in crate::owner) fn append_project_to_3d_preview(
        &self,
        axes: &mut Vec<ViewportDatumAxis>,
        planes: &mut Vec<ViewportDatumPlane>,
    ) {
        let Some(SketchToolState::ProjectGeometry(tool)) = self.sketch_tool.as_ref() else {
            return;
        };
        if !matches!(tool.mode, GuiSketchProjectGeometryMode::ProjectTo3d(_)) {
            return;
        }
        let face = match (
            tool.project_to_3d.target_face,
            tool.project_to_3d.target_origin_plane,
        ) {
            (Some(face), _) => face,
            (None, Some(plane)) => origin_plane_as_face(plane),
            (None, None) => return,
        };
        let half = 2.4;
        let o = face.origin;
        let u = scale3(face.x_axis, half);
        let v = scale3(face.y_axis, half);
        let plane = ViewportDatumPlane {
            corners: [
                sub3(sub3(o, u), v),
                sub3(add3(o, u), v),
                add3(add3(o, u), v),
                add3(sub3(o, u), v),
            ],
            fill: FACE_HIGHLIGHT_FILL,
            border: FACE_HIGHLIGHT_BORDER,
        };
        if plane.validate().is_ok() {
            planes.push(plane);
        }
        // Edge-on reference axis along the selected plane's primary direction.
        let edge_axis = ViewportDatumAxis {
            endpoints: [sub3(o, u), add3(o, u)],
            color: FACE_HIGHLIGHT_BORDER,
            width: 2.6,
            selected: true,
        };
        if edge_axis.validate().is_ok() {
            axes.push(edge_axis);
        }
    }

    fn pick_project_to_3d_face(
        &mut self,
        document: u64,
        ray: [[f64; 3]; 2],
    ) -> Result<Option<SpatialProjectFacePlane>, String> {
        let allowed = oblikovati_session::selection::SelectionFilter::only([
            oblikovati_session::selection::SelectionKind::Face,
        ]);
        let candidates = self
            .part_scenes
            .part_candidates(&self.files, document, ray, &allowed)?;
        let Ok(Some(picked)) = candidates.resolve_hit(&allowed, &self.ambient_selection, 0.0)
        else {
            return Ok(None);
        };
        let crate::part_scene::pick_candidates::PickTarget::Face(_, key) = picked.target else {
            return Ok(None);
        };
        let workspace = self.files.workspace();
        let session = workspace
            .session(document)
            .map_err(|cause| cause.to_string())?;
        let guid = workspace
            .identity(document)
            .map_err(|cause| cause.to_string())?
            .internal_name;
        for (body_idx, (_, body)) in self
            .part_scenes
            .current(session)?
            .ordered_body_outputs()
            .enumerate()
        {
            if let Ok(plane) = body.face_plane(session.history(), guid, &key) {
                let recipe = plane.recipe();
                let normal = cross3(recipe.x_axis, recipe.y_axis);
                let face_index = key.iter().fold(body_idx, |acc, &b| {
                    acc.wrapping_mul(31).wrapping_add(usize::from(b))
                });
                return Ok(Some(SpatialProjectFacePlane {
                    face_index,
                    origin: recipe.origin,
                    x_axis: recipe.x_axis,
                    y_axis: recipe.y_axis,
                    normal,
                }));
            }
        }
        Ok(None)
    }
}

/// Append viewport polyline outlines for all 3D sketch circles in `sketch`.
pub(in crate::owner) fn append_spatial_circles(
    axes: &mut Vec<ViewportDatumAxis>,
    sketch: &SpatialSketch,
    selected_projected_2d: Option<(DocumentSketchId, SketchEntityId)>,
) {
    let highlighted_entry = selected_projected_2d
        .filter(|(sid, _)| *sid == sketch.id())
        .and_then(|(_, fid)| sketch.projected_from_2d_entry(fid));
    for circle in sketch.circles() {
        let selected = highlighted_entry.is_some_and(|entry| entry.circle_ids.contains(&circle.id));
        let color = if selected {
            CIRCLE_SELECTED_BLUE
        } else {
            CIRCLE_DEFAULT_PURPLE
        };
        let width = if selected { 2.6 } else { 2.0 };
        let pts = circle.sample_points(64);
        for seg in pts.windows(2) {
            let item = ViewportDatumAxis {
                endpoints: [seg[0], seg[1]],
                color: color.clone(),
                width,
                selected,
            };
            if item.validate().is_ok() {
                axes.push(item);
            }
        }
    }
}

/// Collect Model Browser child rows for all associative 2D-to-3D projection links.
pub(in crate::owner) fn browser_projected_2d_sketches(
    snapshot: &DocumentSnapshot,
    selected: Option<(DocumentSketchId, SketchEntityId)>,
) -> Vec<GuiBrowserProjected2dSketch> {
    let mut rows = Vec::new();
    for spatial in snapshot.sketches.spatial_sketches() {
        for entry in spatial.projected_from_2d() {
            rows.push(GuiBrowserProjected2dSketch {
                sketch: spatial.id(),
                id: entry.id,
                label: entry.display_name(),
                selected: selected == Some((spatial.id(), entry.id)),
            });
        }
    }
    rows
}

fn next_spatial_sketch_name(snapshot: &DocumentSnapshot) -> String {
    let mut max_ordinal = snapshot.sketches.spatial_sketches().len() as u64;
    for spatial in snapshot.sketches.spatial_sketches() {
        if let Some(name) = spatial.name()
            && let Some(suffix) = name.strip_prefix("3D Sketch")
            && let Ok(num) = suffix.trim().parse::<u64>()
        {
            max_ordinal = max_ordinal.max(num);
        }
    }
    format!("3D Sketch{}", max_ordinal + 1)
}

fn origin_plane_as_face(plane: GuiOriginPlaneKind) -> SpatialProjectFacePlane {
    match plane {
        GuiOriginPlaneKind::Xy => SpatialProjectFacePlane {
            face_index: 0,
            origin: [0.0, 0.0, 0.0],
            x_axis: [1.0, 0.0, 0.0],
            y_axis: [0.0, 1.0, 0.0],
            normal: [0.0, 0.0, 1.0],
        },
        GuiOriginPlaneKind::Xz => SpatialProjectFacePlane {
            face_index: 0,
            origin: [0.0, 0.0, 0.0],
            x_axis: [1.0, 0.0, 0.0],
            y_axis: [0.0, 0.0, 1.0],
            normal: [0.0, 1.0, 0.0],
        },
        GuiOriginPlaneKind::Yz => SpatialProjectFacePlane {
            face_index: 0,
            origin: [0.0, 0.0, 0.0],
            x_axis: [0.0, 1.0, 0.0],
            y_axis: [0.0, 0.0, 1.0],
            normal: [1.0, 0.0, 0.0],
        },
    }
}

fn cross3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn add3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn sub3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn scale3(v: [f64; 3], s: f64) -> [f64; 3] {
    [v[0] * s, v[1] * s, v[2] * s]
}
