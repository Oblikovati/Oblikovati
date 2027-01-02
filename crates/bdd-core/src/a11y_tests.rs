// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for the platform role table behind `parse_a11y_tree_json` role normalization.

use crate::a11y::{ROLE_ALIASES, parse_a11y_tree_json};

fn parsed_role(raw_role: &str) -> String {
    let json = format!(r#"[{{"name":"n","role":{raw_role:?}}}]"#);
    let nodes = parse_a11y_tree_json(&json).expect("single-node a11y tree parses");
    nodes[0].role.clone()
}

#[test]
fn every_platform_role_spelling_normalizes_to_its_canonical_role() {
    for (canonical, spellings) in ROLE_ALIASES {
        for spelling in *spellings {
            assert_eq!(parsed_role(spelling), *canonical, "spelling {spelling:?}");
            let shouted = format!("  {}  ", spelling.to_ascii_uppercase());
            assert_eq!(parsed_role(&shouted), *canonical, "spelling {shouted:?}");
        }
    }
}

#[test]
fn unknown_role_passes_through_trimmed_and_lowercased() {
    assert_eq!(parsed_role(" AXSlider "), "axslider");
}

#[test]
fn drawn_text_label_names_keep_only_trimmed_static_text_in_tree_order() {
    let nodes = parse_a11y_tree_json(
        r#"[
            {"name":"Edit Dimension","role":"dialog"},
            {"name":" 76.6 ","role":"static text"},
            {"name":"OK","role":"push button"},
            {"name":"<TEXT>","role":"AXStaticText"}
        ]"#,
    )
    .expect("parse drawn text nodes");
    assert_eq!(
        crate::steps::drawing::drawn_text::label_names(&nodes),
        ["76.6", "<TEXT>"]
    );
}

#[test]
fn has_stacked_labels_accepts_vertically_aligned_top_over_bottom() {
    use crate::steps::drawing::drawn_text::has_stacked_labels;
    let stacked = parse_a11y_tree_json(
        r#"[
            {"name":"+0.05","role":"static text","bounds":[200,100,32,12]},
            {"name":"-0.02","role":"AXStaticText","bounds":[202,114,32,12]}
        ]"#,
    )
    .expect("parse stacked nodes");
    assert!(has_stacked_labels(
        &stacked,
        |s| s == "+0.05",
        |s| s == "-0.02"
    ));
    assert!(!has_stacked_labels(
        &stacked,
        |s| s == "-0.02",
        |s| s == "+0.05"
    ));
}

#[test]
fn has_stacked_labels_rejects_horizontally_misaligned_pairs() {
    use crate::steps::drawing::drawn_text::has_stacked_labels;
    let misaligned = parse_a11y_tree_json(
        r#"[
            {"name":"H7","role":"static text","bounds":[100,100,20,12]},
            {"name":"h7","role":"static text","bounds":[120,114,20,12]}
        ]"#,
    )
    .expect("parse misaligned nodes");
    assert!(!has_stacked_labels(
        &misaligned,
        |s| s == "H7",
        |s| s == "h7"
    ));
}

#[test]
fn has_parenthesized_stacked_labels_requires_enclosing_parens() {
    use crate::steps::drawing::drawn_text::has_parenthesized_stacked_labels;
    let wrapped = parse_a11y_tree_json(
        r#"[
            {"name":"(","role":"static text","bounds":[194,106,6,12]},
            {"name":"76.60","role":"static text","bounds":[200,100,32,12]},
            {"name":"76.58","role":"static text","bounds":[200,114,32,12]},
            {"name":")","role":"static text","bounds":[234,106,6,12]}
        ]"#,
    )
    .expect("parse parenthesized stacked nodes");
    assert!(has_parenthesized_stacked_labels(
        &wrapped,
        |s| s == "76.60",
        |s| s == "76.58"
    ));
    assert!(!has_parenthesized_stacked_labels(
        &wrapped[1..3],
        |s| s == "76.60",
        |s| s == "76.58"
    ));
}

#[test]
fn parse_a11y_tree_json_normalizes_macos_ax_static_text_and_status_payloads() {
    let nodes = parse_a11y_tree_json(
        r#"[
            {"name":"Oblikovati","role":"AXWindow","bounds":[0,0,1280,800],"enabled":true},
            {"name":"76.6","role":"AXStaticText","bounds":[310,220,28,14],"enabled":true},
            {"name":"Ready","role":"AXApplicationStatus","bounds":[0,776,1280,24],"enabled":true}
        ]"#,
    )
    .expect("parse macOS AX probe payload");
    assert_eq!(nodes[0].role, "frame");
    assert_eq!(nodes[1].role, "label");
    assert_eq!(nodes[2].role, "status bar");
    assert_eq!(
        crate::steps::drawing::drawn_text::label_names(&nodes),
        ["76.6"]
    );
}

fn paint_rect_outline(
    img: &mut crate::steps::drawing::frame_probe::RgbaImage,
    [x0, y0, x1, y1]: [usize; 4],
) {
    let w = img.width as usize;
    for x in x0..=x1 {
        img.pixels[(y0 * w + x) * 4..][..3].copy_from_slice(&[20, 20, 20]);
        img.pixels[(y1 * w + x) * 4..][..3].copy_from_slice(&[20, 20, 20]);
    }
    for y in y0..=y1 {
        img.pixels[(y * w + x0) * 4..][..3].copy_from_slice(&[20, 20, 20]);
        img.pixels[(y * w + x1) * 4..][..3].copy_from_slice(&[20, 20, 20]);
    }
}

#[test]
fn has_rectangular_frame_distinguishes_framed_and_unframed_labels() {
    use crate::steps::drawing::frame_probe::{RgbaImage, has_rectangular_frame};
    let mut img = RgbaImage {
        width: 80,
        height: 60,
        pixels: vec![245; 80 * 60 * 4],
    };
    let rect = [20, 20, 30, 14];
    assert!(!has_rectangular_frame(&img, rect, 1.0));
    paint_rect_outline(&mut img, [16, 16, 54, 38]);
    assert!(has_rectangular_frame(&img, rect, 1.0));
}

#[test]
fn client_bounds_from_nodes_excludes_titlebar_and_borders() {
    use crate::steps::drawing::frame_probe::client_bounds_from_nodes;
    let node = |role: &str, name: &str, bounds: [i16; 4]| crate::A11yNode {
        name: name.into(),
        role: role.into(),
        bounds: Some(bounds),
        enabled: true,
        checked: false,
        focused: false,
        value: String::new(),
        modal: false,
    };
    let nodes = vec![
        node("frame", "Oblikovati", [10, 20, 1280, 748]),
        node("tool bar", "Ribbon", [10, 48, 1280, 110]),
        node("status bar", "Ready", [10, 744, 1280, 24]),
    ];
    assert_eq!(client_bounds_from_nodes(&nodes, None), [10, 48, 1280, 720]);
}

/// A button that stays pressed, such as the pin, has its own state in AT-SPI.
#[test]
fn the_atspi_probe_reads_the_state_of_a_pressed_button() {
    let script = include_str!("atspi_reader.py");
    for state in ["CHECKED", "SELECTED", "PRESSED"] {
        assert!(script.contains(&format!("STATE.{state}")), "{state}");
    }
}

#[test]
fn macos_a11y_probes_report_checked_state_for_toggles() {
    let objc = crate::a11y_macos::MACOS_NATIVE_AX_OBJC_SOURCE;
    assert!(
        objc.contains("copy_ax_checked")
            && objc.contains("@\"checked\"")
            && objc.contains("AXCheckBox")
            && objc.contains("AXRadioButton")
    );
    let state = objc.split("static BOOL copy_ax_checked").nth(1).unwrap();
    let state = state.split("kAXSelectedAttribute").next().unwrap();
    assert!(state.contains("AXTabButton"), "state of a tab: {state}");
    assert!(objc.contains("@\"focused\": @(copy_ax_focused(el))"));
    let jxa = crate::a11y::MACOS_A11Y_PROBE_SCRIPT;
    assert!(jxa.contains("checked: checked"));
}

#[test]
fn resolve_label_frame_rect_detects_2x_hidpi_scale_when_ribbon_is_prescaled() {
    use crate::steps::drawing::frame_probe::{
        RgbaImage, has_rectangular_frame, resolve_label_frame_rect,
    };
    let json = r#"[{"name":"Ribbon","role":"tool bar","bounds":[0,0,200,40]},
        {"name":"Ready","role":"status bar","bounds":[0,140,200,20]},
        {"name":"76.6","role":"static text","bounds":[40,60,60,28]}]"#;
    let nodes = parse_a11y_tree_json(json).expect("parse 2x hidpi nodes");
    let (rect, scale) =
        resolve_label_frame_rect(&nodes, Some([0, 0, 200, 160]), "76.6", [200, 160]);
    assert_eq!(rect, [40, 60, 60, 28]);
    assert!((scale - 2.0).abs() < 0.01, "expected 2x scale, got {scale}");
    let mut img = RgbaImage {
        width: 200,
        height: 160,
        pixels: vec![245; 200 * 160 * 4],
    };
    paint_rect_outline(&mut img, [32, 52, 108, 96]);
    assert!(has_rectangular_frame(&img, rect, scale));
}

#[test]
fn retry_with_state_stops_when_ready_and_bounds_attempts() {
    use crate::steps::drawing::canvas_coords::retry_with_state;
    let mut count = 0usize;
    assert!(retry_with_state(&mut count, 4, |n| *n += 1, |n| *n == 2));
    assert_eq!(count, 2);
    let mut misses = 0usize;
    assert!(!retry_with_state(&mut misses, 4, |n| *n += 1, |_| false));
    assert_eq!(misses, 4);
}

#[test]
fn red_text_is_red_also_behind_the_veil_of_a_modal_window() {
    use crate::steps::drawing::frame_probe::{RgbaImage, red_pixels};
    // Dear ImGui puts 35% of a light gray on the window behind a modal window.
    let veiled = |part: u8| (f32::from(part) * 0.65 + 204. * 0.35).round() as u8;
    let count = |[r, g, b]: [u8; 3]| {
        let img = RgbaImage {
            width: 1,
            height: 1,
            pixels: vec![r, g, b, 255],
        };
        red_pixels(&img, [0, 0, 1, 1])
    };
    let red_texts = [[0xF4, 0x3F, 0x5E], [0xE1, 0x1D, 0x48], [0xFB, 0x71, 0x85]];
    let other = [[230, 230, 235], [20, 20, 24], [255, 165, 0], [59, 130, 246]];
    for (colors, wanted) in [(&red_texts[..], 1), (&other[..], 0)] {
        for color in colors {
            assert_eq!(count(*color), wanted, "{color:?}");
            assert_eq!(count(color.map(veiled)), wanted, "veiled {color:?}");
        }
    }
}

#[test]
fn red_pixels_are_counted_only_in_the_given_place() {
    use crate::steps::drawing::frame_probe::{RgbaImage, red_pixels};
    let (gray, red) = ([200_u8, 200, 200, 255], [240_u8, 50, 50, 255]);
    let img = RgbaImage {
        width: 3,
        height: 1,
        pixels: [gray, red, red].concat(),
    };
    assert_eq!(red_pixels(&img, [0, 0, 2, 1]), 1);
    assert_eq!(red_pixels(&img, [0, 0, 9, 9]), 2, "outside is not red");
    assert_eq!(red_pixels(&img, [0, 0, 1, 1]), 0);
}
