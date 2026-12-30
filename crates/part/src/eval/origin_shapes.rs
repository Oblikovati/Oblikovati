// SPDX-License-Identifier: GPL-2.0-only
//! The origin planes, axes, and center point of a part as shapes, with the size that the window
//! draws. A click used a constant size before, thus it missed a plane around a large model (#4432).
use super::datum_shapes::{DatumShape, ring};
use crate::{
    document::PartDocument, eval_source::PartEvalSnapshot, origin_visibility::OriginItem,
    sketch::SketchPlane,
};

/// Half the size of an origin item that does not follow a model, in centimeters.
const ORIGIN_REACH: f64 = 6.0;
/// An origin item goes past the model by this factor, thus its border stays visible.
const REACH_PAST_MODEL: f64 = 1.1;

impl PartDocument {
    /// Half the size of an origin plane or an origin axis, in centimeters. With `model`, the
    /// lowest and the highest corner of the shown bodies, the item covers the model on each side
    /// of the origin.
    ///
    /// # Example
    /// ```
    /// use oblikovati_part::PartDocument;
    /// let model = [[0.0; 3], [20.0, 1.0, 1.0]];
    /// assert!(PartDocument::origin_item_reach(Some(model)) > 20.0);
    /// assert!(PartDocument::origin_item_reach(None) < 20.0);
    /// ```
    pub fn origin_item_reach(model: Option<[[f64; 3]; 2]>) -> f64 {
        let coordinates = model.iter().flatten().flatten();
        let farthest = coordinates.fold(0.0, |far: f64, value| far.max(value.abs()));
        (farthest * REACH_PAST_MODEL).max(ORIGIN_REACH)
    }

    /// The size that `item` has around `model`: an item with a constant size ignores the model.
    fn shown_reach(&self, item: OriginItem, model: Option<[[f64; 3]; 2]>) -> f64 {
        let follows = !self.origin_fixed_sizes().contains(&item);
        Self::origin_item_reach(model.filter(|_| follows))
    }
}

pub(super) fn origin_shapes(
    part: &PartDocument,
    snapshot: &PartEvalSnapshot,
    model: Option<[[f64; 3]; 2]>,
) -> Vec<DatumShape> {
    let visible = |item| part.origin_visibility().is_visible(item);
    let scale = snapshot.parameters.units().working_scale();
    let planes = PLANES.into_iter().filter_map(|(item, name, frame)| {
        let half = part.shown_reach(item, model) / scale;
        let corners = ring(frame(), [[-half; 2], [half; 2]])?;
        Some((format!("origin/plane/{name}"), visible(item), corners))
    });
    let center = visible(OriginItem::CenterPoint);
    let center = ("origin/point/center".to_owned(), center, vec![[0.0; 3]]);
    let axes = axis_shapes(part, model);
    planes.chain(axes).chain([center]).collect()
}

fn axis_shapes(part: &PartDocument, model: Option<[[f64; 3]; 2]>) -> [DatumShape; 3] {
    AXES.map(|(item, name, direction)| {
        let half = part.shown_reach(item, model);
        let ends = [-half, half].map(|at| direction.map(|cell| cell * at));
        let visible = part.origin_visibility().is_visible(item);
        (format!("origin/axis/{name}"), visible, ends.to_vec())
    })
}

type OriginPlane = (OriginItem, &'static str, fn() -> SketchPlane);

const PLANES: [OriginPlane; 3] = [
    (OriginItem::YzPlane, "yz", SketchPlane::yz),
    (OriginItem::XzPlane, "xz", SketchPlane::xz),
    (OriginItem::XyPlane, "xy", SketchPlane::xy),
];
const AXES: [(OriginItem, &str, [f64; 3]); 3] = [
    (OriginItem::XAxis, "x", [1.0, 0.0, 0.0]),
    (OriginItem::YAxis, "y", [0.0, 1.0, 0.0]),
    (OriginItem::ZAxis, "z", [0.0, 0.0, 1.0]),
];
