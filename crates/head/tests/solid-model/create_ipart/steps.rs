// SPDX-License-Identifier: GPL-2.0-only
//! Live Wayland desktop BDD bindings for solid-model/create-ipart/create-ipart.feature (#3918).
use super::super::*;
use cucumber::{given, then, when};
use oblikovati_viewport::ViewportPhysicalKey;
#[path = "setup.rs"]
mod setup;
use setup::{
    BROWSER_WINDOW, IPART_WINDOW, OPTIONS_WINDOW, activate_browser_member, add_item_with_transfer,
    click_in_window, compact, ensure_browser_table_expanded, first_member_name,
    insert_row_from_menu, open_create_ipart_from_ribbon, open_edit_table_from_browser,
    replace_focused_text, second_member_name, select_tab, set_second_row_fillet_suppress,
    window_runs, window_texts,
};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

static ROUNDED_TRIANGLES: AtomicUsize = AtomicUsize::new(0);
static SAW_12MM_BEFORE_CLOSE: AtomicBool = AtomicBool::new(false);

fn has_text(texts: &[String], needle: &str) -> bool {
    let want = compact(needle);
    texts.iter().any(|t| compact(t) == want)
}

fn has_substring(texts: &[String], needle: &str) -> bool {
    let want = compact(needle);
    texts.iter().any(|t| compact(t).contains(&want))
}

#[when("Create iPart is opened and Extrusion1 d0 is added with >>")]
fn open_ipart_and_add_d0(world: &mut ApplicationWorld) {
    open_create_ipart_from_ribbon(world);
    add_item_with_transfer(world, "Extrusion1 d0");
}

#[then("the member table contains a d0 column with the 8 mm value.")]
fn table_has_d0_8mm(world: &mut ApplicationWorld) {
    let texts = window_texts(IPART_WINDOW);
    assert!(
        has_text(&texts, "d0"),
        "expected d0 column header in iPart Author, saw {texts:?}"
    );
    assert!(
        has_text(&texts, "8 mm"),
        "expected 8 mm value in iPart Author, saw {texts:?}"
    );
    let _ = world;
}

#[when("Create iPart is opened and the width parameter is added with >>")]
fn open_ipart_and_add_width(world: &mut ApplicationWorld) {
    open_create_ipart_from_ribbon(world);
    add_item_with_transfer(world, "width");
}

#[then("the member table contains a width column with the 40 mm value")]
fn table_has_width_40mm(world: &mut ApplicationWorld) {
    let texts = window_texts(IPART_WINDOW);
    assert!(
        has_text(&texts, "width"),
        "expected width column header in iPart Author, saw {texts:?}"
    );
    assert!(
        has_text(&texts, "40 mm"),
        "expected 40 mm value in iPart Author, saw {texts:?}"
    );
    let _ = world;
}

#[given("the user opens Create iPart and adds Fillet1 from Suppression to the table")]
fn open_ipart_and_add_fillet1_suppression(world: &mut ApplicationWorld) {
    ROUNDED_TRIANGLES.store(world.app().window.scene_triangles.len(), Ordering::Relaxed);
    open_create_ipart_from_ribbon(world);
    select_tab(world, "Suppression");
    add_item_with_transfer(world, "Fillet1");
}

#[when("Insert Row is selected from the row menu")]
fn insert_row_selected(world: &mut ApplicationWorld) {
    insert_row_from_menu(world);
}

#[then("a second member appears with copied parameter and Compute values")]
fn second_member_has_compute(world: &mut ApplicationWorld) {
    let second = second_member_name(world);
    let texts = window_texts(IPART_WINDOW);
    assert!(
        has_substring(&texts, &second),
        "expected second member row {second:?} in iPart Author, saw {texts:?}"
    );
    let compute_count = texts.iter().filter(|t| compact(t) == "Compute").count();
    assert!(
        compute_count >= 2,
        "expected copied Compute values on both rows, saw {texts:?}"
    );
}

#[when("its Fillet1 cell is set to Suppress")]
fn set_fillet1_suppress(world: &mut ApplicationWorld) {
    set_second_row_fillet_suppress(world);
}

#[then("the second row displays Suppress.")]
fn second_row_displays_suppress(world: &mut ApplicationWorld) {
    let texts = window_texts(IPART_WINDOW);
    assert!(
        has_text(&texts, "Suppress"),
        "expected Suppress in second row, saw {texts:?}"
    );
    let _ = world;
}

#[given(
    "the user opens Create iPart, adds Fillet1 from Suppression, inserts a second member row and sets its Fillet1 cell to Suppress"
)]
fn setup_two_row_fillet_suppression(world: &mut ApplicationWorld) {
    open_ipart_and_add_fillet1_suppression(world);
    insert_row_from_menu(world);
    set_second_row_fillet_suppress(world);
}

#[given("the user accepts the two-row table")]
fn accept_two_row_table(world: &mut ApplicationWorld) {
    click_in_window(world, IPART_WINDOW, "OK");
    assert!(
        super::super::diagnostics::window_geometry(IPART_WINDOW).is_none(),
        "expected iPart Author to close after OK"
    );
}

#[when("the second member is activated from the expanded browser Table")]
fn activate_second_member_from_browser(world: &mut ApplicationWorld) {
    ensure_browser_table_expanded(world);
    let second = second_member_name(world);
    activate_browser_member(world, &second);
}

#[then("it is checked and Fillet1 is shown suppressed")]
fn second_member_checked_and_fillet_suppressed(world: &mut ApplicationWorld) {
    let second = second_member_name(world);
    let browser = world.state().browser.expect("active part browser");
    let factory = browser.ipart_factory.expect("committed iPart factory");
    assert_eq!(factory.active_member, 2, "expected second member active");
    let fillet = browser
        .features
        .iter()
        .find(|f| f.name == "Fillet1")
        .expect("Fillet1 browser feature");
    assert!(fillet.suppressed, "expected Fillet1 suppressed");
    let texts = window_texts(BROWSER_WINDOW);
    assert!(
        has_substring(&texts, &format!("{second} (Active)")),
        "expected checked active indicator on second member {second:?}, saw {texts:?}"
    );
    let suppressed_tris = world.app().window.scene_triangles.len();
    let rounded_tris = ROUNDED_TRIANGLES.load(Ordering::Relaxed);
    assert!(
        suppressed_tris < rounded_tris,
        "expected fewer triangles when Fillet1 is suppressed ({suppressed_tris} vs {rounded_tris})"
    );
}

#[when("the first member is activated")]
fn activate_first_member(world: &mut ApplicationWorld) {
    let first = first_member_name(world);
    activate_browser_member(world, &first);
}

#[then("the rounded model appearance returns.")]
fn rounded_model_returns(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("active part browser");
    let factory = browser.ipart_factory.expect("committed iPart factory");
    assert_eq!(factory.active_member, 1, "expected first member active");
    let fillet = browser
        .features
        .iter()
        .find(|f| f.name == "Fillet1")
        .expect("Fillet1 browser feature");
    assert!(!fillet.suppressed, "expected Fillet1 unsuppressed");
    let restored_tris = world.app().window.scene_triangles.len();
    let rounded_tris = ROUNDED_TRIANGLES.load(Ordering::Relaxed);
    assert_eq!(
        restored_tris, rounded_tris,
        "expected rounded filleted geometry to return"
    );
}

#[given("the iPart Table is open")]
fn ipart_table_is_open(world: &mut ApplicationWorld) {
    open_create_ipart_from_ribbon(world);
}

#[when("Options is opened")]
fn options_is_opened(world: &mut ApplicationWorld) {
    click_in_window(world, IPART_WINDOW, "Options");
}

#[then("part-number and member-name generation controls and previews are displayed")]
fn options_controls_and_previews_displayed(world: &mut ApplicationWorld) {
    assert!(
        super::super::diagnostics::window_geometry(OPTIONS_WINDOW).is_some(),
        "expected iPart Options modal to open, saw {}",
        world.text()
    );
    let texts = window_texts(OPTIONS_WINDOW);
    assert!(
        has_substring(&texts, "Part Number Generation"),
        "missing Part Number Generation heading in {texts:?}"
    );
    assert!(
        has_substring(&texts, "Part Number Preview:"),
        "missing Part Number Preview in {texts:?}"
    );
    assert!(
        has_substring(&texts, "Member Name Generation"),
        "missing Member Name Generation heading in {texts:?}"
    );
    assert!(
        has_substring(&texts, "Member Name Preview:"),
        "missing Member Name Preview in {texts:?}"
    );
}

#[then("the table returns.")]
fn table_returns(world: &mut ApplicationWorld) {
    assert!(
        super::super::diagnostics::window_geometry(OPTIONS_WINDOW).is_none(),
        "expected iPart Options modal to close after Cancel"
    );
    assert!(
        super::super::diagnostics::window_geometry(IPART_WINDOW).is_some(),
        "expected iPart Author table to remain open, saw {}",
        world.text()
    );
}

#[given(
    "the user opens Create iPart, adds Extrusion1 d0, inserts a second member and accepts the table"
)]
fn setup_d0_two_row_accepted(world: &mut ApplicationWorld) {
    open_create_ipart_from_ribbon(world);
    add_item_with_transfer(world, "Extrusion1 d0");
    insert_row_from_menu(world);
    click_in_window(world, IPART_WINDOW, "OK");
}

#[when("Edit Table is selected and the second member d0 value is replaced with 12 mm")]
fn edit_table_replace_second_d0(world: &mut ApplicationWorld) {
    SAW_12MM_BEFORE_CLOSE.store(false, Ordering::Relaxed);
    open_edit_table_from_browser(world);
    let runs: Vec<_> = window_runs(IPART_WINDOW)
        .into_iter()
        .filter(|run| compact(&run.text) == "8mm")
        .collect();
    assert!(
        runs.len() >= 2,
        "expected two 8 mm cells for d0 in iPart Author, got {runs:?}"
    );
    world.click(super::super::diagnostics::pointer_pixels(runs[1].center()));
    world.pump(Vec::new());
    replace_focused_text(world, "12 mm");
}

#[when("Enter and OK are pressed")]
fn press_enter_and_ok(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::Enter, false);
    world.pump(Vec::new());
    world.pump(Vec::new());
    let texts = window_texts(IPART_WINDOW);
    SAW_12MM_BEFORE_CLOSE.store(has_text(&texts, "12 mm"), Ordering::Relaxed);
    click_in_window(world, IPART_WINDOW, "OK");
}

#[then("the table displays 12 mm before closing")]
fn table_displayed_12mm_before_closing(world: &mut ApplicationWorld) {
    assert!(
        SAW_12MM_BEFORE_CLOSE.load(Ordering::Relaxed),
        "expected table to display 12 mm after Enter and before OK"
    );
    let browser = world.state().browser.expect("active part browser");
    let factory = browser.ipart_factory.expect("committed iPart factory");
    assert_eq!(
        factory.members[1].values.get("param:3").map(String::as_str),
        Some("12 mm")
    );
}

#[when("the second member is activated")]
fn activate_second_d0_member(world: &mut ApplicationWorld) {
    ensure_browser_table_expanded(world);
    let second = second_member_name(world);
    activate_browser_member(world, &second);
}

#[then("the second member is checked.")]
fn second_member_is_checked(world: &mut ApplicationWorld) {
    let second = second_member_name(world);
    let browser = world.state().browser.expect("active part browser");
    let factory = browser.ipart_factory.expect("committed iPart factory");
    assert_eq!(factory.active_member, 2, "expected second member active");
    let texts = window_texts(BROWSER_WINDOW);
    assert!(
        has_substring(&texts, &format!("{second} (Active)")),
        "expected checked active indicator on {second:?}, saw {texts:?}"
    );
}

#[given("the iPart table is open on Properties")]
fn open_properties_tab(world: &mut ApplicationWorld) {
    select_tab(world, "Properties");
}

#[when("Category is selected and added with >>")]
fn add_category_property(world: &mut ApplicationWorld) {
    add_item_with_transfer(world, "Category");
}

#[then("the table shows a Category column with blank cells for the two members.")]
fn table_shows_category_blank(world: &mut ApplicationWorld) {
    let texts = window_texts(IPART_WINDOW);
    assert!(
        has_text(&texts, "Category"),
        "expected Category column header in iPart Author, saw {texts:?}"
    );
    let _ = world;
}

#[given("the iPart table is open on Other")]
fn open_other_tab(world: &mut ApplicationWorld) {
    select_tab(world, "Other");
}

#[when("the add-value entry is clicked")]
fn click_add_value_entry(world: &mut ApplicationWorld) {
    click_in_window(world, IPART_WINDOW, "Click here to add value");
}

#[then("a New Item0 column and matching default row values appear")]
fn new_item0_column_and_rows_appear(world: &mut ApplicationWorld) {
    let texts = window_texts(IPART_WINDOW);
    let count = texts.iter().filter(|t| compact(t) == "NewItem0").count();
    assert!(
        count >= 3,
        "expected New Item0 header and row values in iPart Author, saw {texts:?}"
    );
    let _ = world;
}

#[when("the item name is changed to CaptureCode and committed")]
fn rename_other_item_to_capture_code(world: &mut ApplicationWorld) {
    let run = window_runs(IPART_WINDOW)
        .into_iter()
        .find(|run| compact(&run.text) == "NewItem0")
        .expect("expected New Item0 input on Other tab");
    // Offset horizontally past ImGui's 6px double-click radius from "Click here to add value".
    let click_pt = [run.center()[0] + 48.0, run.center()[1]];
    world.click(super::super::diagnostics::pointer_pixels(click_pt));
    world.pump(Vec::new());
    replace_focused_text(world, "CaptureCode");
    world.key(ViewportPhysicalKey::Enter, false);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the column header displays CaptureCode and the rows still display New Item0.")]
fn header_capture_code_rows_new_item0(world: &mut ApplicationWorld) {
    let texts = window_texts(IPART_WINDOW);
    assert!(
        has_text(&texts, "CaptureCode"),
        "expected CaptureCode header in iPart Author, saw {texts:?}"
    );
    let new_item_count = texts.iter().filter(|t| compact(t) == "NewItem0").count();
    assert!(
        new_item_count >= 2,
        "expected both rows to still display New Item0, saw {texts:?}"
    );
    let _ = world;
}

#[given("the user adds the width parameter, accepts the table and reopens it for editing")]
fn add_width_accept_and_reopen(world: &mut ApplicationWorld) {
    select_tab(world, "Parameters");
    add_item_with_transfer(world, "width");
    click_in_window(world, IPART_WINDOW, "OK");
    open_edit_table_from_browser(world);
}

#[given("the user adds Category and CaptureCode during the table edit")]
fn add_category_and_capture_code_during_edit(world: &mut ApplicationWorld) {
    select_tab(world, "Properties");
    add_item_with_transfer(world, "Category");
    select_tab(world, "Other");
    world.pump(Vec::new());
    for _ in 0..2 {
        if window_runs(IPART_WINDOW)
            .iter()
            .any(|run| compact(&run.text) == "NewItem0")
        {
            break;
        }
        click_in_window(world, IPART_WINDOW, "Click here to add value");
    }
    rename_other_item_to_capture_code(world);
}

#[when("Cancel is clicked and Edit Table is opened again")]
fn cancel_and_reopen_edit_table(world: &mut ApplicationWorld) {
    click_in_window(world, IPART_WINDOW, "Cancel");
    assert!(
        super::super::diagnostics::window_geometry(IPART_WINDOW).is_none(),
        "expected iPart Author to close on Cancel"
    );
    open_edit_table_from_browser(world);
}

#[then("those two columns are absent")]
fn category_and_capture_code_absent(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("active part browser");
    let factory = browser.ipart_factory.expect("committed iPart factory");
    assert!(
        !factory
            .columns
            .iter()
            .any(|c| c.header == "Category" || c.header == "CaptureCode"),
        "expected Category and CaptureCode absent after Cancel, got {:?}",
        factory.columns
    );
}

#[then("the previously accepted width and Fillet1 values remain.")]
fn accepted_width_and_fillet1_remain(world: &mut ApplicationWorld) {
    let texts = window_texts(IPART_WINDOW);
    assert!(
        has_text(&texts, "width"),
        "expected width column retained, saw {texts:?}"
    );
    assert!(
        has_text(&texts, "Fillet1"),
        "expected Fillet1 column retained, saw {texts:?}"
    );
    assert!(
        has_text(&texts, "Compute") && has_text(&texts, "Suppress"),
        "expected Compute and Suppress values retained, saw {texts:?}"
    );
    let _ = world;
}
