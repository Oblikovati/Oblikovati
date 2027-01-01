// SPDX-License-Identifier: GPL-2.0-only
//! Steps of the Display menu: Draw Precision (#4405).

use crate::{
    steps::{
        advanced_surfacing::{
            audit::{
                drawn_panels::{look_down_at, pixel_of},
                notes::{recall, remember},
            },
            geometry_probe::{Point3, edge_samples, gaps, largest},
            shared::add_named_feature,
            tool_windows::fill_tool,
        },
        drawing::frame_probe::pictures_at,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;

const BALL: &str = "CurvedSrf";
/// The ball fills most of the height of the view, thus a facet is some pixels from the exact circle.
const RADIUS_CM: f64 = 9.0;
const PRECISION: &str = "Draw Precision";
/// Smallest difference in one colour channel between the ball and the background.
const CONTRAST: f64 = 12.0;
/// The ring where the light is compared, as a part of the half side of the picture.
const RING: f64 = 0.93;
/// The steps of the pixels make the radius of an exact circle different by this number of pixels.
const PIXEL_STEPS: f64 = 1.75;

/// What the picture of the ball shows.
#[derive(Clone, Copy, Debug)]
struct BallLook {
    /// The difference in pixels between the largest and the smallest radius of the outline.
    spread: f64,
    /// The waves that the facets make in the light.
    waves: f64,
}

/// A square picture with the centre of the ball in its middle.
struct BallPicture {
    colours: Vec<[u8; 3]>,
    side: usize,
}

impl BallPicture {
    fn take(world: &mut BddWorld) -> Self {
        look_down_at(world, [0.0; 3]);
        world.settle_input();
        let [x, y] = pixel_of(world, [0.0; 3]);
        let reach = pixel_of(world, [RADIUS_CM, 0.0, 0.0])[0] - x + 6;
        let area = [x - reach, y - reach, 2 * reach, 2 * reach];
        let side = 2 * reach as usize;
        let colours = pictures_at(world, &[area], side).remove(0);
        Self { colours, side }
    }

    fn light(&self, [column, row]: [usize; 2]) -> f64 {
        let colour = self.colours[row * self.side + column];
        colour.iter().map(|part| f64::from(*part)).sum::<f64>() / 3.0
    }

    /// The distance in pixels from the middle to the last pixel of the ball at `angle`.
    fn radius_at(&self, angle: f64) -> f64 {
        let middle = self.side as f64 / 2.0;
        let background = self.light([0, 0]);
        let is_ball = |distance: &f64| {
            let place = [angle.cos(), angle.sin()].map(|part| (middle + distance * part) as usize);
            (self.light(place) - background).abs() >= CONTRAST
        };
        let steps = (0..2 * self.side).map(|step| step as f64 / 4.0);
        let inside = steps.take_while(|distance| *distance < middle - 1.0);
        inside.filter(is_ball).last().unwrap_or_default()
    }

    fn look(&self) -> BallLook {
        let radii = (0..360).map(|degree| self.radius_at(f64::from(degree).to_radians()));
        let [low, high] = radii.fold([f64::MAX, 0.0_f64], |[low, high], it| {
            [low.min(it), high.max(it)]
        });
        BallLook {
            spread: high - low,
            waves: self.waves(),
        }
    }

    /// The light along a ring near the outline changes smoothly on a smooth ball, and the facets make
    /// waves in it. This is the mean bend over one facet of the coarse ball, in levels of a colour.
    fn waves(&self) -> f64 {
        let middle = self.side as f64 / 2.0;
        let light: [f64; 360] = std::array::from_fn(|degree| {
            let angle = (degree as f64).to_radians();
            let place = [angle.cos(), angle.sin()];
            self.light(place.map(|part| (middle * (1.0 + RING * part)) as usize))
        });
        let bend = |at: usize| {
            let beside = light[(at + 350) % 360] + light[(at + 10) % 360];
            (light[at] - beside / 2.0).abs()
        };
        (0..360).map(bend).sum::<f64>() / 360.0
    }
}

fn seam(world: &mut BddWorld) -> Vec<Point3> {
    edge_samples(world, BALL, 0, 21)
}

#[given("a coarsely drawn curved surface")]
fn given_coarsely_drawn_surface(world: &mut BddWorld) {
    let args = json!({ "shape": "sphere", "radius": format!("{RADIUS_CM} cm") });
    add_named_feature(world, "surfacePrimitive", args, BALL);
    let places = seam(world).concat();
    remember(world, "curved-outline", &places);
    fill_tool(world, PRECISION, &[(PRECISION, "0")]);
    let look = BallPicture::take(world).look();
    assert!(
        look.spread > 1.5 * PIXEL_STEPS,
        "expected facets at the outline, got {look:?}"
    );
    remember(world, "coarse-look", &[look.spread, look.waves]);
}

#[when("I increase draw precision")]
fn when_increase_draw_precision(world: &mut BddWorld) {
    fill_tool(world, PRECISION, &[(PRECISION, "1")]);
}

#[then("its outline and shading look smoother and the geometry is unchanged")]
fn then_smoother_geometry_unchanged(world: &mut BddWorld) {
    let before = recall(world, "coarse-look");
    let look = BallPicture::take(world).look();
    let told = format!("{look:?} after spread and waves {before:?}");
    assert!(
        look.spread <= PIXEL_STEPS,
        "the outline is no circle: {told}"
    );
    assert!(
        look.waves < 0.7 * before[1],
        "the shading is not smoother: {told}"
    );
    let places = recall(world, "curved-outline");
    let places: Vec<Point3> = places.chunks(3).map(|p| [p[0], p[1], p[2]]).collect();
    let change = largest(&gaps(&seam(world), &places));
    assert!(change < 1e-9, "the surface moved by {change} cm");
}
