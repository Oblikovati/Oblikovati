// SPDX-License-Identifier: GPL-2.0-only
//! Edit, scale-link, label-visibility, format-text, rename, and duplicate-identifier BDD steps for `detail-view.feature`.
use super::super::*;
use super::helpers::*;
use cucumber::{given, then, when};
use oblikovati_model::drawing::DetailFenceShape;
use oblikovati_viewport::ViewportPhysicalKey;

#[given(
    "the user starts Base View, selects `fixtures/cad/drawing-large-view/large-block.opd`, sets scale to 1:100 and places a second top base view"
)]
fn place_second_large_top_base_view(world: &mut ApplicationWorld) {
    place_top_base_view_from_fixture(
        world,
        "fixtures/cad/drawing-large-view/large-block.opd",
        Some("1:100"),
    );
}

#[given("the user uses that large-model view as the parent")]
fn select_large_model_parent(world: &mut ApplicationWorld) {
    let parent = nth_base_view(world, 1);
    assert!((parent.scale - 0.01).abs() < 1e-6);
}

#[given(
    "the user creates a rectangular detail on that parent and sets its independent scale to 1:50"
)]
fn create_rectangular_detail_1_50(world: &mut ApplicationWorld) {
    create_detail_on_parent(
        world,
        1,
        DetailFenceShape::Rectangular,
        Some("1:50"),
        [330., 120.],
    );
}

#[given("a parent view uses scale 1 to 100")]
fn verify_parent_scale_1_100(world: &mut ApplicationWorld) {
    let parent = nth_base_view(world, 1);
    assert!((parent.scale - 0.01).abs() < 1e-6);
}

#[given("its rectangular detail uses an independent scale of 1 to 50")]
fn verify_detail_scale_1_50(world: &mut ApplicationWorld) {
    let detail = detail_views(world).pop().expect("detail view");
    assert!((detail.scale - 0.02).abs() < 1e-6);
    let proj = active_projection(world);
    let bounds = proj
        .view_bounds_mm
        .get(&detail.name)
        .expect("detail bounds");
    let span = (bounds[1][0] - bounds[0][0]).hypot(bounds[1][1] - bounds[0][1]);
    world.observed_counts.push((span * 1000.) as usize);
}

#[when("I open the detail in the Drawing View editor")]
#[when("I open the detail view in the Drawing View editor")]
fn open_last_detail_in_editor(world: &mut ApplicationWorld) {
    let detail = detail_views(world).pop().expect("detail view");
    let id = detail.display_identifier().to_owned();
    double_click_browser_entry(world, &id);
    assert!(
        window_geometry("Drawing View").is_some(),
        "expected Drawing View editor open"
    );
}

#[when("I check its scale link to the parent")]
fn check_scale_from_base(world: &mut ApplicationWorld) {
    click_label_in_window(world, "Drawing View", "Scale from Base");
    world.pump(Vec::new());
}

#[then("the scale field shows 1 to 100 and is disabled")]
fn verify_scale_1_100_disabled(world: &mut ApplicationWorld) {
    world.expect_text("1:100");
    // Clicking the disabled scale combo should not open scale preset choices like "1:4".
    click_label_in_window(world, "Drawing View", "1:100");
    world.pump(Vec::new());
    world.expect_no_text("1:4");
}

#[when("I confirm the editor")]
fn confirm_drawing_view_editor(world: &mut ApplicationWorld) {
    click_label_in_window(world, "Drawing View", "OK");
    world.pump(Vec::new());
}

#[then("the detail is smaller and its label shows scale 1 to 100")]
fn verify_detail_smaller_1_100(world: &mut ApplicationWorld) {
    let before = world.observed_counts.pop().unwrap_or(0) as f64 / 1000.;
    let detail = detail_views(world).pop().expect("detail view");
    assert!((detail.scale - 0.01).abs() < 1e-6);
    let proj = active_projection(world);
    let bounds = proj
        .view_bounds_mm
        .get(&detail.name)
        .expect("detail bounds");
    let after = (bounds[1][0] - bounds[0][0]).hypot(bounds[1][1] - bounds[0][1]);
    assert!(
        after < before * 0.75,
        "expected linked 1:100 detail span ({after}) smaller than 1:50 span ({before})"
    );
    world.expect_text("SCALE 1:100");
}

#[then("the parent view remains visible")]
fn verify_parent_remains_visible(world: &mut ApplicationWorld) {
    let parent = nth_base_view(world, 1);
    let proj = active_projection(world);
    assert!(proj.view_bounds_mm.contains_key(&parent.name));
}

#[given("the user ensures the detail label is visible")]
#[given("a placed detail view has a visible identifier and scale label")]
fn verify_detail_label_visible(world: &mut ApplicationWorld) {
    let detail = detail_views(world).pop().expect("detail view");
    assert!(detail.show_label());
    world.expect_text(&detail.label());
}

#[when("I turn off its label visibility control")]
fn turn_off_label_visibility(world: &mut ApplicationWorld) {
    click_label_in_window(world, "Drawing View", "Toggle Label Visibility");
    world.pump(Vec::new());
}

#[then("the identifier and scale label beneath the detail disappear")]
fn verify_detail_label_disappeared(world: &mut ApplicationWorld) {
    let detail = detail_views(world).pop().expect("detail view");
    assert!(!detail.show_label());
    world.expect_no_text("DETAIL A  SCALE");
}

#[then("the detail geometry remains visible")]
fn verify_detail_geometry_visible(world: &mut ApplicationWorld) {
    let detail = detail_views(world).pop().expect("detail view");
    let proj = active_projection(world);
    assert!(proj.view_bounds_mm.contains_key(&detail.name));
}

#[then("the lettered fence remains visible on the parent")]
fn verify_lettered_fence_visible(world: &mut ApplicationWorld) {
    let detail = detail_views(world).pop().expect("detail view");
    world.expect_text(detail.display_identifier());
}

#[given(
    "the user starts Detail, selects the base view, chooses a rectangular fence around part of the parent geometry and places the detail to the right of the parent"
)]
fn place_rectangular_detail_right(world: &mut ApplicationWorld) {
    create_detail_on_parent(world, 0, DetailFenceShape::Rectangular, None, [320., 180.]);
}

#[given("the user edits the detail, turns off label visibility and confirms")]
fn edit_detail_hide_label_confirm(world: &mut ApplicationWorld) {
    open_last_detail_in_editor(world);
    turn_off_label_visibility(world);
    confirm_drawing_view_editor(world);
}

#[given("a drawing sheet contains a placed rectangular detail view with its label hidden")]
fn verify_hidden_rectangular_detail(world: &mut ApplicationWorld) {
    let detail = detail_views(world).pop().expect("detail view");
    assert_eq!(
        detail.detail.as_ref().expect("spec").fence_shape,
        DetailFenceShape::Rectangular
    );
    assert!(!detail.show_label());
}

#[when("I choose the label formatting control")]
fn choose_label_formatting_control(world: &mut ApplicationWorld) {
    click_label_in_window(world, "Drawing View", "Edit View Label");
    world.pump(Vec::new());
}

#[then("a separate Format Text dialog opens")]
fn verify_format_text_dialog_opens(_world: &mut ApplicationWorld) {
    assert!(
        window_geometry("Format Text").is_some(),
        "expected Format Text dialog to open"
    );
}

#[then("it shows a text editing area with view identifier and parent sheet reference fields")]
fn verify_format_text_detail_fields(world: &mut ApplicationWorld) {
    world.expect_text("<VIEW>");
    world.expect_text("<PARENT SHEET>");
}

#[then("it offers font, size, emphasis and alignment controls")]
fn verify_format_text_style_controls(world: &mut ApplicationWorld) {
    world.expect_text("Font");
    world.expect_text("Size");
    world.expect_text("Bold");
    world.expect_text("Italic");
    world.expect_text("Underline");
    world.expect_text("Justification");
}

#[then("it shows Type, Source, Property and Precision selectors")]
fn verify_format_text_property_selectors(world: &mut ApplicationWorld) {
    world.expect_text("Type");
    world.expect_text("Source");
    world.expect_text("Property");
    world.expect_text("Precision");
}

#[when("I press Escape in Format Text")]
fn press_escape_in_format_text(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::Escape, false);
    world.pump(Vec::new());
}

#[then("the Format Text dialog closes")]
fn verify_format_text_closed(_world: &mut ApplicationWorld) {
    assert!(window_geometry("Format Text").is_none());
}

#[then("the Drawing View editor remains open")]
fn verify_drawing_view_editor_open(_world: &mut ApplicationWorld) {
    assert!(window_geometry("Drawing View").is_some());
}

#[then("the hidden detail label remains hidden")]
fn verify_hidden_label_remains_hidden(world: &mut ApplicationWorld) {
    let detail = detail_views(world).pop().expect("detail view");
    assert!(!detail.show_label());
}

#[given(
    "the user edits the detail, sets its identifier to D, turns off label visibility and confirms"
)]
fn edit_detail_set_d_hide_label(world: &mut ApplicationWorld) {
    open_last_detail_in_editor(world);
    edit_identifier_field(world, "Drawing View", "D");
    turn_off_label_visibility(world);
    confirm_drawing_view_editor(world);
}

#[given(expr = "a placed rectangular detail view has identifier {string} and a hidden label")]
fn verify_rect_detail_id_and_hidden(world: &mut ApplicationWorld, id: String) {
    let detail = detail_views(world).pop().expect("detail view");
    assert_eq!(detail.display_identifier(), id);
    assert!(!detail.show_label());
}

#[when(expr = "I change the view identifier to {string}")]
fn change_view_identifier(world: &mut ApplicationWorld, id: String) {
    edit_identifier_field(world, "Drawing View", &id);
}

#[when("I turn on label visibility")]
fn turn_on_label_visibility(world: &mut ApplicationWorld) {
    click_label_in_window(world, "Drawing View", "Toggle Label Visibility");
    world.pump(Vec::new());
}

#[then(expr = "the parent fence callout shows {string}")]
fn verify_parent_fence_callout(world: &mut ApplicationWorld, id: String) {
    let detail = detail_views(world).pop().expect("detail view");
    assert_eq!(detail.display_identifier(), id);
    world.expect_text(&id);
}

#[then(expr = "the detail view label shows {string} and its scale")]
fn verify_detail_view_label_and_scale(world: &mut ApplicationWorld, prefix: String) {
    let detail = detail_views(world).pop().expect("detail view");
    let label = detail.label();
    assert!(
        label.contains(&prefix) && label.contains("SCALE"),
        "expected {label:?} to contain {prefix:?} and SCALE"
    );
    world.expect_text(&label);
}

#[then(expr = "the detail view browser entry shows {string}")]
fn verify_detail_browser_shows(world: &mut ApplicationWorld, id: String) {
    world.expect_text(&id);
}

#[then("the clipped detail geometry remains in place")]
fn verify_clipped_detail_in_place(world: &mut ApplicationWorld) {
    let detail = detail_views(world).pop().expect("detail view");
    let proj = active_projection(world);
    assert!(proj.view_bounds_mm.contains_key(&detail.name));
}

#[given("the user edits the circular detail and sets its identifier to C")]
fn edit_circular_detail_to_c(world: &mut ApplicationWorld) {
    open_last_detail_in_editor(world);
    edit_identifier_field(world, "Drawing View", "C");
    confirm_drawing_view_editor(world);
}

#[given(
    "the user creates a second detail on the parent with a rectangular fence and sets its identifier to E"
)]
fn create_second_rect_detail_e(world: &mut ApplicationWorld) {
    create_detail_on_parent(world, 0, DetailFenceShape::Rectangular, None, [330., 80.]);
    open_last_detail_in_editor(world);
    edit_identifier_field(world, "Drawing View", "E");
    confirm_drawing_view_editor(world);
}

#[given(expr = "a drawing sheet contains a circular detail view named {string}")]
fn verify_circular_detail_named(world: &mut ApplicationWorld, name: String) {
    let details = detail_views(world);
    assert!(details.iter().any(|d| {
        d.display_identifier() == name
            && d.detail
                .as_ref()
                .is_some_and(|s| s.fence_shape == DetailFenceShape::Circular)
    }));
}

#[given(expr = "the sheet contains a separate rectangular detail view named {string}")]
fn verify_rect_detail_named(world: &mut ApplicationWorld, name: String) {
    let details = detail_views(world);
    assert!(details.iter().any(|d| {
        d.display_identifier() == name
            && d.detail
                .as_ref()
                .is_some_and(|s| s.fence_shape == DetailFenceShape::Rectangular)
    }));
}

#[when(expr = "I edit the rectangular detail view identifier to {string}")]
fn edit_rect_detail_identifier(world: &mut ApplicationWorld, new_id: String) {
    let rect = detail_views(world)
        .into_iter()
        .find(|d| {
            d.detail
                .as_ref()
                .is_some_and(|s| s.fence_shape == DetailFenceShape::Rectangular)
        })
        .expect("rectangular detail view");
    double_click_browser_entry(world, rect.display_identifier());
    edit_identifier_field(world, "Drawing View", &new_id);
}

#[then("the editor closes without a visible duplicate-name warning")]
fn verify_editor_closes_without_warning(world: &mut ApplicationWorld) {
    assert!(window_geometry("Drawing View").is_none());
    world.expect_no_text("duplicate");
    world.expect_no_text("already");
}

#[then(expr = "both detail view labels show identifier {string}")]
fn verify_both_detail_labels(world: &mut ApplicationWorld, id: String) {
    let details = detail_views(world);
    assert_eq!(details.len(), 2);
    for detail in &details {
        assert_eq!(detail.display_identifier(), id);
        assert!(detail.label().contains(&format!("DETAIL {id}")));
    }
}

#[then(expr = "both parent fence callouts show identifier {string}")]
fn verify_both_fence_callouts(world: &mut ApplicationWorld, id: String) {
    let details = detail_views(world);
    assert_eq!(details.len(), 2);
    assert!(details.iter().all(|d| d.display_identifier() == id));
}

#[then("the browser retains separate entries for both details")]
fn verify_browser_retains_two_details(world: &mut ApplicationWorld) {
    let details = detail_views(world);
    assert_eq!(details.len(), 2);
    assert_ne!(details[0].name, details[1].name);
}
