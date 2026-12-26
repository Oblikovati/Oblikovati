// SPDX-License-Identifier: GPL-2.0-only
//! The bodies in the preview of the Appearance Editor, as distances from a point.

use oblikovati_command_core::PreviewScene;

pub(super) type Point = [f64; 3];

/// A unit of a body has the length of a usual texture sample.
pub(super) const UNIT: f64 = 304.8;
const FARTHEST: f64 = 12.0;
/// The distance of the camera from the middle of the body.
const FROM_BODY: f64 = 5.0;
const MOST_STEPS: usize = 96;
/// The distance at which a ray is on the body; it is much smaller than one pixel.
const TOUCH: f64 = 1.0e-3; // tol:approximation of the preview picture

pub(super) fn dot(a: Point, b: Point) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub(super) fn unit_length(it: Point) -> Point {
    let length = dot(it, it).sqrt();
    if length <= 0.0 {
        it
    } else {
        it.map(|part| part / length)
    }
}

pub(super) fn along(from: Point, direction: Point, length: f64) -> Point {
    std::array::from_fn(|axis| from[axis] + length * direction[axis])
}

fn length(it: Point) -> f64 {
    dot(it, it).sqrt()
}

/// The distance to a box around the origin.
fn block(at: Point, half: Point) -> f64 {
    let over: Point = std::array::from_fn(|axis| at[axis].abs() - half[axis]);
    let inside = over[0].max(over[1]).max(over[2]).min(0.0);
    length(over.map(|it| it.max(0.0))) + inside
}

/// The distance to the body; Y is up and the camera looks along -Z.
fn distance(scene: PreviewScene, at: Point) -> f64 {
    let [x, y, z] = at;
    match scene {
        PreviewScene::Sphere => length(at) - 1.0,
        PreviewScene::Cube => block(at, [0.72; 3]) - 0.02,
        PreviewScene::Cylinder => (x.hypot(z) - 0.62).max(y.abs() - 0.85),
        PreviewScene::Plane => block(at, [1.1, 0.02, 1.1]),
        PreviewScene::Walls => {
            let left = block([x + 1.0, y, z], [0.05, 1.0, 1.05]);
            let back = block([x, y, z + 1.0], [1.05, 1.0, 0.05]);
            left.min(back)
        }
        PreviewScene::GlassCurtainWall => block(at, [1.2, 1.2, 0.05]),
        PreviewScene::PoolOfLiquid => block([x, y + 0.3, z], [1.2, 0.05, 1.2]),
        PreviewScene::Torus => (x.hypot(z) - 0.72).hypot(y) - 0.28,
    }
}

/// The place where a view ray meets the body.
pub(super) fn meet(scene: PreviewScene, from: Point, direction: Point) -> Option<Point> {
    let mut gone = 0.0;
    for _ in 0..MOST_STEPS {
        let at = along(from, direction, gone);
        let left = distance(scene, at);
        if left < TOUCH {
            return Some(at);
        }
        gone += left;
        if gone > FARTHEST {
            break;
        }
    }
    None
}

/// The direction away from the body.
pub(super) fn normal(scene: PreviewScene, at: Point) -> Point {
    let step = 2.0 * TOUCH;
    unit_length(std::array::from_fn(|axis| {
        let mut ahead = at;
        let mut behind = at;
        ahead[axis] += step;
        behind[axis] -= step;
        distance(scene, ahead) - distance(scene, behind)
    }))
}

/// The start and the direction of the ray for a place in the picture from -1 to 1.
pub(super) fn view(scene: PreviewScene, [x, y]: [f64; 2]) -> (Point, Point) {
    // [turn around Y, height of the camera], in radians.
    let [turn, tilt] = match scene {
        PreviewScene::Sphere => [0.0, 0.0],
        PreviewScene::Cylinder => [0.0, 0.25],
        PreviewScene::GlassCurtainWall => [0.35, 0.1],
        PreviewScene::PoolOfLiquid | PreviewScene::Plane => [0.5, 0.6],
        PreviewScene::Torus => [0.3, 0.75],
        PreviewScene::Cube | PreviewScene::Walls => [0.65, 0.45],
    };
    let ((st, ct), (sh, ch)) = (f64::sin_cos(turn), f64::sin_cos(tilt));
    let back = [st * ch, sh, ct * ch];
    let right = [ct, 0.0, -st];
    let up = [-st * sh, ch, -ct * sh];
    let camera = back.map(|it| FROM_BODY * it);
    let toward = |axis: usize| 1.3 * (x * right[axis] + y * up[axis]) - camera[axis];
    (camera, unit_length(std::array::from_fn(toward)))
}

/// The place on the flat texture: the side of the body that looks at the viewer most.
pub(super) fn flat_place(at: Point, normal: Point) -> [f64; 3] {
    let [x, y, z] = at.map(|it| it * UNIT);
    let [nx, ny, nz] = normal.map(f64::abs);
    if ny >= nx && ny >= nz {
        [x, z, y]
    } else if nx > nz {
        [-z, -y, x]
    } else {
        [x, -y, z]
    }
}
