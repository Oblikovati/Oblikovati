// SPDX-License-Identifier: GPL-2.0-only
//! Scenarios `copy-23` through `copy-27` (multi-line copy, undo/redo, save/reopen, alias & invalid X recovery).
use super::{ApplicationWorld, copy_helpers as h, diagnostics};
use cucumber::{given, then, when};
use oblikovati_gui::GuiSketchCopyStage;
use oblikovati_viewport::ViewportPhysicalKey;

fn copy_pair_by_10mm_y(world: &mut ApplicationWorld) {
    h::open_copy(world);
    h::ensure_copy_options(world, false, false, false);
    let upper = world.sketch_pixel_of([0.0, 3.0]);
    let lower = world.sketch_pixel_of([0.0, -1.0]);
    world.sketch_click(upper);
    world.sketch_click(lower);
    assert_eq!(world.state().sketch_copy.expect("Copy").selection_count, 2);
    h::click_copy_base_point(world);
    let base = world.sketch_pixel_of([0.0, 0.0]);
    let target = world.sketch_pixel_of([0.0, 1.0]);
    world.sketch_click(base);
    world.sketch_click(target);
    assert_eq!(world.edited_geometry().lines().len(), 7);
}

// copy-23
#[given("Copy is open with Clipboard, Precise Input and optimization off")]
fn copy_open_all_options_off(world: &mut ApplicationWorld) {
    h::open_copy(world);
    h::ensure_copy_options(world, false, false, false);
}

#[when("the upper line and lower hourglass edge are selected with ordinary clicks")]
fn select_upper_and_lower_lines(world: &mut ApplicationWorld) {
    let upper = world.sketch_pixel_of([0.0, 3.0]);
    let lower = world.sketch_pixel_of([0.0, -1.0]);
    world.sketch_click(upper);
    world.sketch_click(lower);
    assert_eq!(world.state().sketch_copy.expect("Copy").selection_count, 2);
}

#[when("a base point and an endpoint 10 mm in the positive sketch Y direction are supplied")]
fn supply_base_and_10mm_y_endpoint(world: &mut ApplicationWorld) {
    h::click_copy_base_point(world);
    let base = world.sketch_pixel_of([0.0, 0.0]);
    let target = world.sketch_pixel_of([0.0, 1.0]);
    world.sketch_click(base);
    world.sketch_click(target);
}

#[then("copies of both lines appear and Copy continues requesting endpoints")]
fn both_line_copies_appear_and_copy_continues(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().lines().len(), 7);
    assert_eq!(
        world.state().sketch_copy.expect("Copy").stage,
        GuiSketchCopyStage::Target
    );
    world.expect_status("Copy: Select end point");
}

#[then("both copied lines remain beside the originals")]
#[then("both added lines return together")]
#[then("both isolated upper lines remain visible")]
fn both_copied_lines_remain(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.lines().len(), 7);
    let has_upper_copy = geometry.lines().iter().any(|line| {
        let a = geometry.point(line.endpoints[0]).expect("a").position;
        let b = geometry.point(line.endpoints[1]).expect("b").position;
        (a[1] - 4.0).abs() < 0.05 && (b[1] - 4.0).abs() < 0.05
    });
    assert!(has_upper_copy, "expected copied upper line near y=4.0");
}

#[then("the original connected hourglass retains its shape")]
#[then("the copied lower edge remains across the original hourglass")]
fn hourglass_shape_and_copied_lower_edge(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let has_lower_orig = geometry.lines().iter().any(|line| {
        let a = geometry.point(line.endpoints[0]).expect("a").position;
        let b = geometry.point(line.endpoints[1]).expect("b").position;
        (a[1] + 1.0).abs() < 0.05 && (b[1] + 1.0).abs() < 0.05
    });
    let has_lower_copy = geometry.lines().iter().any(|line| {
        let a = geometry.point(line.endpoints[0]).expect("a").position;
        let b = geometry.point(line.endpoints[1]).expect("b").position;
        a[1].abs() < 0.05 && b[1].abs() < 0.05
    });
    assert!(has_lower_orig, "expected original lower hourglass edge");
    assert!(
        has_lower_copy,
        "expected copied lower edge across hourglass"
    );
}

// copy-24
#[given(
    "the user copies the upper line and lower hourglass edge together by 10 mm in positive sketch Y and clicks Done in this session"
)]
#[given(
    "the user copies the upper line and lower hourglass edge together by 10 mm in positive sketch Y and clicks Done"
)]
fn copy_pair_and_done(world: &mut ApplicationWorld) {
    copy_pair_by_10mm_y(world);
    h::click_copy_done(world);
}

#[then("both added lines disappear while the original sources remain")]
fn both_added_lines_disappear(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().lines().len(), 5);
    h::assert_original_geometry(world);
}

// copy-25
#[given(
    "the user copies the upper line and lower hourglass edge together by 10 mm in positive sketch Y, clicks Done, then undoes and redoes the placement"
)]
fn copy_pair_done_undo_redo(world: &mut ApplicationWorld) {
    copy_pair_and_done(world);
    world.undo();
    assert_eq!(world.edited_geometry().lines().len(), 5);
    world.redo();
    assert_eq!(world.edited_geometry().lines().len(), 7);
}

#[when("the sketch is finished and its part is saved and closed")]
fn finish_save_and_close_part(world: &mut ApplicationWorld) {
    let doc = world.state().document.expect("open document");
    world
        .app()
        .owner
        .finish_sketch_edit()
        .expect("finish sketch");
    world.pump(Vec::new());
    oblikovati_api::client::Client::new(world.app().owner.document_host())
        .documents()
        .save(&oblikovati_api::wire::SaveDocumentArgs { document: doc })
        .expect("save part");
    world.pump(Vec::new());
    oblikovati_api::client::Client::new(world.app().owner.document_host())
        .documents()
        .close(&oblikovati_api::wire::CloseDocumentArgs {
            id: doc,
            force: true,
        })
        .expect("close part");
    world.pump(Vec::new());
}

#[when("the saved part is reopened and its sketch edited in the same session")]
fn reopen_saved_part_and_edit_sketch(world: &mut ApplicationWorld) {
    let path = h::LAST_SAVED_PATH
        .with(|slot| slot.borrow().clone())
        .expect("saved fixture path");
    let doc = world
        .app()
        .owner
        .document_host()
        .open_path(&path, true)
        .expect("reopen saved part");
    world.pump(Vec::new());
    let sketch_id = {
        let session = world
            .app()
            .owner
            .documents()
            .workspace()
            .session(doc)
            .expect("reopened session");
        session
            .snapshot()
            .sketches
            .sketches()
            .iter()
            .find(|s| s.name() == "Sketch1")
            .expect("Sketch1")
            .id()
    };
    world
        .app()
        .owner
        .begin_sketch_edit(doc, sketch_id)
        .expect("begin sketch edit");
    world.pump(Vec::new());
}

// copy-26
#[given(
    "the user starts Copy on an isolated upper line, enables precise X/Y input and accepts its base point"
)]
fn start_copy_upper_line_precise_base(world: &mut ApplicationWorld) {
    h::open_copy(world);
    h::ensure_copy_options(world, false, true, false);
    let upper = world.sketch_pixel_of([0.0, 3.0]);
    world.sketch_click(upper);
    h::click_copy_base_point(world);
    h::choose_precise_mode(world, "X and Y coordinate");
    h::set_reference_mode(world, "Relative");
    world.sketch_click(upper);
    assert_eq!(
        world.state().sketch_copy.expect("Copy").stage,
        GuiSketchCopyStage::Target
    );
}

#[when("q is pressed without focusing a coordinate field")]
fn press_q_unfocused(world: &mut ApplicationWorld) {
    world.type_text("q");
}

#[then("Command alias input shows Q instead of changing X")]
fn command_alias_shows_q(world: &mut ApplicationWorld) {
    assert_eq!(world.state().sketch_alias.as_deref(), Some("Q"));
    let text = world.window_text("Precise Input");
    assert!(!text.contains('q') && !text.contains('Q'), "{text:?}");
}

#[when("Backspace clears the alias and X is clicked and selected with Ctrl+A")]
fn backspace_and_focus_x(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::Backspace, false);
    assert_eq!(world.state().sketch_alias, None);
    world.click_precise_field("X");
    world.key(ViewportPhysicalKey::A, true);
}

#[when("q is pressed")]
fn press_q_in_x(world: &mut ApplicationWorld) {
    world.type_text("q");
}

#[then("X contains red q")]
fn x_contains_red_q(world: &mut ApplicationWorld) {
    let text = world.window_text("Precise Input");
    assert!(
        text.contains('q'),
        "expected 'q' in Precise Input: {text:?}"
    );
    let run = world.run_in_window("Precise Input", "q");
    assert!(
        run.color[0] > 200 && run.color[1] < 100,
        "expected red text for invalid X input, got {:?}",
        run.color
    );
}

#[then("Copy remains at endpoint entry without accepting another line")]
fn copy_remains_without_new_line(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().sketch_copy.expect("Copy").stage,
        GuiSketchCopyStage::Target
    );
    assert_eq!(world.edited_geometry().lines().len(), 7);
}

// copy-27
#[given(
    "the user copies the upper line and lower hourglass edge together by 10 mm in positive sketch Y, finishes the sketch and saves the part"
)]
fn copy_pair_finish_and_save(world: &mut ApplicationWorld) {
    let doc = world.state().document.expect("open document");
    copy_pair_and_done(world);
    world
        .app()
        .owner
        .finish_sketch_edit()
        .expect("finish sketch");
    world.pump(Vec::new());
    oblikovati_api::client::Client::new(world.app().owner.document_host())
        .documents()
        .save(&oblikovati_api::wire::SaveDocumentArgs { document: doc })
        .expect("save part");
    world.pump(Vec::new());
}

#[given(
    "the user edits the sketch, starts Copy on an isolated upper line, enables precise X/Y input and accepts its base point"
)]
fn edit_sketch_and_start_copy_upper(world: &mut ApplicationWorld) {
    let doc = world.state().document.expect("open doc");
    let sketch_id = {
        let session = world
            .app()
            .owner
            .documents()
            .workspace()
            .session(doc)
            .expect("session");
        session
            .snapshot()
            .sketches
            .sketches()
            .iter()
            .find(|s| s.name() == "Sketch1")
            .expect("Sketch1")
            .id()
    };
    world
        .app()
        .owner
        .begin_sketch_edit(doc, sketch_id)
        .expect("edit Sketch1");
    world.pump(Vec::new());
    start_copy_upper_line_precise_base(world);
}

#[given("the user focuses X, enters q and selects the red q")]
fn focus_x_enter_and_select_q(world: &mut ApplicationWorld) {
    world.click_precise_field("X");
    world.key(ViewportPhysicalKey::A, true);
    world.type_text("q");
    x_contains_red_q(world);
    world.key(ViewportPhysicalKey::A, true);
}

#[when("individual keys replace X with -5 and Y with 0")]
fn replace_x_minus5_y0(world: &mut ApplicationWorld) {
    world.type_text("-5");
    world.key(ViewportPhysicalKey::Tab, false);
    world.type_text("0");
}

#[then("the source remains and a new nearby line appears")]
fn source_remains_and_new_nearby_line(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().lines().len(), 8);
}

#[when("precise input is disabled and optimization enabled and Done clicked")]
fn disable_precise_enable_opt_and_done(world: &mut ApplicationWorld) {
    if world.state().sketch_move.is_some() {
        super::move_helpers::set_move_checkbox(world, "PreciseInput", false);
        super::move_helpers::set_move_checkbox(world, "OptimizeforSingleSelection", true);
        super::move_helpers::click_move_done(world);
        return;
    }
    if world.state().sketch_rotate.is_some() {
        super::rotate_helpers::set_rotate_checkbox(world, "PreciseInput", false);
        super::rotate_helpers::set_rotate_checkbox(world, "OptimizeforSingleSelection", true);
        super::rotate_helpers::click_rotate_done(world);
        return;
    }
    h::set_copy_checkbox(world, "PreciseInput", false);
    assert!(diagnostics::window_geometry("Precise Input").is_none());
    h::set_copy_checkbox(world, "OptimizeforSingleSelection", true);
    h::click_copy_done(world);
}

#[then("the temporary new line disappears and the saved source-pair fixture remains")]
fn temporary_line_disappears_pair_remains(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().lines().len(), 7);
    both_copied_lines_remain(world);
}
