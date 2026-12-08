// SPDX-License-Identifier: GPL-2.0-only
use super::super::distance_editor::dimension_pick::{
    open_dimension_package, open_rectangle_preview,
};
use super::super::viewport_interaction::click_at;
use super::{ApplicationWorld, apply_next::click_settled, feature_count};

#[test]
fn native_clear_and_repick_an_extrude_profile_without_reusing_a_stale_hit() {
    let mut world = ApplicationWorld::new();
    open_dimension_package(
        &mut world,
        include_bytes!(
            "../../../../../test-utilities/fixtures/extrusion/extrusion-dimension-pick.opd"
        ),
    );
    open_rectangle_preview(&mut world);
    let generation = world.state().document_generation;
    for (expected, point) in [(1, [3., 0., 0.]), (0, [1., 0.4, 0.])] {
        click_settled(&mut world, "Clear");
        world.run_in_window("Extrude", "SelectProfile");
        assert!(!world.state().extrude_preview_active);
        assert!(world.state().extrude_draft_preview.is_none());
        assert!(!world.run_is_enabled("OK"));
        assert!(world.state().browser.unwrap().sketches[0].visible);

        let pixel = world.app().window.native.view.model_pixel(point).unwrap();
        world.hover(pixel);
        click_at(&mut world, pixel);
        world.pump(Vec::new());
        let state = world.state();
        let preview = state.extrude_draft_preview.expect("repicked profile");
        assert_eq!(preview.profile, expected);
        assert_eq!(preview.distance, "10.00 mm");
        assert_eq!(state.document_generation, generation);
        assert!(state.undo_labels.is_empty());
        assert_eq!(feature_count(&mut world), 0);
        assert!(world.run_is_enabled("OK"));
    }
}

fn ctrl_click_at(world: &mut ApplicationWorld, position: [i32; 2]) {
    use oblikovati_viewport::{ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers};
    let modifiers = ViewportModifiers {
        control: true,
        ..Default::default()
    };
    world.pump(vec![
        ViewportEvent::Input(ViewportInput::Motion {
            position,
            modifiers,
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Left,
            pressed: true,
            position,
            modifiers,
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Left,
            pressed: false,
            position,
            modifiers,
        }),
    ]);
    world.pump(Vec::new());
}

#[test]
fn native_viewport_select_and_toggle_single_and_multi_region_extrude_profiles() {
    let mut world = ApplicationWorld::new();
    open_dimension_package(
        &mut world,
        include_bytes!(
            "../../../../../test-utilities/fixtures/extrusion/extrusion-dimension-pick.opd"
        ),
    );
    open_rectangle_preview(&mut world);
    let rect_px = world
        .app()
        .window
        .native
        .view
        .model_pixel([1., 0.4, 0.])
        .unwrap();
    let circle_px = world
        .app()
        .window
        .native
        .view
        .model_pixel([3., 0., 0.])
        .unwrap();

    // Single-region toggle off -> awaits pick -> click reselects.
    ctrl_click_at(&mut world, rect_px);
    assert!(world.state().extrude_draft_preview.is_none());
    assert!(!world.run_is_enabled("OK"));

    world.hover(rect_px);
    click_at(&mut world, rect_px);
    world.pump(Vec::new());
    let single = world
        .state()
        .extrude_draft_preview
        .expect("reselected single profile");
    assert_eq!(single.profile, 0);
    assert!(single.additional_profiles.is_empty());

    // Multi-region: click circle to add second profile, then Ctrl-click rect to toggle it off.
    world.hover(circle_px);
    click_at(&mut world, circle_px);
    world.pump(Vec::new());
    let multi = world
        .state()
        .extrude_draft_preview
        .expect("multi-region preview");
    assert_eq!(multi.profile, 0);
    assert_eq!(multi.additional_profiles, vec![1]);

    ctrl_click_at(&mut world, rect_px);
    let promoted = world
        .state()
        .extrude_draft_preview
        .expect("promoted second profile");
    assert_eq!(promoted.profile, 1);
    assert!(promoted.additional_profiles.is_empty());

    // Cancel clears preview without creating a feature.
    click_settled(&mut world, "Cancel");
    assert!(world.state().extrude_draft_preview.is_none());
    assert_eq!(feature_count(&mut world), 0);
}
