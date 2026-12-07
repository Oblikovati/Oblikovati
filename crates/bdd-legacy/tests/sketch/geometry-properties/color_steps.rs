// SPDX-License-Identifier: GPL-2.0-only
//! `features/sketch/geometry-properties`: scenarios 06–10 (spectrum/luminance, RGB/custom palette, Hue edit/cancel, Default reset).
use super::super::super::{ApplicationWorld, diagnostics};
use super::helpers::*;
use cucumber::{given, then, when};
use oblikovati_viewport::ViewportPhysicalKey;

// Scenario 06
#[when("the user open Format color Select and expand Define Custom Colors")]
fn open_format_color_select_and_define(world: &mut ApplicationWorld) {
    open_format_selector(world, 1);
    click_combo_item(world, "Select");
    world.pump(Vec::new());
    click_color_dialog_button(world, "Define Custom Colors");
    world.pump(Vec::new());
}

#[when(
    "the user clicks the spectrum at 33/176 of its width from the left and 55/193 of its height from the top"
)]
fn click_spectrum_ratio(world: &mut ApplicationWorld) {
    let (spec_origin, _, _) = color_dialog_spectrum_origin(world);
    let target = diagnostics::pointer_pixels([
        spec_origin[0] + 176. * (33. / 176.),
        spec_origin[1] + 193. * (55. / 193.),
    ]);
    synthetic_click(world, target);
}

#[then("Hue is 43 and Sat is 174 while Lum is 0 and RGB remains black")]
fn assert_hue_sat_lum_zero_black(world: &mut ApplicationWorld) {
    let hue: i32 = color_dialog_field_value(world, "Hue").parse().expect("Hue");
    let sat: i32 = color_dialog_field_value(world, "Saturation")
        .parse()
        .expect("Sat");
    let lum: i32 = color_dialog_field_value(world, "Luminance")
        .parse()
        .expect("Lum");
    let r: i32 = color_dialog_field_value(world, "Red").parse().expect("Red");
    let g: i32 = color_dialog_field_value(world, "Green")
        .parse()
        .expect("Green");
    let b: i32 = color_dialog_field_value(world, "Blue")
        .parse()
        .expect("Blue");
    assert!((hue - 43).abs() <= 4, "expected Hue ~43, got {hue}");
    assert!((sat - 174).abs() <= 4, "expected Sat ~174, got {sat}");
    assert_eq!(lum, 0, "expected Lum 0");
    assert_eq!([r, g, b], [0, 0, 0], "expected RGB black while Lum is 0");
}

#[when("the user clicks the luminance track at 95/193 of its height from the top")]
fn click_luminance_ratio(world: &mut ApplicationWorld) {
    let (_, lum_origin, _) = color_dialog_spectrum_origin(world);
    let target =
        diagnostics::pointer_pixels([lum_origin[0] + 8., lum_origin[1] + 193. * (95. / 193.)]);
    synthetic_click(world, target);
}

#[then("Lum is 123 and RGB is 207, 221, 40")]
fn assert_lum_and_yellow_green_rgb(world: &mut ApplicationWorld) {
    let lum: i32 = color_dialog_field_value(world, "Luminance")
        .parse()
        .expect("Lum");
    let r: i32 = color_dialog_field_value(world, "Red").parse().expect("Red");
    let g: i32 = color_dialog_field_value(world, "Green")
        .parse()
        .expect("Green");
    let b: i32 = color_dialog_field_value(world, "Blue")
        .parse()
        .expect("Blue");
    assert!((lum - 123).abs() <= 3, "expected Lum ~123, got {lum}");
    assert!(
        (r - 207).abs() <= 14 && (g - 221).abs() <= 8 && (b - 40).abs() <= 8,
        "expected yellow-green RGB near (207, 221, 40), got ({r}, {g}, {b})"
    );
}

#[then("the settled reference shows the top edge yellow-green and other edges purple")]
fn top_edge_yellow_green_others_purple(world: &mut ApplicationWorld) {
    let top = first_rect_top_edge(world);
    let other = first_rect_other_edge(world);
    let geometry = world.edited_geometry();
    let fmt = geometry
        .entity_format(top)
        .expect("top")
        .expect("expected color override");
    let rgb = [
        fmt.override_color.r,
        fmt.override_color.g,
        fmt.override_color.b,
    ];
    assert!(
        rgb[0] > 180 && rgb[1] > 200 && rgb[2] < 60,
        "expected yellow-green, got {rgb:?}"
    );
    assert_line_pixel_near_rgb(world, top, rgb, "yellow-green top edge");
    let default_rgb = default_geometry_rgb(world);
    assert_line_pixel_near_rgb(world, other, default_rgb, "default other edge");
}

// Scenario 07 & 08 shared precondition
#[given("the first Custom Colors swatch is blank in this application session")]
fn first_custom_swatch_is_blank(_world: &mut ApplicationWorld) {
    // Each scenario runs in a fresh ApplicationWorld whose SketchFormatControls initializes all 16
    // custom palette slots to white [255, 255, 255] with next_slot = 0.
}

#[when("the user select the upper horizontal segment")]
fn select_upper_horizontal_segment(world: &mut ApplicationWorld) {
    let (upper, _) = upper_and_lower_segments(world);
    select_line_away_from_glyphs(world, upper);
}

#[when("the user enter Red 12, Green 234 and Blue 56 using separate inputs")]
fn enter_rgb_12_234_56(world: &mut ApplicationWorld) {
    set_color_dialog_field(world, "Red", "12");
    set_color_dialog_field(world, "Green", "234");
    set_color_dialog_field(world, "Blue", "56");
}

#[then("the preview is green and Hue 88, Sat 217, Lum 118 are displayed")]
fn preview_green_and_hsl_displayed(world: &mut ApplicationWorld) {
    let (_, _, preview_center) = color_dialog_spectrum_origin(world);
    let px = sample_framebuffer_rgb(world, diagnostics::pointer_pixels(preview_center));
    assert!(
        px[1] > 200 && px[0] < 40 && px[2] < 80,
        "expected green preview, got {px:?}"
    );
    let hue: i32 = color_dialog_field_value(world, "Hue").parse().expect("Hue");
    let sat: i32 = color_dialog_field_value(world, "Saturation")
        .parse()
        .expect("Sat");
    let lum: i32 = color_dialog_field_value(world, "Luminance")
        .parse()
        .expect("Lum");
    assert_eq!(hue, 88, "Hue");
    assert_eq!(sat, 217, "Sat");
    assert!((lum - 118).abs() <= 2, "expected Lum ~116..118, got {lum}");
}

#[when("the user click Add to Custom Colors")]
fn click_add_to_custom_colors(world: &mut ApplicationWorld) {
    click_color_dialog_button(world, "Add to Custom Colors");
    world.pump(Vec::new());
}

#[then("the first previously blank custom swatch becomes green and the dialog remains open")]
fn first_custom_swatch_becomes_green(world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry(COLOR_WINDOW).is_some(),
        "expected Color dialog to remain open"
    );
    let custom_label = world.run_in_window(COLOR_WINDOW, "Customcolors");
    let swatch0 =
        diagnostics::pointer_pixels([custom_label.minimum[0] + 11., custom_label.maximum[1] + 14.]);
    let px = sample_framebuffer_rgb(world, swatch0);
    assert!(
        px[1] > 200 && px[0] < 40 && px[2] < 80,
        "expected first custom swatch green, got {px:?}"
    );
}

#[when("the user click OK and clear selection")]
fn click_ok_and_clear_selection(world: &mut ApplicationWorld) {
    click_color_dialog_button(world, "OK");
    world.pump(Vec::new());
    clear_selection(world);
}

#[then("the upper segment is green while the lower segment remains purple")]
fn upper_green_lower_purple(world: &mut ApplicationWorld) {
    let (upper, lower) = upper_and_lower_segments(world);
    let geometry = world.edited_geometry();
    let fmt = geometry
        .entity_format(upper)
        .expect("upper")
        .expect("expected green override");
    assert_eq!(
        [
            fmt.override_color.r,
            fmt.override_color.g,
            fmt.override_color.b
        ],
        [12, 234, 56]
    );
    assert!(geometry.entity_format(lower).expect("lower").is_none());
    assert_line_pixel_near_rgb(world, upper, [12, 234, 56], "green upper segment");
    let default_rgb = default_geometry_rgb(world);
    assert_line_pixel_near_rgb(world, lower, default_rgb, "default lower segment");
}

#[when("the user Undo then Redo")]
fn undo_then_redo(world: &mut ApplicationWorld) {
    let (upper, _) = upper_and_lower_segments(world);
    world.undo();
    world.pump(Vec::new());
    let after_undo_none = world
        .edited_geometry()
        .entity_format(upper)
        .expect("upper")
        .is_none();
    world.redo();
    world.pump(Vec::new());
    let after_redo_green = world
        .edited_geometry()
        .entity_format(upper)
        .expect("upper")
        .is_some_and(|f| {
            [f.override_color.r, f.override_color.g, f.override_color.b] == [12, 234, 56]
        });
    world.observed_counts = vec![usize::from(after_undo_none), usize::from(after_redo_green)];
}

#[then("the upper segment returns to purple then green respectively")]
fn upper_returns_purple_then_green(world: &mut ApplicationWorld) {
    assert_eq!(world.observed_counts, vec![1, 1]);
    let (upper, _) = upper_and_lower_segments(world);
    assert_line_pixel_near_rgb(world, upper, [12, 234, 56], "redone green upper segment");
}

#[when("the user reselect the upper segment and expand Format")]
fn reselect_upper_and_expand_format(world: &mut ApplicationWorld) {
    let (upper, _) = upper_and_lower_segments(world);
    select_line_away_from_glyphs(world, upper);
    expand_format(world);
}

#[then("its color shows (12)(234)(56) with pattern and weight Default")]
fn color_shows_custom_pattern_weight_default(world: &mut ApplicationWorld) {
    let texts = format_selector_texts(world);
    assert_eq!(texts, vec!["Default", "(12)(234)(56)", "Default"]);
}

// Scenario 08
#[when(
    "the user select the upper segment, expand Format, open Color Select and Define Custom Colors"
)]
#[when("the user select the upper segment, open Color Select and expand Define Custom Colors")]
fn select_upper_open_color_define(world: &mut ApplicationWorld) {
    select_upper_horizontal_segment(world);
    open_format_color_select_and_define(world);
}

#[when("the user enter RGB 12, 234, 56 and click Add to Custom Colors")]
fn enter_rgb_and_add_custom(world: &mut ApplicationWorld) {
    enter_rgb_12_234_56(world);
    click_add_to_custom_colors(world);
}

#[when("the user click OK to accept the color")]
fn click_ok_to_accept(world: &mut ApplicationWorld) {
    click_color_dialog_button(world, "OK");
    world.pump(Vec::new());
}

#[then("the upper segment has the accepted custom color")]
#[then("the accepted segment color is RGB 12, 234, 56")]
#[then("the segment has accepted custom color (12)(234)(56)")]
fn upper_has_accepted_custom_color(world: &mut ApplicationWorld) {
    let (upper, _) = upper_and_lower_segments(world);
    let geometry = world.edited_geometry();
    let fmt = geometry
        .entity_format(upper)
        .expect("upper")
        .expect("expected custom color override");
    assert_eq!(
        [
            fmt.override_color.r,
            fmt.override_color.g,
            fmt.override_color.b
        ],
        [12, 234, 56]
    );
}

#[when("the user reopen the color dropdown")]
fn reopen_color_dropdown(world: &mut ApplicationWorld) {
    open_format_selector(world, 1);
}

#[then("a custom (12)(234)(56) entry is shown")]
fn custom_entry_shown_in_dropdown(world: &mut ApplicationWorld) {
    world.expect_text("(12)(234)(56)");
}

#[when("the user open Select again")]
fn open_select_again(world: &mut ApplicationWorld) {
    click_combo_item(world, "Select");
    world.pump(Vec::new());
}

#[then(
    "the first Custom colors swatch is green while the basic black swatch is initially highlighted"
)]
fn first_custom_green_basic_black_highlighted(world: &mut ApplicationWorld) {
    let custom_label = world.run_in_window(COLOR_WINDOW, "Customcolors");
    let swatch0 =
        diagnostics::pointer_pixels([custom_label.minimum[0] + 11., custom_label.maximum[1] + 14.]);
    let px = sample_framebuffer_rgb(world, swatch0);
    assert!(
        px[1] > 200 && px[0] < 40 && px[2] < 80,
        "expected custom swatch 0 green, got {px:?}"
    );
    let basic_label = world.run_in_window(COLOR_WINDOW, "Basiccolors");
    // Row 2, col 0 is BLACK_BASIC_INDEX (16).
    let black_center = diagnostics::pointer_pixels([
        basic_label.minimum[0] + 11.,
        basic_label.maximum[1] + 4. + 2. * 24. + 10.,
    ]);
    let black_px = sample_framebuffer_rgb(world, black_center);
    assert!(
        black_px[0] < 20 && black_px[1] < 20 && black_px[2] < 20,
        "expected black swatch, got {black_px:?}"
    );
}

#[when("the user select the first custom swatch and expand Define Custom Colors")]
fn select_first_custom_swatch_and_define(world: &mut ApplicationWorld) {
    let custom_label = world.run_in_window(COLOR_WINDOW, "Customcolors");
    let swatch0 =
        diagnostics::pointer_pixels([custom_label.minimum[0] + 11., custom_label.maximum[1] + 14.]);
    synthetic_click(world, swatch0);
    click_color_dialog_button(world, "Define Custom Colors");
    world.pump(Vec::new());
}

#[then("RGB 12, 234, 56 and Hue 88, Sat 217, Lum 118 are recalled")]
fn rgb_and_hsl_recalled(world: &mut ApplicationWorld) {
    assert_eq!(color_dialog_field_value(world, "Red"), "12");
    assert_eq!(color_dialog_field_value(world, "Green"), "234");
    assert_eq!(color_dialog_field_value(world, "Blue"), "56");
    preview_green_and_hsl_displayed(world);
}

// Scenario 09
#[when("the user enter RGB 12, 234, 56, add it to Custom Colors and click OK")]
fn enter_rgb_add_and_ok(world: &mut ApplicationWorld) {
    enter_rgb_12_234_56(world);
    click_add_to_custom_colors(world);
    click_ok_to_accept(world);
}

#[when("the user reopen Color Select and Define Custom Colors")]
fn reopen_color_select_and_define(world: &mut ApplicationWorld) {
    open_format_color_select_and_define(world);
}

#[when("the user press 0 to insert a leading zero in Hue")]
fn press_zero_leading_in_hue(world: &mut ApplicationWorld) {
    let label_run = world.run_in_window(COLOR_WINDOW, "Hue");
    let left_edge =
        diagnostics::pointer_pixels([label_run.minimum[0] - 66., label_run.center()[1]]);
    synthetic_click(world, left_edge);
    world.key(ViewportPhysicalKey::Home, false);
    world.type_text("0");
    world.pump(Vec::new());
}

#[then("Hue displays 088 and the preview remains green")]
fn hue_displays_088_preview_green(world: &mut ApplicationWorld) {
    assert_eq!(color_dialog_field_value(world, "Hue"), "088");
    let (_, _, preview_center) = color_dialog_spectrum_origin(world);
    let px = sample_framebuffer_rgb(world, diagnostics::pointer_pixels(preview_center));
    assert!(
        px[1] > 200 && px[0] < 40 && px[2] < 80,
        "expected green preview, got {px:?}"
    );
}

#[when("Ctrl+A selects Hue and 0 replaces it")]
fn ctrl_a_hue_replace_with_zero(world: &mut ApplicationWorld) {
    set_color_dialog_field(world, "Hue", "0");
}

#[then("Hue is 0 and RGB displays 235, 12, 12 with a red preview")]
fn hue_zero_rgb_red_preview(world: &mut ApplicationWorld) {
    assert_eq!(color_dialog_field_value(world, "Hue"), "0");
    assert_eq!(color_dialog_field_value(world, "Red"), "235");
    assert_eq!(color_dialog_field_value(world, "Green"), "12");
    assert_eq!(color_dialog_field_value(world, "Blue"), "12");
    let (_, _, preview_center) = color_dialog_spectrum_origin(world);
    let px = sample_framebuffer_rgb(world, diagnostics::pointer_pixels(preview_center));
    assert!(
        px[0] > 200 && px[1] < 40 && px[2] < 40,
        "expected red preview, got {px:?}"
    );
}

#[when("the user click Cancel and expand Format")]
fn click_cancel_and_expand_format(world: &mut ApplicationWorld) {
    click_color_dialog_button(world, "Cancel");
    world.pump(Vec::new());
    expand_format(world);
}

#[then("the selected segment still shows its accepted color (12)(234)(56)")]
fn selected_segment_still_shows_accepted_color(world: &mut ApplicationWorld) {
    let texts = format_selector_texts(world);
    assert_eq!(texts[1], "(12)(234)(56)");
}

// Scenario 10
#[when("the user expand Format and choose Default from the color dropdown")]
fn expand_format_and_choose_default_color(world: &mut ApplicationWorld) {
    open_format_selector(world, 1);
    click_combo_item(world, "Default");
    world.pump(Vec::new());
}

#[then("the color selector displays Default")]
fn color_selector_displays_default(world: &mut ApplicationWorld) {
    let texts = format_selector_texts(world);
    assert_eq!(texts[1], "Default");
}

#[then("the segment has the purple default appearance")]
fn segment_has_purple_default(world: &mut ApplicationWorld) {
    let (upper, _) = upper_and_lower_segments(world);
    assert!(
        world
            .edited_geometry()
            .entity_format(upper)
            .expect("upper")
            .is_none(),
        "expected custom override to be removed"
    );
    let default_rgb = default_geometry_rgb(world);
    assert_line_pixel_near_rgb(world, upper, default_rgb, "default upper segment");
}

#[then("the Ready status remains unchanged from the fixture's initial state")]
fn ready_status_unchanged(world: &mut ApplicationWorld) {
    world.expect_ready();
}
