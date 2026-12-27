// SPDX-License-Identifier: GPL-2.0-only
//! Clicks on the corners of the two solids of the joint fixtures (#4378).

use super::super::component_copy_view::click_place;
use crate::{
    steps::{
        assembly::helpers::{list_occurrences, wait_for_widget},
        camera_view::Space,
    },
    world::BddWorld,
};
use oblikovati_api::{types::Point, wire::SetCameraArgs};

/// The size of `extrusion-rect-8mm.opd` in cm; one corner is at the origin of the part.
const SIZE: Space = [4.0, 3.0, 0.8];
/// A click is this far (cm) from the corner, on the face that the scenario names.
const BESIDE: f64 = 0.05;
/// The height (cm) of the view around the corner.
const VIEW_HEIGHT: f64 = 16.0;
/// A slanted direction does not go along an edge of a solid.
const SLANT: Space = [1.0, 1.3, 0.9];

/// A corner of the top face or of the bottom face, in cm in the part.
pub(super) type Corner = Space;

pub(super) const TOP_FIRST: Corner = [0.0, 0.0, SIZE[2]];
pub(super) const TOP_FAR: Corner = [SIZE[0], 0.0, SIZE[2]];
pub(super) const BOTTOM_FIRST: Corner = [0.0, 0.0, 0.0];

/// Look at the corner of an occurrence from the side of its face, and click beside it.
pub(super) fn click_corner(world: &mut BddWorld, occurrence: usize, corner: Corner) {
    let poses = poses(world);
    let sight = free_sight(&poses, occurrence, corner).unwrap_or_else(|| {
        panic!("corner {corner:?} of occurrence {occurrence}: expected its face to be visible, poses {poses:?}")
    });
    click_from(world, poses[occurrence].place(beside(corner)), sight);
}

/// Click a corner of the grounded first occurrence as the first origin, and confirm that it moves.
pub(super) fn click_grounded_corner(world: &mut BddWorld, corner: Corner) {
    click_corner(world, 0, corner);
    let _ = wait_for_widget(world, "Joint Confirmation");
    super::fast_click(world, "Yes");
}

/// Click the first corner of the top or of the bottom face that no solid hides.
pub(super) fn click_visible_corner(world: &mut BddWorld, occurrence: usize) {
    let poses = poses(world);
    let mut sights = corners().filter_map(|corner| {
        let sight = free_sight(&poses, occurrence, corner)?;
        Some((corner, sight))
    });
    let (corner, sight) = sights
        .next()
        .unwrap_or_else(|| panic!("occurrence {occurrence}: expected a visible corner"));
    click_from(world, poses[occurrence].place(beside(corner)), sight);
}

/// The far corners are first, thus the clicked corner is not the one at the origin of the part.
fn corners() -> impl Iterator<Item = Corner> {
    (0..8_usize).rev().map(|index| {
        std::array::from_fn(|axis| match (index >> axis) & 1 {
            0 => 0.0,
            _ => SIZE[axis],
        })
    })
}

fn click_from(world: &mut BddWorld, at: Space, toward_eye: Space) {
    let client = world.client().expect("wire client");
    let camera = client.view().camera().expect("view.getCamera");
    let distance = VIEW_HEIGHT * 0.5 / (camera.fov * 0.5).tan();
    let length = toward_eye
        .iter()
        .map(|part| part * part)
        .sum::<f64>()
        .sqrt();
    let point = |[x, y, z]: Space| Point { x, y, z };
    let args = SetCameraArgs {
        eye: point(std::array::from_fn(|i| {
            at[i] + toward_eye[i] / length * distance
        })),
        target: point(at),
        up: camera.up,
        fov: camera.fov,
        projection: camera.projection,
        ..Default::default()
    };
    client.view().set_camera(&args).expect("view.setCamera");
    super::invalidate_a11y_cache();
    click_place(world, at);
}

/// The place of one solid: the rows of its rotation, and its translation.
#[derive(Debug)]
pub(super) struct Pose {
    pub(super) turn: [Space; 3],
    pub(super) shift: Space,
}

impl Pose {
    fn place(&self, local: Space) -> Space {
        std::array::from_fn(|row| {
            let turned = (0..3).map(|column| self.turn[row][column] * local[column]);
            turned.sum::<f64>() + self.shift[row]
        })
    }

    fn local_direction(&self, along: Space) -> Space {
        std::array::from_fn(|column| (0..3).map(|row| self.turn[row][column] * along[row]).sum())
    }

    fn local_point(&self, at: Space) -> Space {
        self.local_direction(std::array::from_fn(|axis| at[axis] - self.shift[axis]))
    }

    /// The ray goes through the box of this solid.
    fn hides(&self, from: Space, along: Space) -> bool {
        let (from, along) = (self.local_point(from), self.local_direction(along));
        let (mut enter, mut leave) = (0.0_f64, f64::INFINITY);
        for axis in 0..3 {
            // SLANT gives each direction a part along each axis of a solid that has right angles.
            let ends = [0.0, SIZE[axis]].map(|side| (side - from[axis]) / along[axis]);
            enter = enter.max(ends[0].min(ends[1]));
            leave = leave.min(ends[0].max(ends[1]));
        }
        enter < leave
    }
}

fn poses(world: &BddWorld) -> Vec<Pose> {
    let occurrences = list_occurrences(world).into_iter();
    occurrences
        .map(|occurrence| {
            let cells = occurrence.transform.cells;
            Pose {
                turn: [0, 1, 2].map(|row| [0, 1, 2].map(|column| cells[row * 4 + column])),
                shift: [3, 7, 11].map(|cell| cells[cell]),
            }
        })
        .collect()
}

/// The point of the face beside its corner.
fn beside(corner: Corner) -> Space {
    let inward = |axis: usize| match corner[axis] > 0.0 {
        true => corner[axis] - BESIDE,
        false => BESIDE,
    };
    [inward(0), inward(1), corner[2]]
}

/// A direction to an eye that sees the face beside the corner; no other solid is between them.
pub(super) fn free_sight(poses: &[Pose], occurrence: usize, corner: Corner) -> Option<Space> {
    let own = &poses[occurrence];
    let at = own.place(beside(corner));
    let is_top = corner[2] > 0.0;
    // A view from above is first, because the user has one.
    let mut directions = (0..8_usize).map(|index| {
        std::array::from_fn(|axis| match (index >> axis) & 1 {
            0 if axis == 2 => SLANT[axis],
            0 => -SLANT[axis],
            _ if axis == 2 => -SLANT[axis],
            _ => SLANT[axis],
        })
    });
    directions.find(|along: &Space| {
        let sees_face = (own.local_direction(*along)[2] > 0.0) == is_top;
        let mut others = poses.iter().enumerate();
        sees_face && others.all(|(index, pose)| index == occurrence || !pose.hides(at, *along))
    })
}
