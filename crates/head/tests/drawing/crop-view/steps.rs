// SPDX-License-Identifier: GPL-2.0-only
//! Live Wayland Cucumber step definitions for `features/drawing/crop-view/crop-view.feature`.
use super::drawing_base_view::helpers::*;
use super::*;
use cucumber::{given, then, when};
use oblikovati_model::drawing::{DrawingCropBoundary, DrawingViewSketchEntity};

mod helpers;
use helpers::*;

pub(in super::super) fn finish_drawing_sketch_if_open(world: &mut ApplicationWorld) -> bool {
    if window_geometry("Drawing Sketch").is_some() {
        click_label_in_window(world, "Drawing Sketch", "Finish Sketch");
        world.pump(Vec::new());
        return true;
    }
    false
}

#[given("the user places an aligned projected view beside the base view")]
fn given_place_aligned_projected_beside_base(world: &mut ApplicationWorld) {
    place_projected_beside_base(world);
}

#[when("I start Crop from Place Views with no view or sketch selected")]
fn when_start_crop_no_selection(world: &mut ApplicationWorld) {
    click_text_wayland(world, "Crop");
    world.pump(Vec::new());
}

#[then("the software prompts for the first rectangle corner")]
fn then_prompt_first_corner(world: &mut ApplicationWorld) {
    world.expect_text("first rectangle corner");
}

#[when("I click the first corner beside a portion of the view")]
fn when_click_first_corner(world: &mut ApplicationWorld) {
    let proj = projected_view(world);
    let [bmin, bmax] = view_bounds_mm(world, &proj.name);
    let first_mm = [bmin[0] - 4.0, bmax[1] + 4.0];
    let first_px = sheet_mm_to_pixels(world, first_mm);
    click_wayland(world, first_px);
    world.pump(Vec::new());
}

#[then("the software prompts for the second rectangle corner")]
fn then_prompt_second_corner(world: &mut ApplicationWorld) {
    world.expect_text("second rectangle corner");
}

#[when("I click the opposite corner so the rectangle encloses part of the view")]
fn when_click_opposite_corner(world: &mut ApplicationWorld) {
    let proj = projected_view(world);
    let [bmin, bmax] = view_bounds_mm(world, &proj.name);
    let second_mm = [bmin[0] + (bmax[0] - bmin[0]) * 0.55, bmin[1] - 4.0];
    let second_px = sheet_mm_to_pixels(world, second_mm);
    click_wayland(world, second_px);
    world.pump(Vec::new());
}

#[then("the command completes without a separate confirmation form")]
fn then_crop_completes_without_form(world: &mut ApplicationWorld) {
    assert!(
        window_geometry("Crop").is_none(),
        "expected Crop command to complete without a confirmation form"
    );
    let proj = projected_view(world);
    assert!(proj.crop.is_some(), "expected projected view to be cropped");
}

#[then("only the part of the selected view inside the rectangle is displayed")]
fn then_only_part_inside_rectangle_displayed(world: &mut ApplicationWorld) {
    let proj = projected_view(world);
    let crop = proj.crop.as_ref().expect("expected crop on projected view");
    let DrawingCropBoundary::Rectangular { min_mm, max_mm } = crop.boundary else {
        panic!(
            "expected rectangular crop boundary, got {:?}",
            crop.boundary
        );
    };
    let [bmin, bmax] = view_bounds_mm(world, &proj.name);
    let new_width = bmax[0] - bmin[0];
    let old_width = world.observed_counts.first().copied().unwrap_or(100_000) as f64 / 1000.0;
    assert!(
        new_width < old_width - 2.0,
        "expected cropped width ({new_width:.2}mm) < original ({old_width:.2}mm)"
    );
    let sheet_min_x = proj.center_x_mm + min_mm[0] - 0.1;
    let sheet_max_x = proj.center_x_mm + max_mm[0] + 0.1;
    let sheet_min_y = proj.center_y_mm + min_mm[1] - 0.1;
    let sheet_max_y = proj.center_y_mm + max_mm[1] + 0.1;
    let drawing_proj = active_projection(world);
    let view_lines: Vec<_> = drawing_proj
        .lines
        .iter()
        .filter(|l| l.view_name.as_deref() == Some(proj.name.as_str()))
        .collect();
    assert!(!view_lines.is_empty(), "expected visible clipped lines");
    for line in view_lines {
        for pt in &line.points {
            assert!(
                pt[0] >= sheet_min_x
                    && pt[0] <= sheet_max_x
                    && pt[1] >= sheet_min_y
                    && pt[1] <= sheet_max_y,
                "cropped line point {pt:?} fell outside [{sheet_min_x}, {sheet_max_x}] x [{sheet_min_y}, {sheet_max_y}]"
            );
        }
    }
}

#[then("a Crop entry appears beneath that view in the drawing browser")]
#[then("a Crop entry appears beneath the view in the drawing browser")]
fn then_crop_entry_in_browser(world: &mut ApplicationWorld) {
    let proj = projected_view(world);
    let crop = proj.crop.as_ref().expect("expected crop on projected view");
    let _ = browser_entry_pixels(world, &crop.name);
}

#[then("the other placed views remain visible")]
fn then_other_views_remain_visible(world: &mut ApplicationWorld) {
    let base = base_view(world);
    let drawing_proj = active_projection(world);
    assert!(
        drawing_proj.view_bounds_mm.contains_key(&base.name),
        "expected base view {} to remain visible",
        base.name
    );
    assert!(
        drawing_proj
            .lines
            .iter()
            .any(|l| l.view_name.as_deref() == Some(base.name.as_str())),
        "expected projected lines for base view {}",
        base.name
    );
}

#[given(
    "the user starts Crop, selects the projected view and places a rectangular boundary enclosing part of that view"
)]
fn given_place_rectangular_crop(world: &mut ApplicationWorld) {
    place_rectangular_crop_on_projected(world);
}

#[given("the drawing view has a rectangular crop")]
fn given_view_has_rectangular_crop(world: &mut ApplicationWorld) {
    let proj = projected_view(world);
    assert!(
        matches!(
            proj.crop.as_ref().map(|c| &c.boundary),
            Some(DrawingCropBoundary::Rectangular { .. })
        ),
        "expected projected view to have a rectangular crop"
    );
}

#[when("I open the context menu on its Crop browser entry")]
#[when("I reopen the context menu on the Crop entry")]
fn when_open_crop_context_menu(world: &mut ApplicationWorld) {
    right_click_browser_entry(world, "Crop");
}

#[then("the rectangular crop boundary is highlighted in green")]
fn then_crop_boundary_highlighted_green(world: &mut ApplicationWorld) {
    let proj = projected_view(world);
    assert!(
        has_green_highlight_near_crop(world, &proj.name),
        "expected green crop boundary highlight on projected view {}",
        proj.name
    );
}

#[then("the menu offers Repeat Crop, Display Crop Cut Lines and Edit View Annotation Style")]
fn then_crop_menu_offers_items(world: &mut ApplicationWorld) {
    world.expect_text("Repeat Crop");
    world.expect_text("Display Crop Cut Lines");
    world.expect_text("Edit View Annotation Style");
}

#[given("the user enables Display Crop Cut Lines on the Crop entry if it is not already enabled")]
fn given_enable_cut_lines_if_needed(world: &mut ApplicationWorld) {
    let proj = projected_view(world);
    let enabled = proj.crop.as_ref().is_some_and(|c| c.display_cut_lines);
    if !enabled {
        right_click_browser_entry(world, "Crop");
        click_text_wayland(world, "Display Crop Cut Lines");
        world.pump(Vec::new());
    }
}

#[given("Display Crop Cut Lines is checked in the Crop entry context menu")]
fn given_cut_lines_checked_in_menu(world: &mut ApplicationWorld) {
    right_click_browser_entry(world, "Crop");
    world.expect_text("Display Crop Cut Lines");
    let proj = projected_view(world);
    assert!(
        proj.crop.as_ref().is_some_and(|c| c.display_cut_lines),
        "expected Display Crop Cut Lines to be checked"
    );
}

#[when("I choose Display Crop Cut Lines")]
fn when_choose_display_crop_cut_lines(world: &mut ApplicationWorld) {
    click_text_wayland(world, "Display Crop Cut Lines");
    world.pump(Vec::new());
}

#[then("Display Crop Cut Lines is unchecked")]
fn then_cut_lines_unchecked(world: &mut ApplicationWorld) {
    world.expect_text("Display Crop Cut Lines");
    let proj = projected_view(world);
    assert!(
        proj.crop.as_ref().is_some_and(|c| !c.display_cut_lines),
        "expected Display Crop Cut Lines to be unchecked"
    );
}

#[then("the view remains cropped")]
fn then_view_remains_cropped(world: &mut ApplicationWorld) {
    let proj = projected_view(world);
    assert!(proj.crop.is_some(), "expected view to remain cropped");
    let drawing_proj = active_projection(world);
    assert!(
        drawing_proj
            .crop_boundaries
            .iter()
            .any(|b| b.view_name == proj.name),
        "expected crop boundary retained in projection"
    );
}

#[given(
    "the user creates a sketch owned by the projected view, draws one open line and finishes the sketch"
)]
fn given_create_open_line_view_sketch(world: &mut ApplicationWorld) {
    create_projected_view_sketch_with_line(world);
}

#[given("a drawing view has a view-owned sketch and no closed profile")]
fn given_view_has_open_sketch(world: &mut ApplicationWorld) {
    let proj = projected_view(world);
    assert!(
        proj.sketches.iter().any(|s| !s.has_closed_profile()),
        "expected view-owned sketch with no closed profile"
    );
}

#[when("I select that sketch in the drawing browser")]
#[when("I select the sketch in the drawing browser")]
fn when_select_view_sketch_in_browser(world: &mut ApplicationWorld) {
    let (_, drawing) = active_drawing(world);
    let sketch_name = drawing.sheets()[drawing.active_sheet()]
        .views
        .iter()
        .rev()
        .find_map(|v| v.sketches.last().map(|s| s.name.clone()))
        .expect("expected view-owned sketch on a drawing view");
    click_browser_entry(world, &sketch_name);
}

#[when("I start Crop")]
fn when_start_crop(world: &mut ApplicationWorld) {
    click_text_wayland(world, "Crop");
    world.pump(Vec::new());
}

#[then("an informational message says the view does not contain a sketch with a closed profile")]
fn then_no_closed_profile_message(world: &mut ApplicationWorld) {
    assert!(
        window_geometry("Crop").is_some(),
        "expected Crop informational message modal"
    );
    world.expect_text("does not contain a sketch with a closed profile");
}

#[given(
    "the user creates a sketch owned by the projected view, draws one circle enclosing part of the view and finishes the sketch"
)]
fn given_create_circular_view_sketch(world: &mut ApplicationWorld) {
    create_projected_view_sketch_with_circle(world);
}

#[given("a placed view has a finished view-owned sketch containing one closed circle")]
fn given_view_has_circular_sketch(world: &mut ApplicationWorld) {
    let proj = projected_view(world);
    assert!(
        proj.sketches.iter().any(|s| {
            s.entities
                .iter()
                .any(|e| matches!(e, DrawingViewSketchEntity::Circle { .. }))
        }),
        "expected view-owned sketch containing a closed circle"
    );
}

#[given("the circle encloses part of the view")]
fn given_circle_encloses_part(world: &mut ApplicationWorld) {
    let proj = projected_view(world);
    assert!(
        proj.sketches.iter().any(|s| matches!(
            s.closed_crop_boundary(),
            Some(DrawingCropBoundary::Circular { .. })
        )),
        "expected valid circular crop boundary"
    );
}

#[then("the view immediately displays only the portion inside the circle")]
fn then_view_displays_only_inside_circle(world: &mut ApplicationWorld) {
    let proj = projected_view(world);
    let crop = proj.crop.as_ref().expect("expected circular crop");
    let DrawingCropBoundary::Circular {
        center_mm,
        radius_mm,
    } = crop.boundary
    else {
        panic!("expected circular crop boundary, got {:?}", crop.boundary);
    };
    let cx = proj.center_x_mm + center_mm[0];
    let cy = proj.center_y_mm + center_mm[1];
    let drawing_proj = active_projection(world);
    let view_lines: Vec<_> = drawing_proj
        .lines
        .iter()
        .filter(|l| l.view_name.as_deref() == Some(proj.name.as_str()))
        .collect();
    assert!(!view_lines.is_empty(), "expected visible clipped lines");
    for line in view_lines {
        for pt in &line.points {
            let dist = (pt[0] - cx).hypot(pt[1] - cy);
            assert!(
                dist <= radius_mm + 0.15,
                "cropped point {pt:?} at dist {dist:.2} exceeded circle radius {radius_mm:.2}"
            );
        }
    }
}

#[then("the software prompts for another view or view sketch")]
fn then_prompts_another_view_or_sketch(world: &mut ApplicationWorld) {
    world.expect_text("view or view sketch");
}

#[given("the user selects that sketch in the browser and starts Crop")]
fn given_select_sketch_and_crop(world: &mut ApplicationWorld) {
    when_select_view_sketch_in_browser(world);
    when_start_crop(world);
}

#[given("a drawing view has a crop created from a circular view sketch")]
fn given_view_has_circular_sketch_crop(world: &mut ApplicationWorld) {
    let proj = projected_view(world);
    let crop = proj.crop.as_ref().expect("expected crop on projected view");
    assert!(
        matches!(crop.boundary, DrawingCropBoundary::Circular { .. })
            && crop.source_sketch.is_some(),
        "expected circular crop backed by a source sketch"
    );
}

#[when("I expand the Crop entry in the drawing browser")]
fn when_expand_crop_entry(world: &mut ApplicationWorld) {
    click_browser_entry(world, "Crop");
}

#[then("its source sketch appears beneath it")]
fn then_source_sketch_appears_beneath_crop(world: &mut ApplicationWorld) {
    let proj = projected_view(world);
    let source = proj
        .crop
        .as_ref()
        .and_then(|c| c.source_sketch.as_deref())
        .expect("expected crop source sketch");
    let _ = browser_entry_pixels(world, source);
}

#[when("I choose Edit from the sketch context menu")]
fn when_choose_edit_from_sketch_menu(world: &mut ApplicationWorld) {
    let proj = projected_view(world);
    let source = proj
        .crop
        .as_ref()
        .and_then(|c| c.source_sketch.as_deref())
        .expect("expected crop source sketch")
        .to_owned();
    right_click_browser_entry(world, &source);
    click_text_wayland(world, "Edit");
    world.pump(Vec::new());
}

#[then("the sketch environment opens and shows the circular boundary")]
fn then_sketch_environment_shows_circle(world: &mut ApplicationWorld) {
    assert!(
        window_geometry("Drawing Sketch").is_some(),
        "expected Drawing Sketch environment open"
    );
    world.expect_text("Circular boundary");
}

#[then("the drawing returns with the view still cropped")]
fn then_drawing_returns_still_cropped(world: &mut ApplicationWorld) {
    assert!(
        window_geometry("Drawing Sketch").is_none(),
        "expected Drawing Sketch environment closed"
    );
    let proj = projected_view(world);
    assert!(proj.crop.is_some(), "expected view still cropped");
}
