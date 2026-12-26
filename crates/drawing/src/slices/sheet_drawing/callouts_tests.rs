// SPDX-License-Identifier: GPL-2.0-only
//! The parent view shows where its section and its detail come from.

use super::draw_callouts;
use crate::model::{DrawingBaseViewDefinition as View, DrawingSectionSpec};
use oblikovati_api::types::{BASE_VIEW_FRONT, BASE_VIEW_TOP, FROM_BASE_VIEW_STYLE};
use oblikovati_foundation::{SheetInk, SheetScene};
use serde_json::json;

fn front() -> View {
    View::new("Front", BASE_VIEW_FRONT, 1., [100., 150.]).unwrap()
}

fn drawn(child: View) -> SheetScene {
    let mut scene = SheetScene::empty("S", [420.0, 297.0]);
    let bounds = [("Front".to_owned(), [[90., 140.], [110., 160.]])];
    draw_callouts(&mut scene, &[front(), child], &bounds.into());
    scene
}

fn section(entire: bool) -> View {
    let spec = json!({"identifier": "K", "sketchName": "Cut", "showEntireLine": entire,
        "linePointsMm": [[5., -20.], [5., 20.]]});
    let spec: DrawingSectionSpec = serde_json::from_value(spec).unwrap();
    View::new_section("S", &front(), 1., FROM_BASE_VIEW_STYLE, [200., 150.], spec).unwrap()
}

fn has_point(scene: &SheetScene, at: [f64; 2]) -> bool {
    let mut points = scene.strokes.iter().flat_map(|(_, points)| points);
    points.any(|point| *point == at)
}

#[test]
fn a_projected_view_out_of_its_line_has_an_arrow_and_a_letter_at_its_parent() {
    let side = View::new("Side", BASE_VIEW_TOP, 1., [100., 220.]);
    let mut side = side.unwrap();
    side.parent_view = Some("Front".into());
    assert!(drawn(side.clone()).texts.is_empty(), "the view is in line");
    (side.alignment_broken, side.alignment_callout) = (true, Some("B".into()));
    let scene = drawn(side);
    assert_eq!(scene.texts[0].text, "B");
    assert!(has_point(&scene, [100., 164.]) && has_point(&scene, [100., 174.]));
}

#[test]
fn a_section_shows_its_line_two_arrows_and_two_letters_on_the_parent() {
    let scene = drawn(section(true));
    for at in [[105., 130.], [105., 170.], [115., 130.], [115., 170.]] {
        assert!(has_point(&scene, at), "{at:?} in {:?}", scene.strokes);
    }
    let letters: Vec<_> = scene.texts.iter().map(|text| text.text.as_str()).collect();
    assert_eq!(letters, ["K", "K"]);
    let short = drawn(section(false));
    assert!(short.strokes.len() < scene.strokes.len());
    assert!(has_point(&short, [105., 138.]) && has_point(&short, [105., 162.]));
}

#[test]
fn a_detail_shows_its_fence_and_its_letter_on_the_parent() {
    for (shape, on_fence) in [("circular", [115., 155.]), ("rectangular", [115., 151.])] {
        let spec = json!({"identifier": "B", "fenceShape": shape,
            "fenceCenterMm": [10., 5.], "fenceExtentsMm": [5., if shape == "circular" { 5. } else { 4. }]});
        let spec = serde_json::from_value(spec).unwrap();
        let (style, at) = (FROM_BASE_VIEW_STYLE, [250., 60.]);
        let view = View::new_detail("D", "Front", BASE_VIEW_FRONT, 2., style, at, spec, None);
        let scene = drawn(view.unwrap());
        // The arc starts beside the letter, thus its points are near this place and not on it.
        let gap = |at: &[f64; 2]| (at[0] - on_fence[0]).hypot(at[1] - on_fence[1]);
        let mut points = scene.strokes.iter().flat_map(|(_, points)| points);
        assert!(
            points.any(|at| gap(at) < 0.5),
            "{shape}: {:?}",
            scene.strokes
        );
        assert_eq!(scene.texts[0].text, "B");
    }
}

fn detail(connection: bool) -> View {
    let spec = json!({"identifier": "B", "fenceShape": "rectangular", "fullBoundary": true,
        "connectionLine": connection, "fenceCenterMm": [10., 0.], "fenceExtentsMm": [5., 4.]});
    let spec = serde_json::from_value(spec).unwrap();
    let (style, at) = (FROM_BASE_VIEW_STYLE, [250., 150.]);
    View::new_detail("D", "Front", BASE_VIEW_FRONT, 2., style, at, spec, None).unwrap()
}

#[test]
fn a_fence_is_open_at_its_letter() {
    let scene = drawn(detail(false));
    assert!(!has_point(&scene, [115., 154.]), "the corner is open");
    for at in [[113., 154.], [115., 152.], [105., 154.], [105., 146.]] {
        assert!(has_point(&scene, at), "{at:?} in {:?}", scene.strokes);
    }
}

#[test]
fn a_connection_line_goes_from_the_fence_to_the_boundary_of_the_detail() {
    let line = (SheetInk::Annotation, vec![[115., 150.], [240., 150.]]);
    assert!(drawn(detail(true)).strokes.contains(&line));
    assert!(!drawn(detail(false)).strokes.contains(&line));
}
