// SPDX-License-Identifier: GPL-2.0-only
//! The look of the solid scene on a real device: faces, edges, lights, and shadows (#4423).

use super::*;
use crate::{
    ViewportEdges, ViewportFaces, ViewportLight, ViewportLightKind, ViewportLightRig, ViewportLook,
    ViewportTriangle,
};

const SIDE: usize = 64;
const GRAY: [f32; 4] = [0.5, 0.5, 0.5, 1.];

struct Stage {
    runtime: ViewportRuntime,
    view: Viewport,
    scene: ViewportScene,
}

impl Stage {
    /// Look from above at squares: half size, height, and color. One model unit is 16 pixels.
    fn new(squares: &[(f32, f32, [f32; 4])]) -> Self {
        let runtime = ViewportRuntime::new(ViewportOptions {
            validation: !cfg!(target_os = "macos"),
            physical_device: None,
        })
        .expect("viewport runtime");
        let extent = [SIDE as u32; 2];
        let mut view = runtime.open_offscreen(extent).expect("offscreen view");
        view.set_camera(from_above()).expect("camera from above");
        let faces = squares.iter().enumerate();
        let scene = ViewportScene {
            background: [0.; 3],
            dotted_faces: Default::default(),
            edge_colors: Default::default(),
            triangles: faces.flat_map(|(face, of)| square(face, *of)).collect(),
        };
        view.submit(&scene).expect("scene");
        Self {
            runtime,
            view,
            scene,
        }
    }

    fn look(&mut self, look: &ViewportLook) {
        self.view.set_look(Some(&self.scene), look).expect("look");
    }

    fn picture(&mut self) -> Vec<u8> {
        let shot = self.view.redraw().expect("redraw").rgba;
        // The runtime above has no validation on macOS, thus it has no messages to read there.
        if !cfg!(target_os = "macos") {
            let errors = self.runtime.validation_errors().expect("validation");
            assert_eq!(errors, Vec::<String>::new());
        }
        shot
    }

    /// The color of the picture at a model position.
    fn at(&mut self, [x, y]: [f64; 2]) -> [u8; 3] {
        let pixel = [32. + 16. * x, 32. - 16. * y].map(|value| value as usize);
        pixel_of(&self.picture(), pixel)
    }

    /// The number of pixels on the vertical line at `x` that are not as in the picture before.
    fn changed(&mut self, x: f64, before: &[u8]) -> usize {
        let now = self.picture();
        let columns = [-1, 0, 1].map(|by| (32 + (16. * x) as i32 + by) as usize);
        let differs = |row: &usize| {
            let row = *row;
            let pixel =
                |column: usize| pixel_of(&now, [column, row]) != pixel_of(before, [column, row]);
            columns.into_iter().any(pixel)
        };
        (0..SIDE).filter(differs).count()
    }
}

fn from_above() -> ViewportCamera {
    ViewportCamera {
        eye: [0., 0., 10.],
        target: [0.; 3],
        up: [0., 1., 0.],
        scale: 4.,
        near: 1.,
        far: 20.,
        perspective: false,
        ..ViewportCamera::default()
    }
}

fn pixel_of(picture: &[u8], [x, y]: [usize; 2]) -> [u8; 3] {
    std::array::from_fn(|channel| picture[(y * SIDE + x) * 4 + channel])
}

fn square(face: usize, (half, z, color): (f32, f32, [f32; 4])) -> [ViewportTriangle; 2] {
    let corners = [[-half, -half], [half, -half], [half, half], [-half, half]];
    let [a, b, c, d] = corners.map(|[x, y]| [x, y, z]);
    [[a, b, c], [a, c, d]].map(|positions| ViewportTriangle {
        positions,
        normals: None,
        color,
        face_index: Some(face),
    })
}

fn with_edges(faces: ViewportFaces, edges: ViewportEdges) -> ViewportLook {
    ViewportLook {
        faces,
        edges,
        ..ViewportLook::default()
    }
}

#[test]
fn an_edge_shows_and_an_edge_behind_a_face_shows_only_when_asked() {
    // A square above the floor, and a larger one below it. The diagonals are not edges.
    let mut stage = Stage::new(&[(3., 0., GRAY), (0.5, 1., GRAY), (1.5, -1., GRAY)]);
    let plain = stage.picture();
    stage.look(&with_edges(ViewportFaces::Lit, ViewportEdges::Visible));
    assert!(stage.changed(0.5, &plain) >= 15);
    assert_eq!(stage.changed(1.5, &plain), 0);
    assert_eq!(stage.changed(0., &plain), 4, "two edges, no diagonal");
    let dashed = with_edges(ViewportFaces::Lit, ViewportEdges::VisibleAndDashed);
    stage.look(&dashed);
    let on = stage.changed(1.5, &plain);
    assert!((10..48).contains(&on), "a dashed line: {on}");
    stage.look(&ViewportLook::default());
    assert_eq!(stage.picture(), plain);
}

/// Only the old shape has dots, and the dots go with it (#4405).
#[test]
fn the_edges_of_an_old_shape_are_dotted() {
    let mut stage = Stage::new(&[(1.5, 0., GRAY), (0.5, 1., GRAY)]);
    let plain = stage.picture();
    let look = with_edges(ViewportFaces::Lit, ViewportEdges::Visible);
    stage.look(&look);
    let solid = [0.5, 1.5].map(|x| stage.changed(x, &plain));
    stage.scene.dotted_faces.insert(0);
    stage.view.submit(&stage.scene).expect("scene");
    assert_eq!(stage.changed(0.5, &plain), solid[0]);
    let dots = stage.changed(1.5, &plain);
    assert!((5..solid[1] - 5).contains(&dots), "{dots} of {solid:?}");
    stage.scene.dotted_faces.clear();
    stage.view.submit(&stage.scene).expect("scene");
    assert_eq!(stage.changed(1.5, &plain), solid[1]);
}

/// A template is one reference, thus its edges have its color and not the one of the look (#4405).
#[test]
fn the_edges_of_a_face_can_have_their_own_color() {
    let mut stage = Stage::new(&[(1.5, 0., GRAY), (0.5, 1., GRAY)]);
    stage.look(&with_edges(ViewportFaces::Lit, ViewportEdges::Visible));
    let usual = stage.at([0.5, 0.]);
    stage.scene.edge_colors.insert(1, [0., 0., 1.]);
    stage.view.submit(&stage.scene).expect("scene");
    let [red, green, blue] = stage.at([0.5, 0.]);
    assert!(
        blue > 200 && red < 60 && green < 60,
        "{:?}",
        [red, green, blue]
    );
    stage.scene.edge_colors.clear();
    stage.view.submit(&stage.scene).expect("scene");
    assert_eq!(stage.at([0.5, 0.]), usual);
}

/// The desktop shows edges in its window, and renders the other document windows at the same time.
#[test]
fn two_views_of_one_runtime_show_edges() {
    let mut stage = Stage::new(&[(1., 0., GRAY)]);
    let plain = stage.picture();
    let edges = with_edges(ViewportFaces::Lit, ViewportEdges::Visible);
    stage.look(&edges);
    let first = stage.changed(0., &plain);
    assert!(first > 0);
    let second = stage.runtime.open_offscreen([SIDE as u32; 2]);
    let mut shown = std::mem::replace(&mut stage.view, second.expect("a second view"));
    stage.view.set_camera(from_above()).expect("camera");
    stage.view.submit(&stage.scene).expect("scene");
    stage.look(&edges);
    assert_eq!(stage.changed(0., &plain), first);
    shown.close();
}

#[test]
fn a_view_without_faces_shows_all_edges_and_a_masked_one_only_the_front_ones() {
    let mut stage = Stage::new(&[(1.8, 0., GRAY), (0.5, 1., GRAY), (1., -1., GRAY)]);
    stage.look(&with_edges(ViewportFaces::Hidden, ViewportEdges::Visible));
    let black = vec![0; SIDE * SIDE * 4];
    assert_eq!(stage.at([0., 0.]), [0; 3]);
    assert!(stage.changed(0.5, &black) >= 15);
    assert!(stage.changed(1., &black) >= 31);
    stage.look(&with_edges(ViewportFaces::Masked, ViewportEdges::Visible));
    assert_eq!(stage.at([0., 0.]), [0; 3]);
    assert!(stage.changed(0.5, &black) >= 15);
    assert_eq!(stage.changed(1., &black), 4, "only the outer square");
}

#[test]
fn gray_faces_keep_the_light_and_lose_the_color() {
    let mut stage = Stage::new(&[(3., 0., [0.8, 0.1, 0.1, 1.])]);
    let [red, green, _] = stage.at([0., 0.]);
    assert!(red > green);
    stage.look(&with_edges(ViewportFaces::Gray, ViewportEdges::Hidden));
    let [red, green, blue] = stage.at([0., 0.]);
    assert!(red > 0 && red == green && green == blue);
}

fn lit_by(kind: ViewportLightKind, shadow: f64) -> ViewportLook {
    let light = ViewportLight {
        kind,
        color: [1.; 3],
        intensity: 1.,
        follows_camera: false,
        shadow,
    };
    let lights = ViewportLightRig {
        ambient: 0.05,
        lights: vec![light],
    };
    ViewportLook {
        lights,
        ..ViewportLook::default()
    }
}

#[test]
fn a_shadow_takes_the_given_part_of_the_light() {
    // The light comes from the left at 45 degrees, thus the square at height 1 darkens the floor
    // from 0.5 to 1.5.
    let mut stage = Stage::new(&[(3., 0., GRAY), (0.5, 1., GRAY)]);
    let direction = [1., 0., -1.];
    let mut at_shadow = |shadow| {
        stage.look(&lit_by(
            ViewportLightKind::Directional { direction },
            shadow,
        ));
        [stage.at([1.1, 0.])[0], stage.at([-1.1, 0.])[0]]
    };
    let [none, lit] = at_shadow(0.);
    let [half, beside] = at_shadow(0.5);
    let [full, _] = at_shadow(1.);
    assert!(beside.abs_diff(lit) <= 2, "{beside} {lit}");
    assert!(full + 10 < half && half + 10 < none, "{full} {half} {none}");
}

#[test]
fn a_point_light_and_a_spot_light_light_the_floor_below_them() {
    let mut stage = Stage::new(&[(3., 0., GRAY)]);
    let position = [1., 0., 1.];
    let point = ViewportLightKind::Point {
        position,
        attenuation: [1., 0.],
    };
    stage.look(&lit_by(point, 0.));
    let [near, far] = [stage.at([1., 0.])[0], stage.at([-1.5, 0.])[0]];
    assert!(near > far + 20, "{near} {far}");
    let spot = ViewportLightKind::Spot {
        position,
        direction: [0., 0., -1.],
        half_angles: [0.3, 0.4],
        attenuation: [1., 0.],
    };
    stage.look(&lit_by(spot, 0.));
    let [inside, outside] = [stage.at([1., 0.])[0], stage.at([0., 0.])[0]];
    assert!(inside > outside + 20, "{inside} {outside}");
}

/// The kernel ignores the intensity of its lights, thus the view must bring it to the color.
#[test]
fn the_intensity_changes_the_light_and_too_many_lights_are_refused() {
    let mut stage = Stage::new(&[(3., 0., GRAY)]);
    let direction = [1., 0., -1.];
    let mut look = lit_by(ViewportLightKind::Directional { direction }, 0.);
    let mut at_intensity = |intensity| {
        look.lights.lights[0].intensity = intensity;
        stage.look(&look);
        stage.at([-1.1, 0.])[0]
    };
    let [weak, full, strong] = [0.4, 1., 1.6].map(&mut at_intensity);
    assert!(
        weak + 10 < full && full + 10 < strong,
        "{weak} {full} {strong}"
    );
    let mut look = lit_by(ViewportLightKind::Directional { direction }, 0.);
    look.lights.lights[0].intensity = 100.;
    let refused = stage.view.set_look(Some(&stage.scene), &look).unwrap_err();
    assert!(refused.contains("at most 8 lights"), "{refused}");
}

#[test]
fn samples_give_mixed_colors_at_a_slanted_edge() {
    let mut stage = Stage::new(&[(1., 0., GRAY)]);
    // The square turns by 20 degrees with the camera.
    let (up_y, up_x) = (20f64.to_radians().cos(), 20f64.to_radians().sin());
    let turned = ViewportCamera {
        up: [up_x, up_y, 0.],
        ..from_above()
    };
    stage.view.set_camera(turned).expect("turned camera");
    let shades = |picture: &[u8]| {
        let colors = picture.as_chunks::<4>().0.iter().copied();
        colors.collect::<std::collections::BTreeSet<_>>().len()
    };
    assert_eq!(shades(&stage.picture()), 2, "the face and the background");
    assert!(stage.view.most_samples() >= 4);
    stage.look(&ViewportLook {
        samples: 4,
        ..ViewportLook::default()
    });
    assert!(shades(&stage.picture()) > 2, "no mixed color");
    stage.look(&ViewportLook::default());
    assert_eq!(shades(&stage.picture()), 2, "as before");
}
