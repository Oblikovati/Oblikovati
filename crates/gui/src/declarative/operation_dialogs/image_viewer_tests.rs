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
