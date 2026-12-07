// SPDX-License-Identifier: GPL-2.0-only
//! Exercise the horizontal fixture's glyph controls with native input (#4158).
use super::super::ApplicationWorld;
use crate::HeadSketchWork;
use cucumber::{given, then, when};
#[cfg(not(target_os = "linux"))]
use oblikovati_viewport::ViewportPhysicalKey;

#[given(
    "a disposable copy of `fixtures/cad/constraint-settings/glyphs-and-dimension.opd` is open with Sketch1 being edited"
)]
fn open_glyphs_and_dimension_fixture(world: &mut ApplicationWorld) {
    super::constraint_settings_inference::open_disposable_sketch_fixture(
        world,
        "fixtures/cad/constraint-settings/glyphs-and-dimension.opd",
    );
    assert!(
        world.edited_geometry().lines().len() >= 2,
        "expected horizontal and vertical lines in fixture"
    );
}

#[given("the horizontal and vertical relation glyphs and 40 mm dimension annotation are visible")]
fn glyphs_and_dimension_visible(world: &mut ApplicationWorld) {
    world.expect_annotation("H");
    world.expect_annotation("V");
    let labels = world.app().owner.sketch_dimension_annotations().unwrap();
    assert!(
        labels.labels.iter().any(|item| item.text.contains("40")),
        "expected 40 mm dimension annotation, got {:?}",
        labels
            .labels
            .iter()
            .map(|item| &item.text)
            .collect::<Vec<_>>()
    );
    world.record_initial_sketch();
}

#[when("the user right-click the horizontal relation glyph and choose Hide")]
fn right_click_horizontal_hide(world: &mut ApplicationWorld) {
    choose_glyph_command(world, "Hide");
}

#[then("its glyph disappears and the line remains visible")]
fn horizontal_glyph_hidden_line_visible(world: &mut ApplicationWorld) {
    world.expect_no_annotation("H");
    world.expect_annotation("V");
    let witness = world.line_point(0, 0.25);
    assert_line_visible(world, witness);
}

#[when("the user press F8 for Show All Constraints")]
fn press_f8_show_all_constraints(world: &mut ApplicationWorld) {
    #[cfg(target_os = "linux")]
    {
        super::super::x11_input::focus_window();
        super::super::x11_input::press_keysym(0xffc5);
    }
    #[cfg(not(target_os = "linux"))]
    world.key(ViewportPhysicalKey::F8, false);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the horizontal and vertical relation glyphs are displayed")]
fn both_relation_glyphs_displayed(world: &mut ApplicationWorld) {
    world.expect_annotation("H");
    world.expect_annotation("V");
}

#[when("the user right-click the horizontal relation glyph and choose Hide All Constraints")]
fn right_click_horizontal_hide_all(world: &mut ApplicationWorld) {
    choose_glyph_command(world, "Hide All Constraints");
}

#[then("the displayed glyphs disappear across the sketch")]
fn all_glyphs_disappear(world: &mut ApplicationWorld) {
    world.expect_no_annotation("H");
    world.expect_no_annotation("V");
    assert!(
        world.app().owner.sketch_constraint_marks().is_empty(),
        "expected no displayed constraint glyphs"
    );
}

#[then("visible geometry and dimension annotations remain")]
fn geometry_and_dimensions_remain(world: &mut ApplicationWorld) {
    let current = world.edited_geometry();
    let witness = if let Some(observed) = world.observed_sketch.as_ref() {
        assert_eq!(&current, &observed.geometry);
        world.line_point(0, 0.25)
    } else {
        world.sketch_pixel_of([3.0, -0.75])
    };
    assert_line_visible(world, witness);
    let labels = world.app().owner.sketch_dimension_annotations().unwrap();
    assert!(
        labels.labels.iter().any(|item| item.text.contains("40")),
        "expected 40 mm dimension annotation to remain, got {:?}",
        labels
            .labels
            .iter()
            .map(|item| &item.text)
            .collect::<Vec<_>>()
    );
}

#[cfg(target_os = "linux")]
#[test]
fn horizontal_fixture_glyph_hide_show_and_hide_all_preserve_the_line() {
    let mut world = ApplicationWorld::new();
    open_horizontal_fixture(&mut world);
    let original = world.edited_geometry();
    let witness = world.line_point(0, 0.25);
    super::super::x11_input::focus_window();
    super::super::x11_input::press_keysym(0xffc5);
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.expect_annotation("H");
    choose_glyph_command(&mut world, "Hide");
    world.expect_no_annotation("H");
    assert_line_visible(&mut world, witness);
    super::super::x11_input::press_keysym(0xffc5);
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.expect_annotation("H");
    choose_glyph_command(&mut world, "Hide All Constraints");
    world.expect_no_annotation("H");
    assert_line_visible(&mut world, witness);
    assert_eq!(world.edited_geometry(), original);
    world.close();
}

#[cfg(target_os = "linux")]
fn open_horizontal_fixture(world: &mut ApplicationWorld) {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../test-utilities/fixtures/constraint-settings-line.opd");
    world.reopen_through_dialog(&path);
    world.pump(Vec::new());
    let row = world
        .frame
        .runs
        .iter()
        .find(|run| run.text.starts_with("[DOF"))
        .expect("expected saved sketch row")
        .center()
        .map(|value| value as i32);
    world.double_click(row);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

fn choose_glyph_command(world: &mut ApplicationWorld, command: &str) {
    #[cfg(target_os = "linux")]
    {
        super::super::x11_input::focus_window();
        super::super::x11_input::right_click(world.exact_run_center("H"));
        world.pump(Vec::new());
        world.pump(Vec::new());
        let position = super::super::diagnostics::pointer_pixels(world.run(command).center());
        super::super::x11_input::click(position);
        world.pump(Vec::new());
        world.pump(Vec::new());
    }
    #[cfg(not(target_os = "linux"))]
    {
        let center = world.exact_run_center("H");
        world.right_click(center);
        world.click_text(command);
        world.pump(Vec::new());
    }
}

fn assert_line_visible(world: &mut ApplicationWorld, point: [i32; 2]) {
    let state = world.state();
    let palette = state.theme.as_ref().expect("active theme").palette();
    let colors = [
        oblikovati_api::types::TOKEN_SKETCH_GEOMETRY,
        oblikovati_api::types::TOKEN_SKETCH_SELECTED,
    ];
    let expected = colors.map(|token| {
        let color = &palette[&token];
        [color.r, color.g, color.b]
    });
    let frame = super::super::super::capture_framebuffer(&mut world.app().window.native);
    let width = frame.extent[0] as i32;
    let matches = (-3..=3).any(|y| {
        (-3..=3).any(|x| {
            let offset = (((point[1] + y) * width + point[0] + x) * 4) as usize;
            expected.iter().any(|color| {
                let error: f32 = frame.rgba[offset..offset + 3]
                    .iter()
                    .zip(color)
                    .map(|(channel, target)| (f32::from(*channel) / 255. - target).powi(2))
                    .sum();
                error < 0.03
            })
        })
    });
    if !matches {
        world.save_capture("constraint-glyph-line-color-4158");
        let offset = ((point[1] * width + point[0]) * 4) as usize;
        panic!(
            "expected sketch geometry color {expected:?} near {point:?}; center pixel {:?}",
            &frame.rgba[offset..offset + 4]
        );
    }
}
