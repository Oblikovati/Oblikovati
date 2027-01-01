// SPDX-License-Identifier: GPL-2.0-only
//! The change of the size of an object about a pivot, along the axes of the part or of a plane
//! (#4405).
use super::{
    ObjectPivot,
    object_placement::ObjectPlacement,
    transform::{SurfacingTransform, transform_brep_body},
};
use crate::{feature::non_parametric_base::BrepBodyModel, vec3};
use serde::{Deserialize, Serialize};

/// The axes of a construction plane. The object keeps its own copy, thus it does not change when
/// the plane moves or when another plane becomes active.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ScaleAxes {
    /// The reference of the plane, such as `plane/4`.
    pub plane: String,
    pub x_axis: [f64; 3],
    pub y_axis: [f64; 3],
}

/// A scale about `pivot`, and then the turn and the step of `placement`.
pub struct ObjectChange<'a> {
    pub placement: &'a ObjectPlacement,
    pub pivot: [f64; 3],
    /// Without a value the scale goes along the axes of the part.
    pub axes: Option<&'a ScaleAxes>,
}

impl<'a> ObjectChange<'a> {
    /// # Example
    /// `let change = ObjectChange::new(&placement, [0.0; 3], None);`
    pub fn new(
        placement: &'a ObjectPlacement,
        pivot: [f64; 3],
        axes: Option<&'a ScaleAxes>,
    ) -> Self {
        Self {
            placement,
            pivot,
            axes,
        }
    }

    /// The object after the change.
    ///
    /// # Example
    /// `let bigger = ObjectChange { placement: &placement, pivot: [0.0; 3], axes: None }.apply(&body)?;`
    pub fn apply(&self, body: &BrepBodyModel) -> Result<BrepBodyModel, String> {
        let rest = ObjectPlacement {
            scale: [1.0; 3],
            ..self.placement.clone()
        };
        let rest = rest.about(self.pivot)?;
        let factors = self.placement.scale;
        if factors == [1.0; 3] {
            return rest.place(body);
        }
        let scale = SurfacingTransform::NonProportionalScale { factors };
        rest.place(&transform_brep_body(body, &self.frame(), scale)?)
    }

    fn frame(&self) -> ObjectPivot {
        let origin = self.pivot;
        let Some(axes) = self.axes else {
            return ObjectPivot {
                origin,
                ..ObjectPivot::default()
            };
        };
        ObjectPivot {
            origin,
            x_axis: axes.x_axis,
            y_axis: axes.y_axis,
            z_axis: vec3::cross(axes.x_axis, axes.y_axis),
        }
    }
}
