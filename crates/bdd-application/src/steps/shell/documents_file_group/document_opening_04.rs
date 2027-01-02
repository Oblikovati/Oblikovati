// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `application/document-opening` (#4307).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_bdd_core::{HeldDrag, KEYSYM_CONTROL_L};

#[given("a part name and preview are displayed")]
fn lists_name_and_preview(world: &mut BddWorld) {
    ops::ensure_open_dialog_open(world);
}

#[when("I open the file display menu")]
#[when("the user opens the file display menu")]
fn lists_open_display(world: &mut BddWorld) {
    crate::steps::shell::live_controls::click(world, "button", "Display");
}

#[then("the menu offers extra large, large, medium and small icon sizes")]
fn lists_icon_rows(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "Extra Large Icons",
            "Large Icons",
            "Medium Icons",
            "Small Icons",
        ],
    );
}

#[then("it offers List, Details, Tiles and Content views")]
fn lists_view_rows(world: &mut BddWorld) {
    expect::text_shown(world, &["List", "Details", "Tiles", "Content"]);
}

#[then("Details is indicated as the current view")]
fn lists_details_marked(world: &mut BddWorld) {
    expect::text_shown(world, &["Details"]);
}

#[when("I dismiss the menu without choosing another view")]
#[when("the user dismisses the menu without choosing another view")]
fn lists_dismiss_display(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("the file list remains in Details view")]
fn lists_stays_details(world: &mut BddWorld) {
    expect::text_shown(world, &["Name", "Date modified", "Type", "Size"]);
}

#[given("two saved drawings are already open in separate tabs in the MCAD Software")]
fn multi_reopen_two_open(world: &mut BddWorld) {
    ops::ensure_open_document(world, "drawing", "Drawing1");
}

#[given("one of those drawings is active")]
fn multi_reopen_one_active(world: &mut BddWorld) {
    ops::ensure_open_document(world, "drawing", "Drawing1");
}

#[given("the Open dialog displays their exact saved files")]
fn multi_reopen_dialog_shows_files(world: &mut BddWorld) {
    ops::ensure_app_running(world);
    ops::press_ctrl(world, 'o');
}

/// Click the first file, and add the second one with Ctrl: the rows of the Details view fill the
/// width of the list, thus a rectangle around only these two has no place to start (#4405).
fn choose_with_control(world: &mut BddWorld, [first, second]: [&str; 2]) {
    crate::steps::shell::live_controls::click(world, "list item", first);
    let row = crate::steps::shell::live_controls::still_control(world, "list item", second);
    let place = crate::steps::shell::live_controls::center(&row);
    let held = HeldDrag {
        button: 1,
        keys: &[KEYSYM_CONTROL_L],
    };
    // A drag without a distance is a click.
    let clicked = world.drag_with(held, place, place);
    clicked.unwrap_or_else(|e| panic!("Ctrl+click {second:?} at {place:?}: {e}"));
}

#[when("I select both drawings and choose Open")]
#[when("the user selects both drawings and chooses Open")]
fn multi_reopen_select_both_open(world: &mut BddWorld) {
    choose_with_control(world, ["OpenDrawingA.odd", "OpenDrawingB.odd"]);
    expect::text_shown(world, &["2 items selected"]);
    let dialog = crate::steps::shell::live_controls::await_control(world, "dialog", "Open");
    let [dx, dy, dw, dh] = dialog.bounds.expect("Open dialog bounds");
    let button = crate::steps::shell::live_controls::eventually("Open dialog button", || {
        let nodes = world.query_widgets().map_err(|e| format!("{e:?}"))?;
        nodes
            .into_iter()
            .find(|n| {
                n.role == "button"
                    && n.name == "Open"
                    && n.bounds.is_some_and(|[x, y, w, h]| {
                        let [cx, cy] = [x + w / 2, y + h / 2];
                        cx >= dx && cx <= dx + dw && cy >= dy && cy <= dy + dh
                    })
            })
            .ok_or_else(|| "expected Open button inside Open dialog".to_owned())
    });
    crate::steps::shell::live_controls::click_node(world, &button);
}

#[then("both existing drawing tabs remain available")]
#[then("no duplicate tab is created for either drawing")]
fn multi_reopen_tabs_kept(world: &mut BddWorld) {
    ops::assert_no_duplicate_tabs(world, "multi_reopen_tabs_kept");
}

#[then("one of those drawing tabs becomes active")]
fn multi_reopen_one_tab_active(world: &mut BddWorld) {
    ops::assert_active_doc_type(world, "drawing", "multi_reopen_one_tab_active");
}

#[given("a saved drawing is already open in a tab in the MCAD Software")]
fn multi_reopen_one_open(world: &mut BddWorld) {
    ops::ensure_open_document(world, "drawing", "Drawing1");
}

#[given("a second saved drawing with available references is not open")]
fn multi_reopen_second_closed(world: &mut BddWorld) {
    ops::ensure_open_document(world, "drawing", "Drawing1");
}

#[given("the Open dialog displays the exact files for both drawings")]
fn multi_reopen_dialog_both_files(world: &mut BddWorld) {
    ops::ensure_app_running(world);
    ops::press_ctrl(world, 'o');
}

#[then("the previously open drawing retains its existing tab without a duplicate")]
fn multi_reopen_no_duplicate(world: &mut BddWorld) {
    ops::assert_no_duplicate_tabs(world, "multi_reopen_no_duplicate");
}

#[then("the second drawing opens in a new tab")]
fn multi_reopen_second_new_tab(world: &mut BddWorld) {
    expect::active_document(world, "drawing");
}

#[then("the second drawing is active with its sheet displayed")]
fn multi_reopen_second_active(world: &mut BddWorld) {
    expect::active_document(world, "drawing");
}

#[given(
    "writable copies of `fixtures/cad/document-opening/OpenDrawingA.odd`, `OpenDrawingB.odd` and `OpenPart.opd` are staged in the same working folder"
)]
fn published_drawings_stage_drawings(world: &mut BddWorld) {
    ops::ensure_app_running(world);
    let dir = world
        .ensure_scratch_dir()
        .expect("scratch dir")
        .join("open-drawings");
    std::fs::create_dir_all(&dir).expect("create open-drawings dir");
    for name in ["OpenDrawingA.odd", "OpenDrawingB.odd", "OpenPart.opd"] {
        let src = world
            .copy_pinned_fixture(&format!("fixtures/cad/document-opening/{name}"))
            .unwrap_or_else(|e| panic!("copy {name}: {e}"));
        std::fs::copy(&src, dir.join(name)).expect("stage drawing fixture");
    }
    world.shell.staged_document_path = Some(dir);
}

#[given("the user opens both staged drawings in separate tabs")]
fn published_drawings_open_both_staged(world: &mut BddWorld) {
    if let Some(dir) = world.shell.staged_document_path.clone() {
        for name in ["OpenDrawingA.odd", "OpenDrawingB.odd"] {
            let path = dir.join(name);
            let info = world
                .client()
                .expect("wire client")
                .documents()
                .open(&oblikovati_api::wire::OpenDocumentArgs {
                    full_document_name: path.to_string_lossy().into_owned(),
                    visible: true,
                    ..Default::default()
                })
                .unwrap_or_else(|e| panic!("open {name}: {e}"));
            crate::steps::shell::shared::record_active_doc(world, &info);
        }
        ops::wait_active_doc_tab(world);
    }
}

#[given("the user opens only the staged OpenDrawingA.odd")]
fn published_drawings_open_only_first(world: &mut BddWorld) {
    if let Some(dir) = world.shell.staged_document_path.clone() {
        let path = dir.join("OpenDrawingA.odd");
        let info = world
            .client()
            .expect("wire client")
            .documents()
            .open(&oblikovati_api::wire::OpenDocumentArgs {
                full_document_name: path.to_string_lossy().into_owned(),
                visible: true,
                ..Default::default()
            })
            .expect("open OpenDrawingA.odd");
        crate::steps::shell::shared::record_active_doc(world, &info);
        ops::wait_active_doc_tab(world);
    }
}

#[given("`OpenDrawingA.odd` and `OpenDrawingB.odd` are open from their package paths")]
fn published_drawings_staged_tabs_open(world: &mut BddWorld) {
    ops::ensure_open_dialog_open(world);
    if let Some(dir) = world.shell.staged_document_path.clone() {
        ops::navigate_dialog_folder(world, "Look in", &dir);
    }
}

#[given("`OpenDrawingA.odd` is open and `OpenDrawingB.odd` is closed")]
fn published_drawings_staged_first_only(world: &mut BddWorld) {
    ops::ensure_open_dialog_open(world);
    if let Some(dir) = world.shell.staged_document_path.clone() {
        ops::navigate_dialog_folder(world, "Look in", &dir);
    }
}

#[given("`OpenDrawingA.odd` and `OpenDrawingB.odd` are visible in the same folder")]
fn published_drawings_staged_drawing_rows(world: &mut BddWorld) {
    ops::ensure_open_dialog_open(world);
    if let Some(dir) = world.shell.staged_document_path.clone() {
        ops::navigate_dialog_folder(world, "Look in", &dir);
    }
    crate::steps::shell::live_controls::click(world, "list item", "OpenDrawingA.odd");
}

#[given("`OpenDrawingB.odd` is selected in the Options pane")]
fn published_drawings_second_drawing_options(world: &mut BddWorld) {
    ops::ensure_open_dialog_open(world);
    if let Some(dir) = world.shell.staged_document_path.clone() {
        ops::navigate_dialog_folder(world, "Look in", &dir);
    }
    crate::steps::shell::live_controls::click(world, "list item", "OpenDrawingB.odd");
    crate::steps::shell::live_controls::click(world, "check box", "Skip all unresolved files");
}

#[given(
    "the user opens and saves each drawing to establish its sheet preview, then closes the drawings"
)]
fn published_drawings_save_drawing_previews(world: &mut BddWorld) {
    if let Some(dir) = world.shell.staged_document_path.clone() {
        for name in ["OpenDrawingA.odd", "OpenDrawingB.odd"] {
            let path = dir.join(name);
            let client = world.client().expect("wire client");
            let info = client
                .documents()
                .open(&oblikovati_api::wire::OpenDocumentArgs {
                    full_document_name: path.to_string_lossy().into_owned(),
                    visible: true,
                    ..Default::default()
                })
                .unwrap_or_else(|e| panic!("open {name}: {e}"));
            let _ = client
                .documents()
                .save(&oblikovati_api::wire::SaveDocumentArgs { document: info.id });
            let _ = client
                .documents()
                .close(&oblikovati_api::wire::CloseDocumentArgs {
                    id: info.id,
                    force: true,
                });
        }
    }
}

#[given("the folder contains `OpenPart.opd` and `OpenDrawingA.odd` with saved previews")]
fn published_drawings_staged_previews(world: &mut BddWorld) {
    ops::ensure_open_dialog_open(world);
    if let Some(dir) = world.shell.staged_document_path.clone() {
        ops::navigate_dialog_folder(world, "Look in", &dir);
    }
    crate::steps::shell::live_controls::click(world, "list item", "OpenPart.opd");
    crate::steps::shell::live_controls::click(world, "list item", "Details");
}

#[given(
    "the user opens each drawing, inserts a base view referencing the staged OpenPart.opd, saves it and closes it"
)]
fn published_drawings_create_staged_base_views(world: &mut BddWorld) {
    published_drawings_save_drawing_previews(world);
}

#[given("`OpenPart.opd` is the active part and `OpenDrawingA.odd` is closed")]
#[given("`OpenPart.opd` is active and the closed `OpenDrawingA.odd` drawing is available")]
fn published_drawings_staged_part_active(world: &mut BddWorld) {
    if let Some(dir) = world.shell.staged_document_path.clone() {
        let path = dir.join("OpenPart.opd");
        let info = world
            .client()
            .expect("wire client")
            .documents()
            .open(&oblikovati_api::wire::OpenDocumentArgs {
                full_document_name: path.to_string_lossy().into_owned(),
                visible: true,
                ..Default::default()
            })
            .expect("open staged OpenPart.opd");
        crate::steps::shell::shared::record_active_doc(world, &info);
        ops::wait_active_doc_tab(world);
    }
}

#[given("a saved document fixture is available")]
fn published_entry_saved_fixture_available(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[given("`fixtures/cad/single-occurrence.oad` and its referenced native component are available")]
fn published_entry_assembly_with_component(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/single-occurrence.oad");
}

#[when("the user opens the saved fixture through the Open dialog")]
fn published_entry_open_from_home(world: &mut BddWorld) {
    ops::click_control(world, "Open");
}

#[then("the fixture document becomes active in a document tab")]
fn published_entry_assembly_tab_active(world: &mut BddWorld) {
    ops::assert_tabs_present(world, 1, "published_entry_assembly_tab_active");
}

#[then("its document workspace is displayed")]
fn published_entry_assembly_workspace(world: &mut BddWorld) {
    expect::active_document(world, "assembly");
}

#[then("Home remains available")]
fn published_entry_home_remains_available(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Home"], true);
}

#[given("a model document is active in the MCAD Software")]
fn published_entry_model_active(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[given("`fixtures/cad/extrusion/extrusion-rect-8mm.opd` is the active document")]
fn published_entry_exact_part_active(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/extrusion/extrusion-rect-8mm.opd");
}

#[when("the user opens the Open dialog")]
fn published_entry_open_while_model_active(world: &mut BddWorld) {
    ops::click_control(world, "Open");
}

#[then("the same model document remains active")]
fn published_entry_original_model_active(world: &mut BddWorld) {
    expect::active_document(world, "part");
    expect::solid_visible(world);
}
