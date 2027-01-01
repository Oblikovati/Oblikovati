// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::capture_png::encode_png;
use crate::runtime::tests::part_panel_picks_tests::{change, runtime_over_box};
use oblikovati_command_core::PanelValue;

fn picture(extent: [u32; 2], pixel: [u8; 4]) -> PicturePixels {
    PicturePixels {
        caption: "p".into(),
        extent,
        file_extent: extent,
        rgba: vec![pixel; (extent[0] * extent[1]) as usize],
    }
}

#[test]
fn the_checkerboard_is_visible_only_through_clear_pixels() {
    let clear = over_checkerboard(&picture([4, 2], [255, 0, 0, 0]));
    let [light, dark] = [[204, 204, 204, 255], [128, 128, 128, 255]];
    assert_eq!(clear.rgba[..4], [light, dark, light, dark]);
    assert_eq!(clear.rgba[4..], [dark, light, dark, light]);
    let solid = over_checkerboard(&picture([4, 2], [10, 20, 30, 255]));
    assert!(solid.rgba.iter().all(|it| *it == [10, 20, 30, 255]));
    let half = over_checkerboard(&picture([1, 1], [0, 0, 0, 128]));
    assert_eq!(half.rgba[0], [102, 102, 102, 255]);
}

#[test]
fn a_small_picture_gets_large_pixels_and_a_large_one_stays() {
    let mut small = picture([2, 1], [1; 4]);
    small.rgba[1] = [2; 4];
    let large = with_large_pixels(&small);
    assert_eq!((large.extent, large.file_extent), ([512, 256], [2, 1]));
    assert_eq!([large.rgba[255], large.rgba[256]], [[1; 4], [2; 4]]);
    assert_eq!(large.rgba[512 * 256 - 1], [2; 4]);
    let wide = picture([600, 1], [3; 4]);
    assert_eq!(with_large_pixels(&wide), wide);
}

#[test]
fn a_channel_button_shows_one_part_of_each_pixel_as_gray() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    rt.start_command(GuiImageChannel::Red.command()).unwrap();
    assert!(rt.frame.image_view.is_none(), "no picture is open");
    rt.frame.shown_picture = Some(picture([1, 1], [10, 20, 30, 0]));
    let parts = [
        (GuiImageChannel::Red, 10),
        (GuiImageChannel::Green, 20),
        (GuiImageChannel::Blue, 30),
        (GuiImageChannel::Alpha, 0),
    ];
    for (channel, level) in parts {
        rt.start_command(channel.command()).unwrap();
        let view = rt.frame.image_view.as_ref().unwrap();
        assert_eq!(view.channel, channel);
        assert_eq!(view.picture.rgba[0], [level, level, level, 255]);
    }
    rt.start_command(GuiImageChannel::All.command()).unwrap();
    let view = rt.frame.image_view.as_ref().unwrap();
    assert_eq!(view.picture.rgba[0], [204, 204, 204, 255], "the board");
}

#[test]
fn a_picture_file_opens_the_window_and_a_bad_file_keeps_it() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    let bytes = encode_png([2, 1], &[9, 9, 9, 255, 0, 0, 0, 0]).unwrap();
    rt.workspace.write_export_file("/p.png", &bytes).unwrap();
    let mut show = |name: &str| {
        rt.start_command(COMMAND).unwrap();
        change(&mut rt, FILE_NAME, PanelValue::Text(name.into()));
        assert!(rt.commit_file_panel());
        (rt.frame.image_view.clone(), rt.file_panel_is_open())
    };
    let (shown, is_open) = show("/p.png");
    let caption = &shown.as_ref().unwrap().caption;
    assert_eq!(caption, "/p.png: 2 x 1");
    assert!(!is_open);
    assert_eq!(show("/none.png"), (shown, true));
    rt.start_command(CLOSE).unwrap();
    assert!(rt.frame.image_view.is_none());
}
