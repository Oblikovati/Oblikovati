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

/// A scale about one pivot, then the turn about the other pivot, and then the step of `placement`.
pub struct ObjectChange<'a> {
    pub placement: &'a ObjectPlacement,
    pub rotate_pivot: [f64; 3],
    pub scale_pivot: [f64; 3],
    /// Without a value the scale goes along the axes of the part.
    pub axes: Option<&'a ScaleAxes>,
}

impl<'a> ObjectChange<'a> {
    /// The pivots are that of the turn and that of the scale.
    ///
    /// # Example
    /// `let change = ObjectChange::new(&placement, [[0.0; 3]; 2], None);`
    pub fn new(
        placement: &'a ObjectPlacement,
        [rotate_pivot, scale_pivot]: [[f64; 3]; 2],
        axes: Option<&'a ScaleAxes>,
    ) -> Self {
        Self {
            placement,
            rotate_pivot,
            scale_pivot,
            axes,
        }
    }

    /// The object after the change.
    ///
    /// # Example
    /// `let bigger = ObjectChange::new(&placement, [[0.0; 3]; 2], None).apply(&body)?;`
    pub fn apply(&self, body: &BrepBodyModel) -> Result<BrepBodyModel, String> {
        let rest = ObjectPlacement {
            scale: [1.0; 3],
            ..self.placement.clone()
        };
        let rest = rest.about(self.rotate_pivot)?;
        let factors = self.placement.scale;
        if factors == [1.0; 3] {
            return rest.place(body);
        }
        let scale = SurfacingTransform::NonProportionalScale { factors };
        rest.place(&transform_brep_body(body, &self.frame(), scale)?)
    }

    /// The change as one place relative to the origin of the part. It has no other axes.
    ///
    /// # Example
    /// `let place = ObjectChange::new(&placement, [[0.0; 3]; 2], None).placed()?;`
    pub fn placed(&self) -> Result<ObjectPlacement, String> {
        let size = ObjectPlacement {
            scale: self.placement.scale,
            ..Default::default()
        };
        let rest = ObjectPlacement {
            scale: [1.0; 3],
            ..self.placement.clone()
        };
        let rest = rest.about(self.rotate_pivot)?;
        let translation = rest.place_point(size.about(self.scale_pivot)?.translation)?;
        Ok(ObjectPlacement {
            translation,
            scale: size.scale,
            ..rest
        })
    }

    fn frame(&self) -> ObjectPivot {
        let origin = self.scale_pivot;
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
