// SPDX-License-Identifier: GPL-2.0-only
//! The curves of the model in a view: a projection, a section, break-outs, or slices.

use super::{Look, SheetPresenter, ViewCurves, boundary_window, hatch::hatch, shading::is_shaded};
use crate::{
    model::{
        DrawingBaseViewDefinition, DrawingBreakOutDepthMode, DrawingBreakOutSpec,
        DrawingSectionSpec, DrawingSliceSpec, SectionDepthMode,
    },
    projection::{SheetCurve, proj_err, style_includes_hidden},
    tolerances::MIN_SECTION_DEPTH_CM,
    view_frame::{SheetPlacement, ViewFrame, cross, dot, normalize},
};
use oblikovati_api::types::{DrawingViewStyle, WIREFRAME_VIEW_STYLE};
use oblikovati_foundation::{Defect, DomainError, PlanarCurve, PlanarWindow};
use oblikovati_part::{DrawingProjectionFrame, EvaluatedPart};

/// The two ends of a leg, as a position along the line and a height, and the ends that are open.
type CutLeg = ([[f64; 2]; 2], [bool; 2]);
/// The direction of the line in the model, its legs, and the depth, in model centimetres.
type SectionLine = ([f64; 3], Vec<CutLeg>, Option<f64>);
type Pocket = (PlanarWindow, Option<f64>);

/// One view on the model: its frame in model centimetres and its place on the sheet.
struct ModelView<'a> {
    view: &'a DrawingBaseViewDefinition,
    frame: ViewFrame,
    origin: [f64; 3],
    sheet: SheetPlacement,
    deflection: f64,
    style: DrawingViewStyle,
}

impl SheetPresenter<'_> {
    pub(super) fn model_curves(
        &self,
        view: &DrawingBaseViewDefinition,
        look: Look,
    ) -> Result<ViewCurves, DomainError> {
        let shown = self.model_view(view, look)?;
        let mut defects = not_shown(view);
        let line = self.optional_section_line(&shown, view, &mut defects)?;
        let slices = self.slice_borders(&shown, &mut defects)?;
        let mut curves = if slices.is_empty() {
            self.cut_curves(&shown, line.as_ref(), &mut defects)?
        } else {
            shown.slices(&slices)
        };
        curves.defects = defects;
        if is_shaded(look.style) {
            self.shade(view, shown.origin, &shown.frame, &mut curves)?;
        }
        Ok(curves)
    }

    fn optional_section_line(
        &self,
        shown: &ModelView<'_>,
        view: &DrawingBaseViewDefinition,
        defects: &mut Vec<Defect>,
    ) -> Result<Option<SectionLine>, DomainError> {
        view.section
            .as_ref()
            .map(|spec| self.section_line(shown, spec, defects))
            .transpose()
    }

    fn model_view<'v>(
        &self,
        view: &'v DrawingBaseViewDefinition,
        look: Look,
    ) -> Result<ModelView<'v>, DomainError> {
        Ok(ModelView {
            view,
            frame: frame_of(view)?,
            origin: view.model_center(EvaluatedPart::transformed_bounds_center(&self.instances)?),
            sheet: SheetPlacement::of_view(view),
            deflection: crate::DISPLAY_MESH.chord_error / (view.scale * look.magnification) / 10.0,
            style: look.style,
        })
    }

    /// The pockets of the break-outs. A break-out that has no pocket becomes a defect.
    fn pockets(
        &self,
        shown: &ModelView<'_>,
        defects: &mut Vec<Defect>,
    ) -> Result<Vec<Pocket>, DomainError> {
        let mut pockets = Vec::new();
        for spec in &shown.view.break_outs {
            let pocket = self.pocket(shown, spec)?;
            pockets.extend(pocket.map_err(|defect| defects.push(defect)).ok());
        }
        Ok(pockets)
    }

    /// The visible curves, the hidden curves, and the borders of the cuts.
    fn hidden_line_curves(
        &self,
        shown: &ModelView<'_>,
        section: Option<&SectionLine>,
        defects: &mut Vec<Defect>,
    ) -> Result<[Vec<PlanarCurve>; 3], DomainError> {
        let (parts, frame) = (&self.instances, shown.projection());
        let (tangent, deflection) = (shown.view.display_tangent_edges, shown.deflection);
        let pockets = self.pockets(shown, defects)?;
        if section.is_none() && pockets.is_empty() {
            let [visible, hidden] =
                EvaluatedPart::transformed_hlr_curves(parts, frame, tangent, deflection)?;
            return Ok([visible, hidden, Vec::new()]);
        }
        let curves =
            EvaluatedPart::cut_view_curves(parts, frame, section, &pockets, (tangent, deflection))?;
        Ok(curves)
    }

    fn cut_curves(
        &self,
        shown: &ModelView<'_>,
        section: Option<&SectionLine>,
        defects: &mut Vec<Defect>,
    ) -> Result<ViewCurves, DomainError> {
        let [visible, hidden, borders] = self.hidden_line_curves(shown, section, defects)?;
        if shows_only_the_cut(shown.view) {
            return Ok(shown.slices(&[borders]));
        }
        let counts = [visible.len(), hidden.len()];
        let mut curves = ViewCurves::new(shown.styled(&visible, &hidden)?, counts);
        curves.symbols = hatch(&shown.on_sheet(&borders));
        let outlines = shown.view.break_outs.iter().flat_map(|spec| {
            let window = boundary_window(&spec.boundary);
            window.scaled(1.0, super::center(shown.view)).outline()
        });
        curves.symbols.extend(outlines);
        Ok(curves)
    }

    /// The cutting line is on the parent view, thus the scale of the parent gives its place.
    fn section_line(
        &self,
        shown: &ModelView<'_>,
        spec: &DrawingSectionSpec,
        defects: &mut Vec<Defect>,
    ) -> Result<SectionLine, DomainError> {
        let parent = self.parent_of(shown.view)?;
        let placed = placed_section_legs(shown.view, spec, 1.0 / (parent.scale * 10.0), defects);
        let along = frame_of(parent)?.direction(spec.line_direction());
        Ok((along, placed, section_depth_cm(spec)))
    }

    fn pocket(
        &self,
        shown: &ModelView<'_>,
        spec: &DrawingBreakOutSpec,
    ) -> Result<Result<Pocket, Defect>, DomainError> {
        let outline = boundary_window(&spec.boundary);
        let window = shown.sheet.window_point_at_center_offset(outline);
        match spec.depth_mode {
            DrawingBreakOutDepthMode::ThroughPart => Ok(Ok((window, None))),
            DrawingBreakOutDepthMode::FromPoint => {
                let start = spec.depth_point_mm.unwrap_or(middle(outline));
                self.pocket_from_point(shown, spec, window, start)
            }
            DrawingBreakOutDepthMode::ToSketch | DrawingBreakOutDepthMode::ToHole => {
                let h = self.depth_in_other_view(shown, spec)?;
                Ok(h.map(|v| (window, Some(v)))
                    .ok_or_else(|| missing_depth(shown.view, spec)))
            }
        }
    }

    fn pocket_from_point(
        &self,
        shown: &ModelView<'_>,
        spec: &DrawingBreakOutSpec,
        window: PlanarWindow,
        start: [f64; 2],
    ) -> Result<Result<Pocket, Defect>, DomainError> {
        let at = shown.sheet.point_at_center_offset(start);
        let front = EvaluatedPart::front_height(&self.instances, shown.projection(), at)?;
        let depth = front.map(|h| (window, Some(h - spec.depth_mm / 10.0)));
        Ok(depth.ok_or_else(|| missing_depth_point(shown.view, spec, start)))
    }

    /// A related view shows the hole or the sketch at the depth. Its middle is the middle of the
    /// model too, thus the direction to the point gives the height in this view.
    fn depth_in_other_view(
        &self,
        shown: &ModelView<'_>,
        spec: &DrawingBreakOutSpec,
    ) -> Result<Option<f64>, DomainError> {
        let Some(source) = spec.depth_view.as_deref().and_then(|n| self.view_named(n)) else {
            return Ok(None);
        };
        let Some(point) = depth_point_in_view(source, spec) else {
            return Ok(None);
        };
        let at = SheetPlacement::of_view(source).point_at_center_offset(point);
        let to_point = frame_of(source)?.direction(at);
        Ok(Some(dot(to_point, shown.frame.toward_viewer)))
    }

    /// A slice line beside the model changes nothing on the sheet, and the view reports it.
    fn slice_borders(
        &self,
        shown: &ModelView<'_>,
        defects: &mut Vec<Defect>,
    ) -> Result<Vec<Vec<PlanarCurve>>, DomainError> {
        let mut slices = Vec::new();
        for spec in &shown.view.slices {
            let plane = self.slice_plane(shown, spec)?;
            let (frame, deflection) = (shown.projection(), shown.deflection);
            let borders = EvaluatedPart::slice_curves(&self.instances, frame, plane, deflection)?;
            if borders.is_empty() {
                defects.push(missed_slice(shown.view, spec));
            } else {
                slices.push(borders);
            }
        }
        Ok(slices)
    }

    /// The plane contains the slice line and the view direction of the related view.
    fn slice_plane(
        &self,
        shown: &ModelView<'_>,
        spec: &DrawingSliceSpec,
    ) -> Result<DrawingProjectionFrame, DomainError> {
        let source = self.view_named(&spec.source_view).ok_or_else(|| {
            let expected = format!("the view of slice {:?} on the sheet", spec.name);
            proj_err("slice", format!("{expected}, got {:?}", spec.source_view))
        })?;
        build_slice_plane(shown, source, spec.slice_line_mm)
    }
}

fn build_slice_plane(
    shown: &ModelView<'_>,
    source: &DrawingBaseViewDefinition,
    slice_line_mm: [[f64; 2]; 2],
) -> Result<DrawingProjectionFrame, DomainError> {
    let frame = frame_of(source)?;
    let sheet = SheetPlacement::of_view(source);
    let [start, end] = slice_line_mm.map(|p| sheet.point_at_center_offset(p));
    let along = normalize(frame.direction([end[0] - start[0], end[1] - start[1]]));
    let normal = cross(along, frame.toward_viewer);
    let from_center = frame.direction(start);
    let side = slice_plane_side(normal, shown.frame.toward_viewer);
    Ok(DrawingProjectionFrame {
        origin: std::array::from_fn(|k| shown.origin[k] + from_center[k]),
        normal: normal.map(|v| side * v),
        x_direction: along,
    })
}

fn slice_plane_side(normal: [f64; 3], toward_viewer: [f64; 3]) -> f64 {
    if dot(normal, toward_viewer) < 0.0 {
        -1.0
    } else {
        1.0
    }
}

fn placed_section_legs(
    view: &DrawingBaseViewDefinition,
    spec: &DrawingSectionSpec,
    to_model: f64,
    defects: &mut Vec<Defect>,
) -> Vec<([[f64; 2]; 2], [bool; 2])> {
    let legs = match spec.legs(view.section_type.as_deref()) {
        Ok(legs) => legs,
        Err(cause) => {
            defects.push(unsupported_line(view, cause));
            vec![spec.first_leg()]
        }
    };
    let map_end = |[p, o]: [f64; 2]| [p * to_model, -o * to_model];
    legs.into_iter()
        .map(|l| (l.ends_mm.map(map_end), l.open))
        .collect()
}

fn section_depth_cm(spec: &DrawingSectionSpec) -> Option<f64> {
    match spec.depth_mode {
        SectionDepthMode::Full => None,
        SectionDepthMode::Distance => {
            Some((spec.depth_distance_mm / 10.0).max(MIN_SECTION_DEPTH_CM))
        }
    }
}

fn missing_depth_point(
    view: &DrawingBaseViewDefinition,
    spec: &DrawingBreakOutSpec,
    start: [f64; 2],
) -> Defect {
    Defect::new(
        "drawing.breakOut.depthPoint",
        format!("{}/{}", view.name, spec.name),
        format!("{start:?}"),
        "a depth point on the model",
    )
}

fn depth_point_in_view(
    source: &DrawingBaseViewDefinition,
    spec: &DrawingBreakOutSpec,
) -> Option<[f64; 2]> {
    match spec.depth_sketch.as_deref() {
        Some(name) => source
            .sketches
            .iter()
            .find(|it| it.name == name)?
            .first_middle(),
        None => spec.depth_point_mm,
    }
}

impl ModelView<'_> {
    fn projection(&self) -> DrawingProjectionFrame {
        projection_of(self.frame, self.origin)
    }

    fn on_sheet(&self, curves: &[PlanarCurve]) -> Vec<PlanarCurve> {
        let place = |curve: &PlanarCurve| curve.map_similar(|point| self.sheet.place(point));
        curves.iter().map(place).collect()
    }

    fn styled(
        &self,
        visible: &[PlanarCurve],
        hidden: &[PlanarCurve],
    ) -> Result<Vec<SheetCurve>, DomainError> {
        let style = self.style;
        let placed = |curves: &[PlanarCurve], hidden: bool| {
            let curves = self.on_sheet(curves).into_iter();
            curves.map(move |curve| SheetCurve { curve, hidden })
        };
        let mut curves: Vec<_> = placed(visible, false).collect();
        if style_includes_hidden(style)? {
            curves.extend(placed(hidden, style != WIREFRAME_VIEW_STYLE));
        }
        Ok(curves)
    }

    fn slices(&self, slices: &[Vec<PlanarCurve>]) -> ViewCurves {
        let count = slices.iter().map(Vec::len).sum();
        let mut shown = ViewCurves::new(Vec::new(), [count, 0]);
        for borders in slices {
            let borders = self.on_sheet(borders);
            shown.symbols.extend(hatch(&borders));
            let visible = |curve| SheetCurve {
                curve,
                hidden: false,
            };
            shown.curves.extend(borders.into_iter().map(visible));
        }
        shown
    }
}

pub(super) fn projection_of(frame: ViewFrame, origin: [f64; 3]) -> DrawingProjectionFrame {
    DrawingProjectionFrame {
        origin,
        normal: frame.toward_viewer,
        x_direction: frame.right,
    }
}

pub(super) fn frame_of(view: &DrawingBaseViewDefinition) -> Result<ViewFrame, DomainError> {
    ViewFrame::of_view(view).map_err(|cause| proj_err("orientation", cause))
}

fn shows_only_the_cut(view: &DrawingBaseViewDefinition) -> bool {
    let is_slice = |spec: &DrawingSectionSpec| spec.include_slice && spec.slice_whole_part;
    view.section.as_ref().is_some_and(is_slice)
}

fn middle(window: PlanarWindow) -> [f64; 2] {
    match window {
        PlanarWindow::Rectangle { min, max } => [0, 1].map(|k| 0.5 * (min[k] + max[k])),
        PlanarWindow::Disc { center, .. } => center,
    }
}

/// What the drawing asks for and the view cannot show. The view shows the rest.
fn not_shown(view: &DrawingBaseViewDefinition) -> Vec<Defect> {
    let limited = view.break_outs.iter();
    let limited = limited.filter_map(|spec| Some((&spec.name, spec.target_part.as_deref()?)));
    let refused = limited.map(|(name, part)| {
        Defect::new(
            "drawing.breakOut.targetPart",
            format!("{}/{name}", view.name),
            part,
            "no target part; the break-out cuts all the parts of the view",
        )
    });
    refused.collect()
}

fn unsupported_line(view: &DrawingBaseViewDefinition, cause: String) -> Defect {
    Defect::new(
        "drawing.section.line",
        view.name.as_str(),
        cause,
        "a full or a half section with a line that does not turn back; the view shows its first leg",
    )
}

fn missed_slice(view: &DrawingBaseViewDefinition, spec: &DrawingSliceSpec) -> Defect {
    Defect::new(
        "drawing.slice.line",
        format!("{}/{}", view.name, spec.name),
        format!("{:?}", spec.slice_line_mm),
        format!(
            "a slice line that crosses the model in {:?}",
            spec.source_view
        ),
    )
}

fn missing_depth(view: &DrawingBaseViewDefinition, spec: &DrawingBreakOutSpec) -> Defect {
    Defect::new(
        "drawing.breakOut.depthMode",
        format!("{}/{}", view.name, spec.name),
        spec.depth_mode.label(),
        "a hole or a sketch in a related view of the sheet",
    )
}
