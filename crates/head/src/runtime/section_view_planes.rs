// SPDX-License-Identifier: GPL-2.0-only
//! The planes of a Section View while the user moves, turns and flips them.

use oblikovati_foundation::Vec3;
use oblikovati_gui::{GuiOriginPlaneKind, GuiSectionManipulationMode, GuiSectionViewSession};

const RING_STEPS: usize = 48;

/// A plane that the user picked, with the changes from the toolbar. The side of `normal` is not
/// shown.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct SectionPlaneDraft {
    pub(super) origin: [f64; 3],
    pub(super) normal: [f64; 3],
    pub(super) u_axis: [f64; 3],
    pub(super) offset_mm: f64,
    pub(super) angle_deg: f64,
    pub(super) flipped: bool,
    pub(super) manipulation: GuiSectionManipulationMode,
}

impl Default for SectionPlaneDraft {
    fn default() -> Self {
        Self::on_axes([[0.0; 3], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]])
    }
}

impl SectionPlaneDraft {
    /// A plane without changes; the axes are its origin, its normal, and a direction in it.
    pub(super) fn on_axes([origin, normal, u_axis]: [[f64; 3]; 3]) -> Self {
        Self {
            origin,
            normal,
            u_axis,
            offset_mm: 0.0,
            angle_deg: 0.0,
            flipped: false,
            manipulation: GuiSectionManipulationMode::Move,
        }
    }

    /// The origin plane that the user picked in the browser.
    pub(super) fn on_origin_plane(kind: GuiOriginPlaneKind) -> Self {
        let (normal, u_axis) = match kind {
            GuiOriginPlaneKind::Yz => ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
            GuiOriginPlaneKind::Xz => ([0.0, 1.0, 0.0], [1.0, 0.0, 0.0]),
            GuiOriginPlaneKind::Xy => ([0.0, 0.0, 1.0], [1.0, 0.0, 0.0]),
        };
        Self::on_axes([[0.0; 3], normal, u_axis])
    }

    /// The origin, the normal, and the direction in the plane after the changes. A larger offset
    /// removes more of the model. Flip changes the side only, thus the plane stays at its place.
    pub(super) fn to_transformed_axes(self) -> [[f64; 3]; 3] {
        let (normal, u_axis) = self.turned();
        let depth_cm = self.offset_mm / 10.0;
        let origin = std::array::from_fn(|i| self.origin[i] - normal[i] * depth_cm);
        let side = if self.flipped { -1.0 } else { 1.0 };
        [origin, normal.map(|cell| cell * side), u_axis]
    }

    fn turned(self) -> ([f64; 3], [f64; 3]) {
        if self.angle_deg == 0.0 {
            return (self.normal, self.u_axis);
        }
        let axis = self.turn_axis();
        let angle = self.angle_deg.to_radians();
        let turn = |direction| unit(rodrigues3(direction, axis, angle));
        (turn(self.normal), turn(self.u_axis))
    }

    fn turn_axis(self) -> [f64; 3] {
        unit(Vec3::cross(self.normal, self.u_axis))
    }

    /// The corners of the picture of the plane, around the point of the plane near `center`.
    pub(super) fn outline(self, center: [f64; 3], half: f64) -> [[f64; 3]; 4] {
        let [origin, normal, u_axis] = self.to_transformed_axes();
        let v_axis = unit(Vec3::cross(normal, u_axis));
        let away = Vec3::dot(Vec3::sub(center, origin), normal);
        let corner = |u: f64, v: f64| {
            let at = |i: usize| center[i] - normal[i] * away + u_axis[i] * u + v_axis[i] * v;
            std::array::from_fn(at)
        };
        [(-half, -half), (half, -half), (half, half), (-half, half)].map(|(u, v)| corner(u, v))
    }

    /// The circle around the axis on which Rotate turns the plane.
    pub(super) fn turn_ring(self, radius: f64) -> Vec<[f64; 3]> {
        let [origin, ..] = self.to_transformed_axes();
        let step = std::f64::consts::TAU / RING_STEPS as f64;
        let point = |index: usize| {
            let (sin, cos) = (index as f64 * step).sin_cos();
            let at = |i: usize| origin[i] + radius * (cos * self.normal[i] + sin * self.u_axis[i]);
            std::array::from_fn(at)
        };
        (0..RING_STEPS).map(point).collect()
    }

    pub(super) fn save_session(&mut self, session: &GuiSectionViewSession) {
        self.offset_mm = session.offset_mm;
        self.angle_deg = session.angle_deg;
        self.flipped = session.flipped;
        self.manipulation = session.manipulation;
    }

    pub(super) fn load_into_session(&self, session: &mut GuiSectionViewSession) {
        session.offset_mm = self.offset_mm;
        session.angle_deg = self.angle_deg;
        session.flipped = self.flipped;
        session.manipulation = self.manipulation;
    }
}

pub(super) fn default_plane_pair() -> [SectionPlaneDraft; 2] {
    let second = SectionPlaneDraft::on_origin_plane(GuiOriginPlaneKind::Yz);
    [SectionPlaneDraft::default(), second]
}

fn unit(v: [f64; 3]) -> [f64; 3] {
    let length = Vec3::norm(v);
    v.map(|cell| cell / length)
}

fn rodrigues3(v: [f64; 3], axis: [f64; 3], rad: f64) -> [f64; 3] {
    let (sin, cos) = rad.sin_cos();
    let across = Vec3::cross(axis, v);
    let along = Vec3::dot(axis, v) * (1.0 - cos);
    std::array::from_fn(|i| v[i] * cos + across[i] * sin + axis[i] * along)
}

#[cfg(test)]
#[path = "section_view_planes_tests.rs"]
mod tests;
