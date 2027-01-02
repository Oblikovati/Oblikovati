// SPDX-License-Identifier: GPL-2.0-only
//! The work planes, work axes, and work points of a part as shapes that a window can draw (#4308).

use super::{
    evaluated::{EvaluatedPart, eval_err},
    origin_shapes::origin_shapes,
};
use crate::{
    document::PartDocument,
    eval_source::PartEvalSnapshot,
    feature::{
        FeatureId, part::PartFeatureDefinition, ucs::ResolvedUcs,
        work_geometry::WorkPlaneDisplaySettings,
    },
    kernel::body_queries::attached_place::AttachedPlace,
    sketch::SketchPlane,
};
use oblikovati_foundation::DomainError;

/// The start of the reference of each part of a user coordinate system.
pub(super) const UCS_REFERENCE: &str = "ucs/";
/// Half the length of an axis in a part without bodies, in centimeters, as in Go #1851.
const EMPTY_PART_REACH: f64 = 5.0;
/// An axis goes past the model by this part of the model length along it.
const AXIS_MARGIN_RATIO: f64 = 0.35;
/// A plane that follows the model goes past it by this part of the longest side.
const PLANE_MARGIN_RATIO: f64 = 0.1;
/// The shortest model length and margin of an axis, in centimeters.
const SHORTEST_AXIS_SPAN: f64 = 0.5;
const SHORTEST_AXIS_MARGIN: f64 = 0.3;
/// The length of an axis of a user coordinate system, in centimeters.
const UCS_AXIS_LENGTH: f64 = 2.0;

/// The reference of a datum, if the part shows it, and its shape: four corners for a plane, two
/// ends for an axis, or one point.
pub(super) type DatumShape = (String, bool, Vec<[f64; 3]>);

impl EvaluatedPart {
    /// Read the evaluated orthonormal frame for a `Ucs` feature.
    ///
    /// # Example
    /// ```no_run
    /// fn frame(ev: &oblikovati_part::EvaluatedPart, id: oblikovati_foundation::DatumFeatureId) { let _ = ev.datum_ucs(id); }
    /// ```
    pub fn datum_ucs(&self, feature: FeatureId) -> Result<ResolvedUcs, DomainError> {
        self.evaluation()
            .datum_evaluation()
            .ucs(feature)
            .map_err(|e| eval_err("ucs", e))
    }

    /// Where the attached point `id` is on its curve or surface.
    ///
    /// Example: `let is_clamped = evaluated.attached_place(id).is_some_and(|it| it.is_out_of_range);`
    pub(crate) fn attached_place(&self, id: FeatureId) -> Option<AttachedPlace> {
        self.evaluation().attached_place(id)
    }

    /// The places of the visible points whose parameters are past the end of their curve or
    /// surface. The view shows them in the warning color (#4430).
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut part).unwrap();
    /// assert!(evaluated.points_out_of_range(&part).is_empty());
    /// ```
    pub fn points_out_of_range(&self, part: &PartDocument) -> Vec<[f64; 3]> {
        let snapshot = part.to_eval_snapshot();
        let ids = part
            .features()
            .features()
            .iter()
            .map(|feature| feature.id());
        let places = ids.filter_map(|id| Some((id, self.attached_place(id)?)));
        let clamped =
            places.filter(|(id, it)| it.is_out_of_range && datum_is_shown(&snapshot, *id));
        clamped.map(|(_, it)| it.position).collect()
    }

    /// The visible work planes (four corners), axes (two ends), and points (one position), each
    /// with the reference that a panel selector takes, for example `plane/4` or `origin/axis/z`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{OriginItem, PartDocument, PartEvaluationService};
    /// let mut part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// part.set_origin_visible(OriginItem::XyPlane, true);
    /// let evaluated = PartEvaluationService::new().evaluate(&mut part).unwrap();
    /// assert_eq!(evaluated.shown_datums(&part)[0].0, "origin/plane/xy");
    /// ```
    pub fn shown_datums(&self, part: &PartDocument) -> Vec<(String, Vec<[f64; 3]>)> {
        let all = self.datum_shapes(part).into_iter();
        all.filter_map(|(reference, visible, shape)| visible.then_some((reference, shape)))
            .collect()
    }

    /// Two opposite corners of the rectangle that the view shows for the plane `id`, in cm.
    pub(crate) fn plane_size(&self, part: &PartDocument, id: FeatureId) -> Option<[[f64; 3]; 2]> {
        let snapshot = part.to_eval_snapshot();
        let settings = plane_settings(&snapshot, id);
        let reach = settings.auto_resize().then(|| self.model_corners(part));
        let frame = self.datum_plane(id).ok()?;
        let ring = plane_corners(&snapshot, frame, &settings, reach.flatten())?;
        let scale = snapshot.parameters.units().working_scale();
        Some([ring[0], ring[2]].map(|corner| corner.map(|value| value * scale)))
    }

    pub(crate) fn datum_shapes(&self, part: &PartDocument) -> Vec<DatumShape> {
        let snapshot = part.to_eval_snapshot();
        let datums = self.evaluation().datum_evaluation();
        let reach = self.model_corners(part);
        let mut shapes = origin_shapes(part, &snapshot, reach);
        append_work_plane_shapes(&snapshot, &datums, reach, &mut shapes);
        append_work_axis_point_shapes(&snapshot, &datums, reach, &mut shapes);
        append_ucs_datum_shapes(&snapshot, &datums, &mut shapes);
        shapes
    }

    /// Axis-aligned box around the shown bodies via O(N) kernel bounding-box accumulation (#4410).
    fn model_corners(&self, part: &PartDocument) -> Option<[[f64; 3]; 2]> {
        let (scope, guid) = (self.scope(), self.document_guid());
        let shapes: Vec<_> = self
            .evaluation()
            .ordered_bodies()
            .filter(|body| self.is_shown(part, body))
            .filter_map(|body| body.native_shape(scope, guid).ok())
            .collect();
        crate::kernel::overlap::shapes_bounds(&shapes)
    }
}

fn ucs_is_visible(snapshot: &PartEvalSnapshot, id: FeatureId) -> bool {
    let feature = snapshot.work_geometry.get(id);
    feature.is_ok_and(|feature| match feature.definition() {
        PartFeatureDefinition::Ucs(ucs) => ucs.is_visible(),
        _ => false,
    })
}

/// The planes, the axes, and the center of a coordinate system. Its axes start at its origin, so
/// the picture shows their directions.
fn ucs_shapes(snapshot: &PartEvalSnapshot, ucs: ResolvedUcs) -> Vec<(&'static str, Vec<[f64; 3]>)> {
    let settings = WorkPlaneDisplaySettings::default();
    let plane = |name, frame: Result<SketchPlane, String>| {
        Some((name, plane_corners(snapshot, frame.ok()?, &settings, None)?))
    };
    let planes = [
        plane("plane/yz", ucs.yz_plane()),
        plane("plane/xz", ucs.xz_plane()),
        plane("plane/xy", ucs.xy_plane()),
    ];
    let axes = [
        ucs_axis(ucs.origin, "axis/x", ucs.x_dir),
        ucs_axis(ucs.origin, "axis/y", ucs.y_dir),
        ucs_axis(ucs.origin, "axis/z", ucs.z_dir),
        ("point/center", vec![ucs.origin]),
    ];
    planes.into_iter().flatten().chain(axes).collect()
}

fn ucs_axis(origin: [f64; 3], name: &'static str, dir: [f64; 3]) -> (&'static str, Vec<[f64; 3]>) {
    let end = std::array::from_fn(|i| origin[i] + dir[i] * UCS_AXIS_LENGTH);
    (name, vec![origin, end])
}

/// The display rectangle, or `None` when its saved corners make no rectangle on the plane.
fn plane_corners(
    snapshot: &PartEvalSnapshot,
    frame: SketchPlane,
    settings: &WorkPlaneDisplaySettings,
    model: Option<[[f64; 3]; 2]>,
) -> Option<Vec<[f64; 3]>> {
    let units = snapshot.parameters.units();
    if settings.auto_resize()
        && let Some(around) = model.and_then(|it| around_model(frame, it, units.working_scale()))
    {
        return ring(frame, around);
    }
    let corners = settings.current_corners(Some(frame), units).ok()??;
    let scale = units.working_scale();
    let on_plane = |corner: [f64; 3]| frame.to_sketch(corner.map(|value| value / scale)).ok();
    let ([x0, y0], [x1, y1]) = (on_plane(corners[0])?, on_plane(corners[1])?);
    let has_area = x0 != x1 && y0 != y1;
    has_area.then(|| ring(frame, [[x0, y0], [x1, y1]]))?
}

pub(super) fn ring(
    frame: SketchPlane,
    [[x0, y0], [x1, y1]]: [[f64; 2]; 2],
) -> Option<Vec<[f64; 3]>> {
    let ring = [[x0, y0], [x1, y0], [x1, y1], [x0, y1]];
    ring.into_iter().map(|at| frame.to_model(at).ok()).collect()
}

/// The rectangle on the plane that covers the box of the model, with a margin.
fn around_model(
    frame: SketchPlane,
    model: [[f64; 3]; 2],
    working_scale: f64,
) -> Option<[[f64; 2]; 2]> {
    let mut low = [f64::INFINITY; 2];
    let mut high = [f64::NEG_INFINITY; 2];
    for corner in 0..8 {
        let place = std::array::from_fn(|i| model[(corner >> i) & 1][i] / working_scale);
        let at = frame.to_sketch(place).ok()?;
        low = std::array::from_fn(|i| low[i].min(at[i]));
        high = std::array::from_fn(|i| high[i].max(at[i]));
    }
    let span = (high[0] - low[0]).max(high[1] - low[1]);
    let margin = (span * PLANE_MARGIN_RATIO).max(SHORTEST_AXIS_MARGIN / working_scale);
    Some([low.map(|it| it - margin), high.map(|it| it + margin)])
}

/// An axis has no ends; the shown part goes a little past the model.
fn axis_ends(origin: [f64; 3], direction: [f64; 3], model: Option<[[f64; 3]; 2]>) -> Vec<[f64; 3]> {
    let [start, end] = model.map_or([-EMPTY_PART_REACH, EMPTY_PART_REACH], |model| {
        let along = |corner: usize| -> f64 {
            let part = |i: usize| (model[(corner >> i) & 1][i] - origin[i]) * direction[i];
            (0..3).map(part).sum()
        };
        let low = (0..8).map(along).fold(f64::INFINITY, f64::min);
        let high = (0..8).map(along).fold(f64::NEG_INFINITY, f64::max);
        let span = (high - low).max(SHORTEST_AXIS_SPAN);
        let margin = (span * AXIS_MARGIN_RATIO).max(SHORTEST_AXIS_MARGIN);
        [low - margin, high + margin]
    });
    [start, end]
        .map(|at| std::array::from_fn(|i| origin[i] + direction[i] * at))
        .to_vec()
}

fn datum_is_shown(snapshot: &PartEvalSnapshot, id: FeatureId) -> bool {
    snapshot
        .work_geometry
        .get(id)
        .is_ok_and(|feature| feature.is_visible())
}

fn plane_settings(snapshot: &PartEvalSnapshot, id: FeatureId) -> WorkPlaneDisplaySettings {
    let feature = snapshot.work_geometry.get(id).ok();
    let settings = feature.map(|feature| feature.plane_display_settings().clone());
    settings.unwrap_or_default()
}

fn append_work_plane_shapes(
    snapshot: &PartEvalSnapshot,
    datums: &crate::feature::work_geometry::WorkGeometryEvaluation,
    reach: Option<[[f64; 3]; 2]>,
    shapes: &mut Vec<DatumShape>,
) {
    for (id, frame) in datums.planes() {
        let settings = plane_settings(snapshot, id);
        let corners = plane_corners(snapshot, frame, &settings, reach);
        let visible = datum_is_shown(snapshot, id);
        shapes.extend(corners.map(|it| (format!("plane/{}", id.0), visible, it)));
    }
}

/// The length of a vector, which has ends of its own (#4430).
fn vector_length(snapshot: &PartEvalSnapshot, id: FeatureId) -> Option<f64> {
    let feature = snapshot.work_geometry.get(id).ok()?;
    match feature.definition() {
        PartFeatureDefinition::WorkAxis(axis) => axis.length(&snapshot.parameters).ok()?,
        _ => None,
    }
}

fn vector_ends(line: crate::feature::work_axis::WorkAxisLine, length: f64) -> Vec<[f64; 3]> {
    let along = crate::vec3::scale(line.direction(), length);
    vec![line.origin(), crate::vec3::add(line.origin(), along)]
}

fn append_work_axis_point_shapes(
    snapshot: &PartEvalSnapshot,
    datums: &crate::feature::work_geometry::WorkGeometryEvaluation,
    reach: Option<[[f64; 3]; 2]>,
    shapes: &mut Vec<DatumShape>,
) {
    for (id, line) in datums.axes() {
        let ends = match vector_length(snapshot, id) {
            Some(length) => vector_ends(line, length),
            None => axis_ends(line.origin(), line.direction(), reach),
        };
        shapes.push((format!("axis/{}", id.0), datum_is_shown(snapshot, id), ends));
    }
    for (id, at) in datums.points() {
        let is_shown = datum_is_shown(snapshot, id);
        shapes.push((format!("point/{}", id.0), is_shown, vec![at]));
    }
}

fn append_ucs_datum_shapes(
    snapshot: &PartEvalSnapshot,
    datums: &crate::feature::work_geometry::WorkGeometryEvaluation,
    shapes: &mut Vec<DatumShape>,
) {
    for (id, frame) in datums.ucs_frames() {
        let is_shown = datum_is_shown(snapshot, id) && ucs_is_visible(snapshot, id);
        let parts = ucs_shapes(snapshot, frame).into_iter();
        shapes.extend(
            parts.map(|(part, it)| (format!("{UCS_REFERENCE}{}/{part}", id.0), is_shown, it)),
        );
    }
}
