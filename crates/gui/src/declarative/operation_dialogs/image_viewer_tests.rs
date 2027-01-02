// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use std::sync::Arc;

#[test]
fn the_picture_keeps_its_proportions_in_the_room() {
    assert_eq!(fitted([200, 100], [400., 400.]), [400., 200.]);
    assert_eq!(fitted([100, 200], [400., 100.]), [50., 100.]);
    assert_eq!(fitted([10, 10], [0., -5.]), [SMALLEST; 2]);
}

#[test]
fn only_an_open_viewer_binds_its_picture() {
    let atlas = GuiAtlas {
        extent: [1, 1],
        rgba: Arc::new(vec![[255; 4]]),
    };
    let base = GuiTextureResources::new(atlas.clone(), []).unwrap();
    let mut viewer = ImageViewerUi::default();
    assert_eq!(viewer.frame_resources(base.clone()).unwrap(), base);
    viewer.shown = Some(atlas);
    assert_ne!(viewer.frame_resources(base.clone()).unwrap(), base);
}

#[test]
fn the_zoom_keeps_the_pixel_at_the_pointer() {
    let place = Place::default().moved([10., 0.]);
    let near = place.zoomed([30., 40.], 1.);
    assert_eq!(near.zoom, ZOOM_STEP);
    assert_eq!(near.pan, [30. - 20. * ZOOM_STEP, 40. - 40. * ZOOM_STEP]);
    assert_eq!(place.zoomed([0.; 2], 100.).zoom, ZOOM[1]);
    assert_eq!(place.zoomed([0.; 2], -100.).zoom, ZOOM[0]);
    let [corner, size] = Place::default().rect([200, 100], [400., 400.]);
    assert_eq!((corner, size), ([0., 100.], [400., 200.]));
}

#[test]
fn another_picture_fits_into_the_window_again() {
    let mut last = LastPlace::default();
    *last.of("a") = Place::default().zoomed([0.; 2], 2.);
    assert_ne!(*last.of("a"), Place::default());
    assert_eq!(*last.of("b"), Place::default());
}
