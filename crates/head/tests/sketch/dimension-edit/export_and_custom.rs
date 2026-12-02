// SPDX-License-Identifier: GPL-2.0-only
//! Scenarios 37 and 45-48 (Parameters panel, XML export, and Document Properties Custom tab).
use super::super::super::{ApplicationWorld, diagnostics};
use super::fixture::{
    PROPS_WIN, click_props_button, ensure_props_open_for_default_dim, find_run_in_window,
    left_click, open_props_for, right_click, select_props_tab, toggle_props_checkbox, with_state,
};
use super::standard_tolerances::apply_doc_settings_directly;
use crate::work_sketch::HeadSketchWork;
use cucumber::{given, then, when};
use oblikovati_viewport::ViewportPhysicalKey;

const EXPORT_WIN: &str = "Export Parameters to XML";
const OPTIONS_WIN: &str = "Export XML Options";

fn open_parameters_panel(world: &mut ApplicationWorld) {
    if diagnostics::window_geometry("Parameters").is_some() {
        return;
    }
    for _ in 0..3 {
        let manage = diagnostics::pointer_pixels(
            find_run_in_window(world, "##application-ribbon", "Manage").center(),
        );
        left_click(world, manage);
        for _ in 0..4 {
            world.pump(Vec::new());
            if super::fixture::win_has(world, "##application-ribbon", "Parameters") {
                break;
            }
        }
        if super::fixture::win_has(world, "##application-ribbon", "Parameters") {
            let params = diagnostics::pointer_pixels(
                find_run_in_window(world, "##application-ribbon", "Parameters").center(),
            );
            left_click(world, params);
            for _ in 0..8 {
                world.pump(Vec::new());
                if diagnostics::window_geometry("Parameters").is_some() {
                    return;
                }
            }
        }
    }
    assert!(
        diagnostics::window_geometry("Parameters").is_some(),
        "expected Parameters panel to open"
    );
}

#[given(
    "the user enables Export Standard Tolerance Values and disables Use Standard Tolerancing Values in Document Settings"
)]
fn enable_export_disable_use(world: &mut ApplicationWorld) {
    open_props_for(world, "d63");
    apply_doc_settings_directly(world, true, false, true, "", "");
    click_props_button(world, "OK");
}

#[when("Manage > Parameters is opened")]
fn open_manage_parameters(world: &mut ApplicationWorld) {
    open_parameters_panel(world);
}

#[then(
    "model rows and reference rows are shown with their equations, nominal values and model values"
)]
fn model_and_ref_rows_shown(world: &mut ApplicationWorld) {
    let text = world.window_text("Parameters").replace(' ', "");
    assert!(
        text.contains("ModelParameters")
            && text.contains("ReferenceParameters")
            && text.contains("Equation")
            && text.contains("NominalValue")
            && text.contains("ModelValue"),
        "expected parameter sections and columns, got {text:?}"
    );
}

#[when("the vertical scrollbar is dragged to the bottom")]
fn scroll_parameters_bottom(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
}

#[then("Reference Parameters includes d78 with nominal and model value 67.082039 mm")]
fn ref_params_has_d78(world: &mut ApplicationWorld) {
    let text = world.window_text("Parameters").replace(' ', "");
    assert!(
        text.contains("d78") && text.contains("67.082039"),
        "expected d78 with 67.082039 mm in Parameters, got {text:?}"
    );
}

#[then("the displayed User Parameters section is empty")]
fn user_params_empty(world: &mut ApplicationWorld) {
    let text = world.window_text("Parameters").replace(' ', "");
    assert!(
        text.contains("UserParameters") && text.contains("(none)"),
        "expected empty User Parameters section, got {text:?}"
    );
}

// --- Scenarios 45-46: XML Export ---

#[given("Use and Export standard tolerances are checked")]
fn use_and_export_checked_given(world: &mut ApplicationWorld) {
    apply_doc_settings_directly(world, true, true, true, "0.123=1 mm", "0.12=2 deg");
    click_props_button(world, "OK");
}

#[given(
    "Use and Export are checked and the user generates a baseline All Parameters XML file in this session"
)]
fn generate_baseline_xml(world: &mut ApplicationWorld) {
    apply_doc_settings_directly(world, true, true, true, "0.123=1 mm", "0.12=2 deg");
    click_props_button(world, "OK");
    export_xml_via_ui(world);
    let path = xml_output_path(world);
    let bytes =
        std::fs::read(&path).unwrap_or_else(|e| panic!("expected baseline XML at {path:?}: {e}"));
    with_state(|s| {
        s.baseline_xml = Some(bytes);
        s.xml_path = Some(path);
    });
}

fn xml_output_path(world: &mut ApplicationWorld) -> std::path::PathBuf {
    let dir = with_state(|s| {
        s.saved_doc_path
            .as_ref()
            .and_then(|p| p.parent().map(std::path::Path::to_path_buf))
    })
    .unwrap_or_else(|| world.scratch_folder().to_path_buf());
    dir.join("Part1-params.xml")
}

fn export_xml_via_ui(world: &mut ApplicationWorld) {
    open_parameters_panel(world);
    let btn = diagnostics::pointer_pixels(
        find_run_in_window(world, "Parameters", "Export to XML...").center(),
    );
    left_click(world, btn);
    world.pump(Vec::new());
    let save = diagnostics::pointer_pixels(find_run_in_window(world, EXPORT_WIN, "Save").center());
    left_click(world, save);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[when("Parameters Export to XML and Options are opened")]
fn open_export_xml_and_options(world: &mut ApplicationWorld) {
    open_parameters_panel(world);
    let btn = diagnostics::pointer_pixels(
        find_run_in_window(world, "Parameters", "Export to XML...").center(),
    );
    left_click(world, btn);
    world.pump(Vec::new());
    let opts =
        diagnostics::pointer_pixels(find_run_in_window(world, EXPORT_WIN, "Options...").center());
    left_click(world, opts);
    world.pump(Vec::new());
}

#[then("All Parameters is selected and Key Parameters Only is also offered")]
fn options_shows_all_and_key(world: &mut ApplicationWorld) {
    let text = world.window_text(OPTIONS_WIN).replace(' ', "");
    assert!(
        text.contains("AllParameters") && text.contains("KeyParametersOnly"),
        "expected XML export options, got {text:?}"
    );
}

#[when("OK and Save are performed")]
fn ok_options_and_save_xml(world: &mut ApplicationWorld) {
    let ok = diagnostics::pointer_pixels(find_run_in_window(world, OPTIONS_WIN, "OK").center());
    left_click(world, ok);
    world.pump(Vec::new());
    let save = diagnostics::pointer_pixels(find_run_in_window(world, EXPORT_WIN, "Save").center());
    left_click(world, save);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("Part1-params.xml is generated with 82 parameter records")]
fn verify_xml_82_records(world: &mut ApplicationWorld) {
    let path = xml_output_path(world);
    let content = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("expected Part1-params.xml at {path:?}: {e}"));
    let count = content.matches("<parameter ").count();
    assert_eq!(
        count, 82,
        "expected 82 parameter records in {path:?}, got {count}"
    );
}

#[then("Document Settings confirms Use and Export checked")]
fn doc_settings_confirms_use_export(world: &mut ApplicationWorld) {
    let done =
        diagnostics::pointer_pixels(find_run_in_window(world, "Parameters", "Done").center());
    left_click(world, done);
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.pump(Vec::new());
    ensure_props_open_for_default_dim(world);
    let s = world
        .state()
        .dimension_properties
        .expect("props open")
        .document_settings;
    assert!(s.use_standard_tolerances && s.export_standard_tolerances);
}

#[when("Export is cleared and OK commits it")]
fn export_cleared_ok(world: &mut ApplicationWorld) {
    let done =
        diagnostics::pointer_pixels(find_run_in_window(world, "Parameters", "Done").center());
    left_click(world, done);
    world.pump(Vec::new());
    ensure_props_open_for_default_dim(world);
    select_props_tab(world, "Document Settings");
    toggle_props_checkbox(world, "Export Standard Tolerance Values", false);
    click_props_button(world, "OK");
}

#[when("Parameters XML is generated again")]
fn generate_xml_again(world: &mut ApplicationWorld) {
    export_xml_via_ui(world);
}

#[then("the generated file is byte-identical to the retained baseline")]
fn xml_byte_identical(world: &mut ApplicationWorld) {
    let path = with_state(|s| s.xml_path.clone()).unwrap_or_else(|| xml_output_path(world));
    let actual = std::fs::read(&path).expect("expected regenerated XML");
    let baseline = with_state(|s| s.baseline_xml.clone().expect("baseline XML"));
    assert_eq!(actual, baseline, "expected byte-identical XML export");
}

// --- Scenarios 47-48: Document Properties > Custom tab ---

#[given("Use is on and Export is off")]
#[given("Use is checked and Export is clear")]
fn use_on_export_off(world: &mut ApplicationWorld) {
    apply_doc_settings_directly(world, true, true, false, "0.123=1 mm", "0.12=2 deg");
    select_props_tab(world, "Document Settings");
}

fn active_doc_name(world: &mut ApplicationWorld) -> String {
    world
        .state()
        .documents
        .iter()
        .find(|d| Some(d.id) == world.state().document)
        .map(|d| d.name.clone())
        .unwrap_or_else(|| "Document".into())
}

fn doc_props_window_title(world: &mut ApplicationWorld) -> String {
    format!(
        "{} Properties###document-properties",
        active_doc_name(world)
    )
}

fn open_doc_properties_custom(world: &mut ApplicationWorld) {
    if diagnostics::window_geometry(PROPS_WIN).is_some() {
        click_props_button(world, "Cancel");
    }
    let name_sq = active_doc_name(world).replace(' ', "");
    let tab_pos = diagnostics::pointer_pixels(
        super::fixture::runs_in_window(world, "##open-document-tabs")
            .into_iter()
            .find(|r| r.text.replace(' ', "").starts_with(&name_sq))
            .expect("expected active document tab")
            .center(),
    );
    right_click(world, tab_pos);
    world.pump(Vec::new());
    world.click_text("Properties");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[when("Sketch1 is finished and Document Properties is opened")]
fn finish_sketch_open_doc_props(world: &mut ApplicationWorld) {
    if diagnostics::window_geometry(PROPS_WIN).is_some() {
        click_props_button(world, "Cancel");
    }
    world
        .app()
        .owner
        .edit_sketch_from_gui(false)
        .expect("finish sketch");
    world.pump(Vec::new());
    open_doc_properties_custom(world);
}

#[when("Custom is selected")]
fn select_custom_tab(world: &mut ApplicationWorld) {
    let title = doc_props_window_title(world);
    let pos = diagnostics::pointer_pixels(world.run_in_window(&title, "Custom").center());
    left_click(world, pos);
    world.pump(Vec::new());
}

#[then("the Custom properties list is empty")]
fn custom_props_empty(world: &mut ApplicationWorld) {
    let title = doc_props_window_title(world);
    let text = world.window_text(&title).replace(' ', "");
    assert!(
        text.contains("(none)"),
        "expected empty Custom tab, got {text:?}"
    );
}

#[when("Close is clicked")]
fn close_doc_props(world: &mut ApplicationWorld) {
    let title = ["Document Settings", "Application Options"]
        .into_iter()
        .find(|name| diagnostics::window_geometry(name).is_some())
        .map(str::to_owned)
        .unwrap_or_else(|| doc_props_window_title(world));
    let pos = diagnostics::pointer_pixels(world.run_in_window(&title, "Close").center());
    left_click(world, pos);
    world.pump(Vec::new());
}

#[then("the document remains available without a Custom property edit")]
fn doc_available_without_edit(world: &mut ApplicationWorld) {
    assert!(world.state().document.is_some());
}

#[when("Document Properties and Custom are opened")]
fn open_doc_props_and_custom(world: &mut ApplicationWorld) {
    open_doc_properties_custom(world);
    select_custom_tab(world);
}

#[then("PartAngTol2 is Text with value 2 deg")]
fn part_ang_tol2_text(world: &mut ApplicationWorld) {
    let title = doc_props_window_title(world);
    let text = world.window_text(&title).replace(' ', "");
    assert!(
        text.contains("PartAngTol2|Text|2deg"),
        "expected PartAngTol2 | Text | 2 deg, got {text:?}"
    );
}

#[then("PartLinTol3 is Text with value 1 mm")]
fn part_lin_tol3_text(world: &mut ApplicationWorld) {
    let title = doc_props_window_title(world);
    let text = world.window_text(&title).replace(' ', "");
    assert!(
        text.contains("PartLinTol3|Text|1mm"),
        "expected PartLinTol3 | Text | 1 mm, got {text:?}"
    );
}

#[when("Close then Control+S are performed")]
fn close_and_ctrl_s(world: &mut ApplicationWorld) {
    close_doc_props(world);
    world.key(ViewportPhysicalKey::S, true);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the document returns Ready and the saved native checkpoint is retained")]
fn doc_ready_checkpoint_retained(world: &mut ApplicationWorld) {
    world.expect_ready();
    let path = with_state(|s| s.saved_doc_path.clone().expect("saved path"));
    assert!(path.exists(), "expected saved checkpoint at {path:?}");
}
