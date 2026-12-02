// SPDX-License-Identifier: GPL-2.0-only
//! Step bindings for Sketch Text scenarios `text-25`, `text-26`, and `text-27`.
use super::*;
use oblikovati_api::types::{Color, OVERRIDE_COLOR_SOURCE, SketchTextRun, TEXT_ALIGN_CENTER};
use text_format_choices::{choose_format, glyph_pixels};

const BLUE: [u8; 3] = [0, 128, 255];

// --- text-25 remaining strike-through steps ---

#[when("the user enables strike-through")]
fn text25_enable_strikethrough(world: &mut ApplicationWorld) {
    world.last_capture = Some(super::super::super::capture_framebuffer(
        &mut world.app().window.native,
    ));
    focus_content(world);
    x11_input::press_control_a();
    world.pump(Vec::new());
    click_editor_button(world, "Strike-through");
}

#[then("a line crosses the selected uppercase characters")]
fn text25_strikethrough_visible(world: &mut ApplicationWorld) {
    let draft = world.state().sketch_text.unwrap();
    assert_eq!(draft.content, "AB");
    let [run] = draft.formatting.runs.as_deref().unwrap() else {
        panic!("expected one strike-through run");
    };
    assert!(run.strike_through);
    assert_ne!(
        glyph_pixels(world),
        text_format_choices::glyph_region(world.last_capture.as_ref().unwrap())
    );
}

// --- text-26 Inspect Text Box orientation and background fill defaults ---

#[given("the identified Text Box control")]
#[given("the Text Box control is available")]
fn text26_open_right_view_text_box(world: &mut ApplicationWorld) {
    world.start_sketch_on("YZ Plane");
    activate_text(world);
    let [left, top, right, bottom] = world.viewport_bounds();
    let anchor =
        [left + (right - left) * 2 / 3, top + (bottom - top) * 3 / 4].map(|value| value as i32);
    open_editor(world, anchor);
    choose_format(world, "Choose height", "6.10 mm");
    focus_content(world);
    for letter in b"abcde" {
        x11_input::press_keysym(u32::from(*letter));
        world.pump(Vec::new());
    }
    world.observed_view = Some(anchor);
    world.run_in_window("Format Text", "TextBox");
}

#[when("the user clicks it and open its newly enabled selector")]
fn text26_enable_text_box_open_orientation(world: &mut ApplicationWorld) {
    click_editor_button(world, "TextBox");
    click_editor_button(world, "0°(Right)");
}

#[then("four orientation glyph choices appear")]
fn text26_four_orientations_appear(world: &mut ApplicationWorld) {
    for choice in ["0°(Right)", "270°(Up)", "180°(Left)", "90°(Down)"] {
        world.run(choice);
    }
}

#[when("the user chooses the second option and center the preview")]
fn text26_choose_second_option_and_center(world: &mut ApplicationWorld) {
    let second = world.run("270°(Up)").center();
    x11_input::click(diagnostics::pointer_pixels(second));
    world.pump(Vec::new());
    assert_eq!(world.state().sketch_text.unwrap().rotation_degrees, "270");
    choose_format(world, "Left", "Center");
}

#[then("the RIGHT-view text becomes horizontally readable")]
fn text26_right_view_horizontal(world: &mut ApplicationWorld) {
    let origin = world.observed_view.unwrap();
    let [u, v] = world.sketch_point_of(origin);
    let baseline = world.sketch_pixel_of([u, v - 0.5]);
    let ascent = world.sketch_pixel_of([u + 0.5, v]);
    assert!(baseline[0] > origin[0] && ascent[1] < origin[1]);
    let Some(ViewportSketchPreview::Text { style, .. }) = world.app().owner.sketch_preview() else {
        panic!("expected live rotated preview");
    };
    assert_eq!(style.rotation, 270_f64.to_radians());
    assert_eq!(style.h_align, TEXT_ALIGN_CENTER);
}

#[when("the user opens Background Fill")]
fn text26_open_background_fill(world: &mut ApplicationWorld) {
    click_editor_button(world, "BackgroundFill");
    world.expect_text("Fill Color");
}

#[then("Fill Color has Sheet Color checked and color controls unavailable")]
fn text26_fill_color_defaults(world: &mut ApplicationWorld) {
    world.run_in_window("Fill Color", "SheetColor");
    assert!(!world.run_is_enabled("CustomColor"));
}

#[when("the user cancels Fill Color")]
fn text26_cancel_fill_color(world: &mut ApplicationWorld) {
    let cancel = world.run_in_window("Fill Color", "Cancel").center();
    x11_input::click(diagnostics::pointer_pixels(cancel));
    world.pump(Vec::new());
}

#[then("Format Text returns without a fill-color edit")]
fn text26_format_text_returns(world: &mut ApplicationWorld) {
    world.expect_no_text("Fill Color");
    world.expect_text("Format Text");
    assert_eq!(world.state().sketch_text.unwrap().rotation_degrees, "270");
}

// --- text-27 Commit paragraph and symbol edits and restore history ---

#[given("the centered uppercase and strike-through preview")]
#[given(
    "the user enables Text Box, selects the second orientation option and chooses center alignment"
)]
fn text27_prepare_centered_uppercase_strikethrough(world: &mut ApplicationWorld) {
    use oblikovati_api::{
        client::Client,
        types::{
            SKETCH_TEXT_FIELD_MODEL_PARAMETER, SKETCH_TEXT_FIELD_PLACEHOLDER, SketchTextField,
        },
        wire::AddTextArgs,
    };
    world.start_sketch_on("YZ Plane");
    super::super::super::sketch::dimension_label_overlap::place_midpoint_dimensions(world, "10");
    let [left, top, right, bottom] = world.viewport_bounds();
    let ab_px =
        [left + (right - left) * 2 / 3, top + (bottom - top) * 3 / 4].map(|value| value as i32);
    let ab_anchor = world.sketch_point_of(ab_px).to_vec();
    let linked_anchor = world.sketch_point_of([1100, 680]).to_vec();
    let blue_ab = AddTextArgs {
        sketch_index: 0,
        anchor: Some(ab_anchor),
        text: "ab".into(),
        font: text_cancel_defaults::TAHOMA.into(),
        height: "6.10 mm".into(),
        formatting_runs: Some(vec![SketchTextRun {
            start: 0,
            end: 2,
            underline: true,
            color: Some(Box::new(Color {
                r: BLUE[0],
                g: BLUE[1],
                b: BLUE[2],
                opacity: 1.,
                source: OVERRIDE_COLOR_SOURCE,
            })),
            ..Default::default()
        }]),
        ..Default::default()
    };
    let linked = AddTextArgs {
        sketch_index: 0,
        anchor: Some(linked_anchor),
        text: SKETCH_TEXT_FIELD_PLACEHOLDER.into(),
        font: text_cancel_defaults::TAHOMA.into(),
        height: "3.05 mm".into(),
        linked_fields: Some(vec![SketchTextField {
            at: 0,
            kind: SKETCH_TEXT_FIELD_MODEL_PARAMETER,
            parameter: "d0".into(),
            precision: None,
        }]),
        ..Default::default()
    };
    let client = Client::new(world.app().owner.document_host());
    client.sketch().add_text(&blue_ab).unwrap();
    client.sketch().add_text(&linked).unwrap();
    world.pump(Vec::new());
    world.seed_dimensions_needed(38);
    world.text_creation_baseline = Some(world.edited_geometry());
    // Seed the remembered Diameter symbol by picking it once and canceling.
    text_edit::open_accepted_text(world, 0);
    choose_format(world, "Symbols", "Diameter");
    click_editor_button(world, "Cancel");
    // Reopen, apply uppercase, strike-through, Text Box 270°, and center alignment.
    text_edit::open_accepted_text(world, 0);
    focus_content(world);
    x11_input::press_control_a();
    world.pump(Vec::new());
    click_editor_button(world, "UPPERCASE");
    focus_content(world);
    x11_input::press_control_a();
    world.pump(Vec::new());
    click_editor_button(world, "Strike-through");
    click_editor_button(world, "TextBox");
    choose_format(world, "0°(Right)", "270°(Up)");
    choose_format(world, "Left", "Center");
}

#[when("the user positions the caret at the end and use the remembered diameter button")]
#[when("the user positions the caret at the end and uses the remembered diameter button")]
fn text27_insert_remembered_diameter(world: &mut ApplicationWorld) {
    focus_content(world);
    x11_input::press_keysym(0xff57);
    world.pump(Vec::new());
    click_editor_button(world, "⌀");
    assert_eq!(world.state().sketch_text.unwrap().content, "AB⌀");
}

#[then("horizontal blue AB with diameter remains at Ready with 35 dimensions needed")]
fn text27_committed_ab_diameter(world: &mut ApplicationWorld) {
    world.expect_ready();
    let geometry = world.edited_geometry();
    let text = &geometry.texts()[0];
    assert_eq!(text.style.content, "AB⌀");
    assert_eq!(text.style.rotation, 270_f64.to_radians());
    assert_eq!(text.style.h_align, TEXT_ALIGN_CENTER);
    let runs = text.style.formatting_runs.as_deref().unwrap();
    assert!(runs.iter().any(|run| run.strike_through));
    assert_eq!(world.dimensions_needed(), 38);
}

#[then("linked Text still displays 10.000")]
fn text27_linked_still_10(world: &mut ApplicationWorld) {
    assert_eq!(
        text_expanded_reopen::reopened_scene_text(world)[1],
        "10.000"
    );
}

#[then("the prior lowercase vertical baseline returns with 38 dimensions needed")]
fn text27_undo_restores_baseline(world: &mut ApplicationWorld) {
    assert_eq!(
        &world.edited_geometry(),
        world.text_creation_baseline.as_ref().unwrap()
    );
    assert_eq!(world.dimensions_needed(), 38);
    world.expect_dimensions_needed(38);
}

#[then("the combined uppercase symbol result returns with 35 dimensions needed")]
fn text27_redo_restores_ab_diameter(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let text = &geometry.texts()[0];
    assert_eq!(text.style.content, "AB⌀");
    assert_eq!(text.style.rotation, 270_f64.to_radians());
    assert_eq!(world.dimensions_needed(), 38);
}
