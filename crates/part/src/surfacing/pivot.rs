// SPDX-License-Identifier: GPL-2.0-only
//! Object pivot metadata for surfacing transforms built on ADR-0044 (`BrepBodyModel`).

use crate::vec3;
use serde::{Deserialize, Serialize};

/// Local pivot origin and right-handed local axes for surfacing transforms.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct ObjectPivot {
    pub origin: [f64; 3],
    pub x_axis: [f64; 3],
    pub y_axis: [f64; 3],
    pub z_axis: [f64; 3],
}

impl Default for ObjectPivot {
    fn default() -> Self {
        Self {
            origin: [0.0, 0.0, 0.0],
            x_axis: [1.0, 0.0, 0.0],
            y_axis: [0.0, 1.0, 0.0],
            z_axis: [0.0, 0.0, 1.0],
        }
    }
}

impl ObjectPivot {
    /// Convert a world-space point into this pivot's local coordinates.
    pub fn world_to_local(&self, world: [f64; 3]) -> [f64; 3] {
        let delta = vec3::sub(world, self.origin);
        [
            vec3::dot(delta, self.x_axis),
            vec3::dot(delta, self.y_axis),
            vec3::dot(delta, self.z_axis),
        ]
    }

    /// Convert a local-space point into world coordinates.
    pub fn local_to_world(&self, local: [f64; 3]) -> [f64; 3] {
        let px = vec3::scale(self.x_axis, local[0]);
        let py = vec3::scale(self.y_axis, local[1]);
        let pz = vec3::scale(self.z_axis, local[2]);
        vec3::add(self.origin, vec3::add(vec3::add(px, py), pz))
    }
}
