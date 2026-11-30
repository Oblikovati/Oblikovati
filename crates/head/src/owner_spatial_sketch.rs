// SPDX-License-Identifier: GPL-2.0-only
//! DesktopOwner 3D Spatial Sketch and Helical Curve authoring (#3918).
use super::*;
use oblikovati_gui::{
    GuiHelicalCurveEditSeed, GuiHelicalCurvePreview, GuiHelicalCurvePreviewState,
    GuiHelicalCurveRequest, GuiHelicalCurveViewportPick, GuiSpatialSketchAction,
};
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    history::DocumentSnapshot,
    quantity::{Dimension, Quantity},
    sketch::SketchEntityId,
    spatial_sketch::{SpatialSketch, SpatialSketchHelix},
    theme::Rgba,
};
use oblikovati_viewport::ViewportDatumAxis;
use std::collections::BTreeMap;

#[path = "owner_spatial_sketch_arc.rs"]
pub(in crate::owner) mod arc;
#[path = "owner_spatial_sketch_bend.rs"]
pub(in crate::owner) mod bend;
#[path = "owner_spatial_sketch_coincident.rs"]
pub(in crate::owner) mod coincident;
#[path = "owner_spatial_sketch_colinear.rs"]
pub(in crate::owner) mod colinear;
#[path = "owner_spatial_sketch_dimension.rs"]
pub(in crate::owner) mod dimension;
#[path = "owner_spatial_sketch_equal.rs"]
pub(in crate::owner) mod equal;
#[path = "owner_spatial_sketch_extend.rs"]
pub(in crate::owner) mod extend;
#[path = "owner_spatial_sketch_fix.rs"]
pub(in crate::owner) mod fix;
#[path = "owner_spatial_sketch_input.rs"]
pub(in crate::owner) mod input;
#[path = "owner_spatial_sketch_line.rs"]
pub(in crate::owner) mod line;
#[path = "owner_spatial_sketch_mirror.rs"]
pub(in crate::owner) mod mirror;
#[path = "owner_spatial_sketch_overlay.rs"]
pub(in crate::owner) mod overlay;
#[path = "owner_spatial_sketch_parallel.rs"]
pub(in crate::owner) mod parallel;
#[path = "owner_spatial_sketch_perpendicular.rs"]
pub(in crate::owner) mod perpendicular;
#[path = "owner_spatial_sketch_pick.rs"]
pub(in crate::owner) mod pick;
#[path = "owner_spatial_sketch_point.rs"]
pub(in crate::owner) mod point;
#[path = "owner_spatial_sketch_select.rs"]
pub(in crate::owner) mod select;
#[path = "owner_spatial_sketch_spline.rs"]
pub(in crate::owner) mod spline;
#[path = "owner_spatial_sketch_split.rs"]
pub(in crate::owner) mod split;
#[path = "owner_spatial_sketch_tangent.rs"]
pub(in crate::owner) mod tangent;
#[cfg(all(test, target_os = "linux"))]
#[path = "owner_spatial_sketch_test.rs"]
mod test_helpers;
#[path = "owner_spatial_sketch_trim.rs"]
pub(in crate::owner) mod trim;
use tangent::intersect_ray_with_xy_or_fallback;

/// Active 3D Spatial Sketch and Helical Curve authoring state owned by `DesktopOwner`.
#[derive(Default)]
pub(in crate::owner) struct SpatialSketchOwnerState {
    pub(in crate::owner) active: Option<(u64, DocumentSketchId)>,
    pub(in crate::owner) helix_dialog_open: bool,
    pub(in crate::owner) pick_seq: u64,
    pub(in crate::owner) last_pick: Option<GuiHelicalCurveViewportPick>,
    pub(in crate::owner) preview:
        Option<(GuiHelicalCurveRequest, Result<SpatialSketchHelix, String>)>,
    pub(in crate::owner) context_helix: Option<(u64, DocumentSketchId, SketchEntityId)>,
    pub(in crate::owner) planar_inspection_cache: model_browser::PlanarInspectionSlot,
    pub(in crate::owner) line: line::SpatialLineToolState,
}

const HELIX_COLOR: Rgba = Rgba {
    r: 0.68,
    g: 0.32,
    b: 0.92,
    a: 1.0,
};
const HELIX_PREVIEW_COLOR: Rgba = Rgba {
    r: 0.78,
    g: 0.48,
    b: 0.98,
    a: 0.95,
};

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(in crate::owner) fn active_spatial_sketch_for(
        &self,
        document: u64,
    ) -> Option<DocumentSketchId> {
        self.create_features
            .spatial_sketch
            .active
            .filter(|(doc, _)| *doc == document)
            .map(|(_, sketch)| sketch)
    }

    pub(in crate::owner) fn gui_helical_curve_preview(
        &self,
        document: u64,
    ) -> Option<GuiHelicalCurvePreviewState> {
        let (request, result) = self.create_features.spatial_sketch.preview.as_ref()?;
        (request.document == document).then(|| GuiHelicalCurvePreviewState {
            request: request.clone(),
            result: match result {
                Ok(_) => GuiHelicalCurvePreview::Ready,
                Err(cause) => GuiHelicalCurvePreview::Failed(cause.clone()),
            },
        })
    }

    pub(in crate::owner) fn spatial_sketch_command(
        &mut self,
        action: GuiSpatialSketchAction,
    ) -> Result<bool, String> {
        let Some(document) = self.files.workspace().active_document() else {
            return Ok(false);
        };
        match action {
            GuiSpatialSketchAction::Start => self.start_spatial_sketch(document),
            GuiSpatialSketchAction::Edit(sketch) => self.edit_spatial_sketch(document, sketch),
            GuiSpatialSketchAction::Finish => self.finish_spatial_sketch(document),
            GuiSpatialSketchAction::OpenHelicalCurve
            | GuiSpatialSketchAction::OpenEditHelicalCurve { .. } => {
                self.create_features.spatial_sketch.helix_dialog_open = true;
                self.create_features.spatial_sketch.preview = None;
                Ok(true)
            }
            GuiSpatialSketchAction::ClearHelicalCurve => {
                let changed = self.create_features.spatial_sketch.helix_dialog_open
                    || self.create_features.spatial_sketch.preview.is_some();
                self.create_features.spatial_sketch.helix_dialog_open = false;
                self.create_features.spatial_sketch.preview = None;
                Ok(changed)
            }
            GuiSpatialSketchAction::PreviewHelicalCurve(request) => {
                self.require_browser_document(request.document)?;
                let session = self
                    .files
                    .workspace()
                    .session(request.document)
                    .map_err(|cause| cause.to_string())?;
                let result = build_helix_from_request(session.snapshot(), &request);
                self.create_features.spatial_sketch.preview = Some((*request, result));
                Ok(true)
            }
            GuiSpatialSketchAction::CommitHelicalCurve(request) => {
                self.commit_helical_curve(*request)
            }
            other => self.spatial_line_action(document, other),
        }
    }

    fn start_spatial_sketch(&mut self, document: u64) -> Result<bool, String> {
        self.require_browser_document(document)?;
        let sketch_id = self
            .files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .run("Start 3D Sketch", |snapshot, ids| {
                let id = ids.allocate_sketch().map_err(|cause| cause.to_string())?;
                let ordinal = snapshot.sketches.spatial_sketches().len() + 1;
                let sketch = SpatialSketch::new(
                    id,
                    Some(format!("3D Sketch{ordinal}")),
                    Vec::new(),
                    Vec::new(),
                )?;
                snapshot
                    .sketches
                    .add_spatial(sketch)
                    .map_err(|cause| cause.to_string())?;
                Ok::<_, String>(id)
            })
            .map_err(|cause| cause.to_string())?;
        self.create_features.spatial_sketch.active = Some((document, sketch_id));
        self.create_features.spatial_sketch.helix_dialog_open = false;
        self.create_features.spatial_sketch.preview = None;
        self.create_features.spatial_sketch.context_helix = None;
        self.create_features.spatial_sketch.line.reset_for_sketch();
        Ok(true)
    }

    pub(in crate::owner) fn edit_spatial_sketch(
        &mut self,
        document: u64,
        sketch: DocumentSketchId,
    ) -> Result<bool, String> {
        self.require_browser_document(document)?;
        let exists = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?
            .snapshot()
            .sketches
            .spatial(sketch)
            .is_some();
        if !exists {
            return Err(format!(
                "3D sketch {sketch:?}: expected an existing spatial sketch"
            ));
        }
        self.create_features.spatial_sketch.active = Some((document, sketch));
        self.create_features.spatial_sketch.helix_dialog_open = false;
        self.create_features.spatial_sketch.preview = None;
        self.create_features.spatial_sketch.context_helix = None;
        self.create_features.spatial_sketch.line.reset_for_sketch();
        Ok(true)
    }

    fn finish_spatial_sketch(&mut self, document: u64) -> Result<bool, String> {
        if self.active_spatial_sketch_for(document).is_none() {
            return Ok(false);
        }
        self.create_features.spatial_sketch.active = None;
        self.create_features.spatial_sketch.helix_dialog_open = false;
        self.create_features.spatial_sketch.preview = None;
        self.create_features.spatial_sketch.context_helix = None;
        self.create_features.spatial_sketch.line.reset_for_sketch();
        self.part_scenes.ensure_current(&mut self.files, document)?;
        self.part_scenes.invalidate_presentation();
        Ok(true)
    }

    fn commit_helical_curve(&mut self, request: GuiHelicalCurveRequest) -> Result<bool, String> {
        self.require_browser_document(request.document)?;
        let validated = self
            .create_features
            .spatial_sketch
            .preview
            .as_ref()
            .filter(|(req, _)| *req == request)
            .and_then(|(_, res)| res.as_ref().ok().copied())
            .ok_or("helical curve: expected a validated preview")?;
        let label = if request.edit_helix.is_some() {
            "Edit Helical Curve"
        } else {
            "Helical Curve"
        };
        let sketch_id = request.sketch;
        let edit_id = request.edit_helix;
        self.files
            .commands(request.document)
            .map_err(|cause| cause.to_string())?
            .run(label, |snapshot, ids| {
                let current = snapshot
                    .sketches
                    .spatial(sketch_id)
                    .ok_or_else(|| format!("3D sketch {sketch_id:?}: not found"))?
                    .clone();
                let mut helices = current.helices().to_vec();
                if let Some(target_id) = edit_id {
                    let slot = helices
                        .iter_mut()
                        .find(|h| h.id == target_id)
                        .ok_or_else(|| format!("helix {target_id:?}: not found"))?;
                    *slot = SpatialSketchHelix {
                        id: target_id,
                        ..validated
                    };
                } else {
                    let entity_id = ids
                        .allocate_sketch_entity()
                        .map_err(|cause| cause.to_string())?;
                    helices.push(SpatialSketchHelix {
                        id: entity_id,
                        ..validated
                    });
                }
                let updated = current.with_helices(helices)?;
                snapshot
                    .sketches
                    .replace_spatial(updated)
                    .map_err(|cause| cause.to_string())
            })
            .map_err(|cause| cause.to_string())?;
        self.create_features.spatial_sketch.preview = None;
        self.create_features.spatial_sketch.helix_dialog_open = false;
        self.part_scenes.invalidate_presentation();
        Ok(true)
    }

    pub(in crate::owner) fn pick_helical_curve_point(
        &mut self,
        document: u64,
        ray: [[f64; 3]; 2],
    ) -> Result<Option<bool>, String> {
        if !self.create_features.spatial_sketch.helix_dialog_open
            || self.active_spatial_sketch_for(document).is_none()
        {
            return Ok(None);
        }
        let point = intersect_ray_with_xy_or_fallback(ray);
        self.create_features.spatial_sketch.pick_seq += 1;
        let sequence = self.create_features.spatial_sketch.pick_seq;
        self.create_features.spatial_sketch.last_pick = Some(GuiHelicalCurveViewportPick {
            sequence,
            document,
            point,
        });
        Ok(Some(true))
    }

    pub(in crate::owner) fn context_click_spatial_helix(
        &mut self,
        document: u64,
        ray: [[f64; 3]; 2],
        tolerance: Option<f64>,
    ) -> Result<bool, String> {
        let Some(sketch_id) = self.active_spatial_sketch_for(document) else {
            self.create_features.spatial_sketch.context_helix = None;
            return Ok(false);
        };
        let session = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?;
        let Some(spatial) = session.snapshot().sketches.spatial(sketch_id) else {
            return Ok(false);
        };
        let tol = tolerance.unwrap_or(0.5).max(0.35);
        for helix in spatial.helices() {
            if ray_hits_helix(ray, helix, tol) {
                self.create_features.spatial_sketch.context_helix =
                    Some((document, sketch_id, helix.id));
                return Ok(true);
            }
        }
        self.create_features.spatial_sketch.context_helix = None;
        Ok(false)
    }
}

pub(in crate::owner) fn ray_hits_helix(
    ray: [[f64; 3]; 2],
    helix: &SpatialSketchHelix,
    tolerance: f64,
) -> bool {
    let Ok(pts) = helix.sample_points(12) else {
        return false;
    };
    pts.windows(2)
        .any(|seg| super::owner_sweep::ray_hits_segment(ray, [seg[0], seg[1]], tolerance))
}

pub(in crate::owner) fn spatial_helix_edit_seeds(
    snapshot: &DocumentSnapshot,
) -> BTreeMap<(u64, u64), GuiHelicalCurveEditSeed> {
    let units = snapshot.parameters.units();
    let len_unit = units.preferred_name(Dimension::Length);
    let ang_unit = units.preferred_name(Dimension::Angle);
    let mut seeds = BTreeMap::new();
    for sketch in snapshot.sketches.spatial_sketches() {
        for helix in sketch.helices() {
            let diam = units.to_preferred(Quantity::new(helix.diameter, Dimension::Length));
            let pitch = units.to_preferred(Quantity::new(helix.pitch, Dimension::Length));
            let taper = units.to_preferred(Quantity::new(helix.taper_radians, Dimension::Angle));
            seeds.insert(
                (sketch.id().0, helix.id.0),
                GuiHelicalCurveEditSeed {
                    sketch: sketch.id(),
                    helix: helix.id,
                    axis_start: helix.axis_start,
                    axis_end: helix.axis_end,
                    start_point: helix.start_point,
                    diameter: format!("{} {len_unit}", format_clean(diam)),
                    pitch: format!("{} {len_unit}", format_clean(pitch)),
                    revolutions: format_clean(helix.revolutions),
                    taper: format!("{} {ang_unit}", format_clean(taper)),
                },
            );
        }
    }
    seeds
}

pub(in crate::owner) fn append_spatial_helix_overlays(
    axes: &mut Vec<ViewportDatumAxis>,
    snapshot: &DocumentSnapshot,
    active_spatial: Option<DocumentSketchId>,
    preview: Option<&SpatialSketchHelix>,
) {
    for sketch in snapshot.sketches.spatial_sketches() {
        if !sketch.visible() && active_spatial != Some(sketch.id()) {
            continue;
        }
        for helix in sketch.helices() {
            push_helix_segments(axes, helix, HELIX_COLOR, 2.0, false);
        }
    }
    if let Some(helix) = preview {
        push_helix_segments(axes, helix, HELIX_PREVIEW_COLOR, 2.2, true);
    }
}

fn push_helix_segments(
    axes: &mut Vec<ViewportDatumAxis>,
    helix: &SpatialSketchHelix,
    color: Rgba,
    width: f32,
    dashed: bool,
) {
    let Ok(points) = helix.sample_points(16) else {
        return;
    };
    for (idx, seg) in points.windows(2).enumerate() {
        if dashed && idx % 2 == 1 {
            continue;
        }
        let item = ViewportDatumAxis {
            endpoints: [seg[0], seg[1]],
            color: color.clone(),
            width,
            selected: false,
        };
        if item.validate().is_ok() {
            axes.push(item);
        }
    }
}

fn build_helix_from_request(
    snapshot: &DocumentSnapshot,
    request: &GuiHelicalCurveRequest,
) -> Result<SpatialSketchHelix, String> {
    let diameter = snapshot
        .parameters
        .evaluate_scalar_expression(&request.diameter, Dimension::Length)
        .map_err(|cause| format!("diameter {:?}: {cause}", request.diameter))?
        .value;
    let pitch = snapshot
        .parameters
        .evaluate_scalar_expression(&request.pitch, Dimension::Length)
        .map_err(|cause| format!("pitch {:?}: {cause}", request.pitch))?
        .value;
    let revolutions = snapshot
        .parameters
        .evaluate_scalar_expression(&request.revolutions, Dimension::Unitless)
        .map_err(|cause| format!("revolutions {:?}: {cause}", request.revolutions))?
        .value;
    let taper_text = normalize_angle(&request.taper);
    let taper_radians = snapshot
        .parameters
        .evaluate_scalar_expression(&taper_text, Dimension::Angle)
        .map_err(|cause| format!("taper {:?}: {cause}", request.taper))?
        .value;
    let helix = SpatialSketchHelix {
        id: request.edit_helix.unwrap_or(SketchEntityId(1)),
        axis_start: request.axis_start,
        axis_end: request.axis_end,
        start_point: request.start_point,
        diameter,
        pitch,
        revolutions,
        taper_radians,
    };
    helix.validate()?;
    Ok(helix)
}

fn normalize_angle(raw: &str) -> String {
    let trimmed = raw.trim();
    if let Some(stem) = trimmed.strip_suffix("degrees") {
        return format!("{stem}deg");
    }
    if let Some(stem) = trimmed.strip_suffix("degree") {
        return format!("{stem}deg");
    }
    if let Some(stem) = trimmed.strip_suffix('°') {
        return format!("{} deg", stem.trim_end());
    }
    trimmed.to_owned()
}

fn format_clean(value: f64) -> String {
    let rounded = (value * 1_000_000.0).round() / 1_000_000.0;
    if (rounded - rounded.round()).abs() < 1e-9 {
        format!("{}", rounded.round() as i64)
    } else {
        format!("{rounded}")
    }
}
