// SPDX-License-Identifier: GPL-2.0-only
//! The work planes, work axes, and work points of a part as shapes that a window can draw (#4308).

use super::evaluated::EvaluatedPart;
use crate::{
    document::PartDocument, eval_source::PartEvalSnapshot,
    feature::work_geometry::WorkPlaneDisplaySettings, origin_visibility::OriginItem,
    sketch::SketchPlane,
};

/// Half the length of an axis in a part without bodies, in centimeters, as in Go #1851.
const EMPTY_PART_REACH: f64 = 5.0;
/// An axis goes past the model by this part of the model length along it.
const AXIS_MARGIN_RATIO: f64 = 0.35;
/// The shortest model length and margin of an axis, in centimeters.
const SHORTEST_AXIS_SPAN: f64 = 0.5;
const SHORTEST_AXIS_MARGIN: f64 = 0.3;

/// The reference of a datum, if the part shows it, and its shape: four corners for a plane, two
/// ends for an axis, or one point.
pub(super) type DatumShape = (String, bool, Vec<[f64; 3]>);

impl EvaluatedPart {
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

    pub(super) fn datum_shapes(&self, part: &PartDocument) -> Vec<DatumShape> {
        let snapshot = part.to_eval_snapshot();
        let datums = self.evaluation().datum_evaluation();
        let reach = self.model_corners(part);
        let mut shapes = origin_shapes(part, &snapshot, reach);
        let shown = |id| {
            let feature = snapshot.work_geometry.get(id);
            feature.is_ok_and(|feature| feature.is_visible())
        };
        for (id, frame) in datums.planes() {
            let feature = snapshot.work_geometry.get(id).ok();
            let settings = feature.map(|feature| feature.plane_display_settings().clone());
            let corners = plane_corners(&snapshot, frame, &settings.unwrap_or_default());
            shapes.extend(corners.map(|it| (format!("plane/{}", id.0), shown(id), it)));
        }
        for (id, line) in datums.axes() {
            let ends = axis_ends(line.origin(), line.direction(), reach);
            shapes.push((format!("axis/{}", id.0), shown(id), ends));
        }
        let points = datums.points();
        shapes.extend(points.map(|(id, at)| (format!("point/{}", id.0), shown(id), vec![at])));
        shapes
    }

    /// The box around the vertices of the shown bodies.
    fn model_corners(&self, part: &PartDocument) -> Option<[[f64; 3]; 2]> {
        // Without the vertices of a sick body the axes get their default length.
        let mut points = self.vertices(part).ok()?.into_iter();
        let first = points.next()?;
        Some(points.fold([first, first], |[low, high], point| {
            [
                std::array::from_fn(|i| low[i].min(point[i])),
                std::array::from_fn(|i| high[i].max(point[i])),
            ]
        }))
    }
}

fn origin_shapes(
    part: &PartDocument,
    snapshot: &PartEvalSnapshot,
    reach: Option<[[f64; 3]; 2]>,
) -> Vec<DatumShape> {
    let shown = |item| part.origin_visibility().is_visible(item);
    let plane = |item, name: &str, frame| {
        let corners = plane_corners(snapshot, frame, &WorkPlaneDisplaySettings::default())?;
        Some((format!("origin/plane/{name}"), shown(item), corners))
    };
    let axis = |item, name: &str, direction| {
        let ends = axis_ends([0.0; 3], direction, reach);
        Some((format!("origin/axis/{name}"), shown(item), ends))
    };
    let center = OriginItem::CenterPoint;
    let center = (
        "origin/point/center".to_owned(),
        shown(center),
        vec![[0.0; 3]],
    );
    [
        plane(OriginItem::YzPlane, "yz", SketchPlane::yz()),
        plane(OriginItem::XzPlane, "xz", SketchPlane::xz()),
        plane(OriginItem::XyPlane, "xy", SketchPlane::xy()),
        axis(OriginItem::XAxis, "x", [1.0, 0.0, 0.0]),
        axis(OriginItem::YAxis, "y", [0.0, 1.0, 0.0]),
        axis(OriginItem::ZAxis, "z", [0.0, 0.0, 1.0]),
        Some(center),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// The display rectangle, or `None` when its saved corners make no rectangle on the plane.
fn plane_corners(
    snapshot: &PartEvalSnapshot,
    frame: SketchPlane,
    settings: &WorkPlaneDisplaySettings,
) -> Option<Vec<[f64; 3]>> {
    let units = snapshot.parameters.units();
    let corners = settings.current_corners(Some(frame), units).ok()??;
    let on_plane = |corner: [f64; 3]| {
        let corner = corner.map(|value| value / units.working_scale());
        frame.to_sketch(corner).ok()
    };
    let ([x0, y0], [x1, y1]) = (on_plane(corners[0])?, on_plane(corners[1])?);
    if x0 == x1 || y0 == y1 {
        return None;
    }
    let ring = [[x0, y0], [x1, y0], [x1, y1], [x0, y1]];
    ring.into_iter().map(|at| frame.to_model(at).ok()).collect()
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
