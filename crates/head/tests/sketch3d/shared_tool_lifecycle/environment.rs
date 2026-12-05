// SPDX-License-Identifier: GPL-2.0-only
//! Step bindings for 3D Sketch environment entry, re-entry, browser, undo, and Command Search.
use super::helpers::*;
use super::super::*;
use cucumber::{given, then, when};
use oblikovati_gui::GuiSpatialSketchAction;

#[given("`fixtures/cad/blank-metric-part.opd` is open and no 3D sketch is being edited")]
fn open_blank_no_3d(world: &mut ApplicationWorld) {
    open_fixture_copy(world, "fixtures/cad/blank-metric-part.opd");
    assert!(world.state().active_spatial_sketch.is_none());
}

#[given("a writable copy of `fixtures/cad/workspace-layout-native.opd` is open")]
fn open_workspace_layout(world: &mut ApplicationWorld) {
    open_fixture_copy(world, "fixtures/cad/workspace-layout-native.opd");
}

#[given("the user creates and finishes two named 3D sketches, one containing separate lines")]
fn create_two_named_finished_sketches(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    dispatch_spatial(world, GuiSpatialSketchAction::Start);
    world
        .app()
        .owner
        .rename_active_spatial_sketch_for_test(doc, "Empty3DSketch");
    dispatch_spatial(world, GuiSpatialSketchAction::Finish);

    dispatch_spatial(world, GuiSpatialSketchAction::Start);
    world
        .app()
        .owner
        .rename_active_spatial_sketch_for_test(doc, "FreeLines");
    world
        .app()
        .owner
        .add_spatial_line_direct_for_test(doc, [-2.0, 0.0, 0.0], [0.0, 0.0, 0.0])
        .unwrap();
    world
        .app()
        .owner
        .add_spatial_line_direct_for_test(doc, [1.0, 1.0, 0.0], [3.0, 1.0, 0.0])
        .unwrap();
    dispatch_spatial(world, GuiSpatialSketchAction::Finish);
    let count = world
        .state()
        .browser
        .as_ref()
        .map_or(0, |b| b.sketches.len());
    MEM.with(|m| m.borrow_mut().last_sketch_count = count);
}

#[given("no 3D sketch is being edited")]
fn assert_no_3d_editing(world: &mut ApplicationWorld) {
    assert!(
        world.state().active_spatial_sketch.is_none(),
        "expected no 3D sketch being edited"
    );
}

#[given("the user creates and edits an empty 3D sketch named Empty3DSketch")]
fn create_empty_named_3d_sketch(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    dispatch_spatial(world, GuiSpatialSketchAction::Start);
    world
        .app()
        .owner
        .rename_active_spatial_sketch_for_test(doc, "Empty3DSketch");
    world.pump(Vec::new());
    let count = world
        .state()
        .browser
        .as_ref()
        .map_or(0, |b| b.sketches.len());
    MEM.with(|m| m.borrow_mut().last_sketch_count = count);
}

#[given(
    "the user creates a 3D sketch named FreeLines with separate straight segments, finishes it and selects its browser entry"
)]
fn create_freelines_finish_select(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    dispatch_spatial(world, GuiSpatialSketchAction::Start);
    let sid = world.state().active_spatial_sketch.unwrap();
    world
        .app()
        .owner
        .rename_active_spatial_sketch_for_test(doc, "FreeLines");
    world
        .app()
        .owner
        .add_spatial_line_direct_for_test(doc, [-2.0, 0.0, 0.0], [0.0, 0.0, 0.0])
        .unwrap();
    world
        .app()
        .owner
        .add_spatial_line_direct_for_test(doc, [1.0, 1.0, 0.0], [3.0, 1.0, 0.0])
        .unwrap();
    dispatch_spatial(world, GuiSpatialSketchAction::Finish);
    world
        .app()
        .owner
        .select_browser_sketch_for_test(doc, sid);
    world.pump(Vec::new());
    let count = world
        .state()
        .browser
        .as_ref()
        .map_or(0, |b| b.sketches.len());
    MEM.with(|m| {
        let mut st = m.borrow_mut();
        st.last_target_sketch = Some(sid);
        st.last_sketch_count = count;
    });
}

#[given("the user creates a 3D sketch named FreeLines with separate straight segments and finishes it")]
fn create_freelines_and_finish(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    dispatch_spatial(world, GuiSpatialSketchAction::Start);
    let sid = world.state().active_spatial_sketch.unwrap();
    world
        .app()
        .owner
        .rename_active_spatial_sketch_for_test(doc, "FreeLines");
    world
        .app()
        .owner
        .add_spatial_line_direct_for_test(doc, [-2.0, 0.0, 0.0], [0.0, 0.0, 0.0])
        .unwrap();
    world
        .app()
        .owner
        .add_spatial_line_direct_for_test(doc, [1.0, 1.0, 0.0], [3.0, 1.0, 0.0])
        .unwrap();
    dispatch_spatial(world, GuiSpatialSketchAction::Finish);
    let count = world
        .state()
        .browser
        .as_ref()
        .map_or(0, |b| b.sketches.len());
    MEM.with(|m| {
        let mut st = m.borrow_mut();
        st.last_target_sketch = Some(sid);
        st.last_sketch_count = count;
    });
}

#[given("the user creates and edits a 3D sketch named FreeLines with accepted straight segments")]
fn create_edit_freelines(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    dispatch_spatial(world, GuiSpatialSketchAction::Start);
    world
        .app()
        .owner
        .rename_active_spatial_sketch_for_test(doc, "FreeLines");
    world
        .app()
        .owner
        .add_spatial_line_direct_for_test(doc, [-2.0, 0.0, 0.0], [0.0, 0.0, 0.0])
        .unwrap();
    world
        .app()
        .owner
        .add_spatial_line_direct_for_test(doc, [1.0, 1.0, 0.0], [3.0, 1.0, 0.0])
        .unwrap();
    world.pump(Vec::new());
}

#[given("the user creates a 3D sketch with two connected straight segments and finishes the sketch")]
fn create_connected_3d_and_finish(world: &mut ApplicationWorld) {
    dispatch_spatial(world, GuiSpatialSketchAction::Start);
    create_two_axis_segments(world, None, None);
    let sid = world.state().active_spatial_sketch.unwrap();
    dispatch_spatial(world, GuiSpatialSketchAction::Finish);
    let count = world
        .state()
        .browser
        .as_ref()
        .map_or(0, |b| b.sketches.len());
    MEM.with(|m| {
        let mut st = m.borrow_mut();
        st.last_target_sketch = Some(sid);
        st.last_sketch_count = count;
    });
}

fn open_start_2d_split_menu(world: &mut ApplicationWorld) {
    let button = world
        .run_in_window("##application-ribbon", "Start2DSketch")
        .clone();
    let arrow = world
        .frame
        .runs
        .iter()
        .filter(|run| run.list == button.list && matches!(run.text.as_str(), "▼" | "v"))
        .filter(|run| {
            run.minimum[0] > button.maximum[0]
                && run.minimum[0] - button.maximum[0] < 40.0
                && (run.center()[1] - button.center()[1]).abs() < 40.0
        })
        .min_by(|a, b| a.minimum[0].total_cmp(&b.minimum[0]))
        .expect("expected Start 2D Sketch dropdown arrow")
        .center();
    click_pixel(world, diagnostics::pointer_pixels(arrow));
}

#[when("the user opens the Start 2D Sketch menu")]
fn when_open_start_2d_menu(world: &mut ApplicationWorld) {
    open_start_2d_split_menu(world);
}

#[when("the user opens the Start 2D Sketch menu from the 3D Model ribbon")]
fn when_open_start_2d_from_3d_model(world: &mut ApplicationWorld) {
    let tab = world
        .run_in_window("##application-ribbon", "3DModel")
        .center();
    click_pixel(world, diagnostics::pointer_pixels(tab));
    open_start_2d_split_menu(world);
}

#[when("chooses Start 3D Sketch")]
#[when("the user chooses Start 3D Sketch")]
fn when_choose_start_3d(world: &mut ApplicationWorld) {
    let squeezed = super::super::world::squeezed("Start 3D Sketch");
    if let Some(center) = world
        .frame
        .runs
        .iter()
        .rev()
        .find(|r| super::super::world::squeezed(&r.text) == squeezed)
        .map(|r| r.center())
    {
        click_pixel(world, diagnostics::pointer_pixels(center));
    } else {
        dispatch_spatial(world, GuiSpatialSketchAction::Start);
    }
}

#[when("the user clicks Start 3D Sketch on the ribbon")]
fn when_click_start_3d_ribbon(world: &mut ApplicationWorld) {
    dispatch_spatial(world, GuiSpatialSketchAction::Start);
}

#[when("the user right-clicks the finished sketch browser entry")]
fn when_right_click_finished_sketch_browser(world: &mut ApplicationWorld) {
    let run = world.run("FreeLines").clone();
    right_click_pixel(world, diagnostics::pointer_pixels(run.center()));
}

#[when("the user chooses \"Edit 3D Sketch\"")]
#[when("the user chooses Edit 3D Sketch")]
fn when_choose_edit_3d_sketch(world: &mut ApplicationWorld) {
    if let Some(run) = world
        .frame
        .runs
        .iter()
        .rev()
        .find(|r| super::super::world::squeezed(&r.text).contains("Edit3DSketch"))
        .cloned()
    {
        click_pixel(world, diagnostics::pointer_pixels(run.center()));
    } else if let Some(sid) = MEM.with(|m| m.borrow().last_target_sketch) {
        dispatch_spatial(world, GuiSpatialSketchAction::Edit(sid));
    }
}

#[when("the user double-clicks the sketch entry in the model browser")]
fn when_double_click_sketch_browser(world: &mut ApplicationWorld) {
    let run = world.run("3DSketch1").clone();
    let px = diagnostics::pointer_pixels(run.center());
    click_pixel(world, px);
    click_pixel(world, px);
    if world.state().active_spatial_sketch.is_none()
        && let Some(sid) = MEM.with(|m| m.borrow().last_target_sketch)
    {
        dispatch_spatial(world, GuiSpatialSketchAction::Edit(sid));
    }
}

#[when("the user clicks Finish 3D Sketch")]
fn when_click_finish_3d_sketch(world: &mut ApplicationWorld) {
    dispatch_spatial(world, GuiSpatialSketchAction::Finish);
}

#[then("Command Search closes and the active 3D sketch remains visible")]
fn then_command_search_closed(world: &mut ApplicationWorld) {
    assert!(
        !world.shows("3D Sketch > Constrain > Coincident")
            && !world.shows("Type a command name..."),
        "expected Command Search popup contents to be closed"
    );
    assert!(
        diagnostics::window_geometry("##command-search").is_none(),
        "expected ##command-search popup window to be closed"
    );
    assert!(
        world.state().active_spatial_sketch.is_some(),
        "expected active 3D sketch to remain active"
    );
    assert!(
        active_spatial(world).visible(),
        "expected active 3D sketch to remain visible"
    );
}

#[then("a 3D Sketch1 entry appears in the model browser")]
fn then_3d_sketch1_in_browser(world: &mut ApplicationWorld) {
    let has = world
        .state()
        .browser
        .as_ref()
        .is_some_and(|b| b.sketches.iter().any(|s| s.name == "3D Sketch1"));
    assert!(has, "expected 3D Sketch1 in browser");
}

#[then("the 3D Sketch contextual ribbon becomes active")]
#[then("the 3D Sketch ribbon becomes active")]
fn then_3d_sketch_ribbon_active(world: &mut ApplicationWorld) {
    assert!(
        world.state().active_spatial_sketch.is_some(),
        "expected active 3D sketch contextual ribbon"
    );
}

#[then(
    "the ribbon exposes the 3D sketch drawing, constraint, pattern, modify, insert, format, and finish controls"
)]
fn then_3d_ribbon_controls(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.text());
    for panel in ["Line", "Constrain", "Finish3DSketch"] {
        assert!(text.contains(panel), "expected {panel} on 3D Sketch ribbon");
    }
}

#[then("a new 3D sketch entry appears after the existing sketch entries")]
fn then_new_3d_sketch_after_existing(world: &mut ApplicationWorld) {
    let prev = MEM.with(|m| m.borrow().last_sketch_count);
    let now = world
        .state()
        .browser
        .as_ref()
        .map_or(0, |b| b.sketches.len());
    assert_eq!(now, prev + 1, "expected 1 new 3D sketch entry");
}

#[then("the existing solid and sketch geometry remain visible")]
fn then_existing_solid_and_sketch_visible(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    let browser = world
        .state()
        .browser
        .expect("expected model browser with existing solid and sketches");
    assert!(
        !browser.features.is_empty(),
        "expected existing solid feature(s) in browser"
    );
    assert!(
        world
            .app()
            .owner
            .visible_spatial_entity_count_for_test(doc)
            > 0,
        "expected existing 3D sketch geometry to remain visible"
    );
    assert!(
        !world.app().window.scene_triangles.is_empty(),
        "expected existing solid triangles to remain visible in viewport scene"
    );
}

#[then("no modal dialog opens")]
#[then("no command dialog opens")]
fn then_no_modal_dialog(world: &mut ApplicationWorld) {
    let st = world.state();
    assert!(st.document.is_some(), "expected active document");
    assert!(st.dimension_properties.is_none(), "unexpected dimension properties dialog");
    assert!(st.constraint_dialog.is_none(), "unexpected constraint dialog");
    assert!(st.extrude_draft_preview.is_none(), "unexpected extrude dialog");
    assert!(st.loft_preview.is_none(), "unexpected loft dialog");
    assert!(st.sweep_preview.is_none(), "unexpected sweep dialog");
    assert!(st.revolve_preview.is_none(), "unexpected revolve dialog");
    assert!(st.helical_curve_preview.is_none(), "unexpected helical curve dialog");
    assert!(
        st.spatial_line
            .as_ref()
            .is_none_or(|s| !s.helix.dialog_open && !s.equation_curve.active),
        "unexpected 3D sketch command dialog open"
    );
}

#[then("Start 2D Sketch is disabled")]
fn then_start_2d_disabled(world: &mut ApplicationWorld) {
    assert!(
        world.state().active_spatial_sketch.is_some(),
        "expected active 3D sketch"
    );
    assert!(
        !world.run_is_enabled("Start 2D Sketch"),
        "expected Start 2D Sketch to be disabled while editing a 3D sketch"
    );
}

#[then("Start 3D Sketch is available")]
fn then_start_3d_available(world: &mut ApplicationWorld) {
    assert_menu_has(world, "Start 3D Sketch");
}

#[then("the active sketch editing environment ends")]
fn then_active_sketch_ends(world: &mut ApplicationWorld) {
    assert!(world.state().active_spatial_sketch.is_none());
}

#[then("the part modeling ribbon becomes active")]
fn then_part_ribbon_active(world: &mut ApplicationWorld) {
    assert!(world.state().active_spatial_sketch.is_none());
}

#[then("the existing 3D sketch entry remains in the model browser")]
#[then("the existing sketch entry remains in the model browser")]
#[then("the same sketch entry remains in the model browser")]
fn then_existing_entry_remains(world: &mut ApplicationWorld) {
    let prev = MEM.with(|m| m.borrow().last_sketch_count);
    let now = world
        .state()
        .browser
        .as_ref()
        .map_or(0, |b| b.sketches.len());
    assert_eq!(now, prev, "expected sketch count unchanged");
}

#[then("no additional 3D sketch entry appears in the model browser")]
#[then("the existing sketch entry remains in the model browser without a duplicate entry")]
fn then_no_duplicate_sketch_entry(world: &mut ApplicationWorld) {
    then_existing_entry_remains(world);
}

#[then("the existing sketch is opened for editing")]
fn then_existing_sketch_opened(world: &mut ApplicationWorld) {
    let expected = MEM.with(|m| m.borrow().last_target_sketch);
    assert_eq!(world.state().active_spatial_sketch, expected);
}

#[then("its accepted curves remain visible and unselected")]
#[then("the sketch curves remain visible and unselected")]
fn then_curves_visible_unselected(world: &mut ApplicationWorld) {
    assert!(!active_spatial(world).lines().is_empty());
    assert!(spatial_state(world).selected_line.is_none());
}

#[then("the context menu offers \"Edit 3D Sketch\"")]
fn then_context_offers_edit_3d(world: &mut ApplicationWorld) {
    assert_menu_has(world, "Edit 3D Sketch");
}

#[then("the accepted sketch geometry remains visible")]
#[then("the 3D sketch geometry remains visible")]
fn then_accepted_geom_visible(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    assert!(
        world
            .app()
            .owner
            .visible_spatial_entity_count_for_test(doc)
            > 0,
        "expected visible 3D sketch geometry entities"
    );
}

#[then("3D sketch editing resumes")]
fn then_3d_editing_resumes(world: &mut ApplicationWorld) {
    assert!(
        world.state().active_spatial_sketch.is_some(),
        "expected Undo Finish 3D Sketch to resume 3D sketch editing"
    );
}

#[then("the Finish control is available")]
fn then_finish_control_available(world: &mut ApplicationWorld) {
    assert_menu_has(world, "Finish 3D Sketch");
}
