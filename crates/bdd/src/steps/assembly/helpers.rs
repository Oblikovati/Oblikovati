// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box helpers for all 32 Assembly BDD suites (`oblikovati-api` + AccessKit + native input).

use crate::{
    a11y::A11yNode,
    input::InputChannelProvenance,
    steps::shell::{
        capture_and_verify_vulkan_frame, open_document_wire, open_pinned_in_live_window,
    },
    wait::wait_for,
    world::BddWorld,
};
use cucumber::given;
use oblikovati_api::{
    json::EmptyObject,
    wire::{ActivateDocumentArgs, OccurrenceInfo},
};
use std::time::Duration;

/// The application takes about one typed character in a frame, and a software display shows ten
/// frames in one second: a long name needs more than three seconds.
const WIDGET_WAIT_TIMEOUT: Duration = Duration::from_secs(10);

pub(crate) fn record_wire(world: &mut BddWorld, action: &str) {
    world
        .record_input(action, InputChannelProvenance::PublicWireApi)
        .expect("record public wire provenance");
}

pub(crate) fn open_assembly_fixture(world: &mut BddWorld, relative: &str) -> u64 {
    let id = open_pinned_in_live_window(world, relative);
    world.assembly.opened_fixture = Some(relative.to_owned());
    refresh_assembly_state(world);
    id
}

pub(crate) fn open_second_assembly_fixture(world: &mut BddWorld, relative: &str) -> u64 {
    let path = world
        .copy_pinned_fixture(relative)
        .unwrap_or_else(|e| panic!("copy pinned fixture {relative}: {e}"));
    let id = open_document_wire(world, &path);
    refresh_assembly_state(world);
    id
}

pub(crate) fn list_occurrences(world: &BddWorld) -> Vec<OccurrenceInfo> {
    world
        .client()
        .expect("wire client")
        .assembly()
        .occurrences(&EmptyObject::default())
        .expect("assembly.occurrences should succeed")
        .occurrences
        .unwrap_or_default()
}

pub(crate) fn find_occ(world: &BddWorld, name: &str) -> OccurrenceInfo {
    let occs = list_occurrences(world);
    occs.iter()
        .find(|o| o.name == name || o.name.starts_with(name))
        .cloned()
        .unwrap_or_else(|| panic!("occurrence {name:?} not found in {:?}", occs))
}

pub(crate) fn target_name(world: &BddWorld) -> String {
    world
        .assembly
        .selected_occurrence
        .clone()
        .or_else(|| world.assembly.occurrence_names.first().cloned())
        .unwrap_or_else(|| panic!("expected at least one assembly occurrence"))
}

/// A part has no occurrences and no joints: the row of its open menu tells the state. False when
/// the active document is an assembly, whose own objects tell it.
pub(crate) fn part_menu_tells(world: &BddWorld, command: &str, on: bool) -> bool {
    use crate::steps::shell::{active_document_type, live_controls::expect_mark};
    let is_assembly = active_document_type(world).as_deref() == Some("assembly");
    if !is_assembly {
        expect_mark(world, command, on);
    }
    !is_assembly
}

pub(crate) fn wait_for_widget(world: &BddWorld, query: &str) -> A11yNode {
    wait_for(WIDGET_WAIT_TIMEOUT, || world.find_widget(query).ok()).unwrap_or_else(|| {
        panic!(
            "accessible widget {query:?} did not appear within {WIDGET_WAIT_TIMEOUT:?} (nodes: {})",
            crate::steps::drawing::canvas_coords::visible_widget_summary(world)
        )
    })
}

/// The place of a widget on the screen. A menu has no visible part in its first frame, and a row of
/// a long list needs the wheel, thus the first answer can have no place.
pub(crate) fn shown_center(world: &mut BddWorld, query: &str) -> [i16; 2] {
    const SETTLE_TIME: Duration = Duration::from_millis(500);
    let found = wait_for_widget(world, query);
    let placed = || world.find_widget(query).ok()?.center();
    if let Some(center) = wait_for(SETTLE_TIME, placed) {
        return center;
    }
    let shown = world.scroll_into_view(found);
    let shown = shown.unwrap_or_else(|e| panic!("accessible widget {query:?}: {e}"));
    let center = shown.center();
    center.unwrap_or_else(|| panic!("accessible widget {query:?}: expected on the screen"))
}

/// The field with the name `label` gets the content `value`; typing needs one frame for each key.
pub(crate) fn wait_for_field(world: &BddWorld, label: &str, value: &str) {
    let deadline = std::time::Instant::now() + WIDGET_WAIT_TIMEOUT;
    loop {
        let nodes = world.query_widgets().expect("query accessible widgets");
        let mut fields = nodes.iter().filter(|n| n.name == label);
        if fields.any(|n| n.value == value) {
            return;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "field {label:?}: expected {value:?}, got {:?}",
            nodes.iter().find(|n| n.name == label).map(|n| &n.value)
        );
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
}

/// The field gets a name that the application made: `stem`, a number, and perhaps a file extension.
pub(crate) fn wait_for_generated_name(world: &BddWorld, label: &str, stem: &str) {
    crate::steps::shell::live_controls::eventually(label, || {
        let nodes = world.query_widgets()?;
        let fields = nodes.iter().filter(|node| node.name == label);
        let shown: Vec<&str> = fields.map(|node| node.value.as_str()).collect();
        let is_generated = shown.iter().any(|name| is_generated_name(name, stem));
        let refusal = || format!("expected {stem:?} with a number, got {shown:?}");
        is_generated.then_some(()).ok_or_else(refusal)
    });
}

fn is_generated_name(name: &str, stem: &str) -> bool {
    let number = name.strip_prefix(stem).map(|rest| rest.split('.').next());
    let number = number.flatten().unwrap_or_default();
    !number.is_empty() && number.chars().all(|digit| digit.is_ascii_digit())
}

#[cfg(test)]
#[test]
fn a_generated_name_has_a_number_after_its_stem() {
    assert!(is_generated_name("Part1", "Part"));
    assert!(is_generated_name("Part12.opd", "Part"));
    for other in ["Part", "Partition1", "Assembly1", ""] {
        assert!(!is_generated_name(other, "Part"), "{other:?}");
    }
}

pub(crate) fn wait_for_widget_enabled(world: &BddWorld, query: &str, expected: bool) -> A11yNode {
    let reached = || {
        world
            .find_widget(query)
            .ok()
            .filter(|node| node.enabled == expected)
    };
    wait_for(WIDGET_WAIT_TIMEOUT, reached).unwrap_or_else(|| {
        panic!(
            "accessible widget {query:?} did not reach enabled={expected} within {WIDGET_WAIT_TIMEOUT:?} (current: {:?})",
            world.find_widget(query)
        )
    })
}

pub(crate) fn wait_for_widget_checked(world: &BddWorld, query: &str, expected: bool) -> A11yNode {
    let reached = || {
        world
            .find_widget(query)
            .ok()
            .filter(|node| node.checked == expected)
    };
    wait_for(WIDGET_WAIT_TIMEOUT, reached).unwrap_or_else(|| {
        panic!(
            "accessible widget {query:?} did not reach checked={expected} within {WIDGET_WAIT_TIMEOUT:?} (current: {:?})",
            world.find_widget(query)
        )
    })
}

pub(crate) fn click_widget_live(world: &mut BddWorld, query: &str) -> A11yNode {
    let _ = wait_for_widget(world, query);
    world
        .click_widget(query)
        .unwrap_or_else(|e| panic!("click accessible widget {query:?}: {e}"))
}

pub(crate) fn right_click_widget_live(world: &mut BddWorld, query: &str) -> A11yNode {
    let _ = wait_for_widget(world, query);
    world
        .right_click_widget(query)
        .unwrap_or_else(|e| panic!("right-click accessible widget {query:?}: {e}"))
}

/// Open the menu of a row of the Model Browser. The tab of a document can have the same name.
pub(crate) fn right_click_browser_row(world: &mut BddWorld, name: &str) {
    let row = || {
        let nodes = world.query_widgets().ok()?;
        let mut rows = nodes.iter().filter(|node| node.role == "tree item");
        rows.find(|node| node.name == name)?.center()
    };
    let center = wait_for(WIDGET_WAIT_TIMEOUT, row)
        .unwrap_or_else(|| panic!("browser row {name:?}: expected on the screen, found none"));
    world
        .right_click_at(center)
        .unwrap_or_else(|e| panic!("right-click browser row {name:?}: {e}"));
}

pub(crate) fn double_click_widget_live(world: &mut BddWorld, query: &str) -> A11yNode {
    let _ = wait_for_widget(world, query);
    world
        .double_click_widget(query)
        .unwrap_or_else(|e| panic!("double-click accessible widget {query:?}: {e}"))
}

pub(crate) fn assert_widget_absent(world: &BddWorld, query: &str) {
    let absent = || world.find_widget(query).is_err().then_some(());
    wait_for(WIDGET_WAIT_TIMEOUT, absent)
        .unwrap_or_else(|| panic!("expected accessible widget {query:?} to be absent"));
}

pub(crate) fn refresh_assembly_state(world: &mut BddWorld) {
    let occs = list_occurrences(world);
    world.assembly.occurrence_names = occs.iter().map(|o| o.name.clone()).collect();
    world.assembly.grounded_occurrences = occs
        .iter()
        .filter(|o| o.grounded)
        .map(|o| o.name.clone())
        .collect();
}

/// Ensure an Assembly document is open and active, activating an existing Assembly or opening
/// the default single-occurrence Assembly fixture when a non-Assembly or Home state is active.
pub(crate) fn ensure_assembly_document(world: &mut BddWorld) {
    if world.process.is_some() {
        let open = world
            .client()
            .expect("wire client")
            .documents()
            .list()
            .expect("documents.list")
            .documents
            .unwrap_or_default();
        if open
            .iter()
            .any(|doc| doc.active && doc.type_.eq_ignore_ascii_case("assembly"))
        {
            return;
        }
        if let Some(asm) = open
            .iter()
            .find(|doc| doc.type_.eq_ignore_ascii_case("assembly"))
        {
            activate_document_id(world, asm.id);
            return;
        }
    }
    open_assembly_fixture(world, "fixtures/cad/single-occurrence.oad");
}

pub(crate) fn find_open_doc_id(world: &BddWorld, name: &str) -> u64 {
    let needle = name.trim_end_matches(".oad");
    world
        .shell
        .open_documents
        .iter()
        .find(|(doc_name, _)| doc_name == name || doc_name.contains(needle))
        .map(|(_, id)| *id)
        .unwrap_or_else(|| {
            panic!(
                "open document {name:?} not found in {:?}",
                world.shell.open_documents
            )
        })
}

pub(crate) fn activate_document_id(world: &mut BddWorld, id: u64) {
    show_document(world, id);
    refresh_assembly_state(world);
}

/// Activate a document of each kind; a part has no occurrences to read.
pub(crate) fn show_document(world: &mut BddWorld, id: u64) {
    record_wire(world, "documents.activate");
    world
        .client()
        .expect("wire client")
        .documents()
        .activate(&ActivateDocumentArgs { id })
        .expect("documents.activate should succeed");
    world.shell.active_document_id = Some(id);
}

/// Clicks the last (top-most, latest drawn) widget whose name equals `query`, or
/// failing that contains it, case-insensitively. Modal buttons such as `OK` are
/// drawn after the dialog beneath them, so the last match is the modal's own.
pub(crate) fn click_last_widget(world: &mut BddWorld, query: &str) {
    let _ = wait_for_widget(world, query);
    let nodes = world.query_widgets().expect("query accessible widgets");
    let target =
        last_widget_named(&nodes, query).unwrap_or_else(|| panic!("widget {query:?} not found"));
    let pt = target
        .center()
        .unwrap_or_else(|| panic!("widget {query:?} has no bounds"));
    world
        .click_at(pt)
        .unwrap_or_else(|e| panic!("click widget {query:?}: {e}"));
}

fn last_widget_named<'a>(nodes: &'a [A11yNode], query: &str) -> Option<&'a A11yNode> {
    let needle = query.trim().to_ascii_lowercase();
    let exact = nodes
        .iter()
        .rev()
        .find(|n| n.name.trim().to_ascii_lowercase() == needle);
    exact.or_else(|| {
        nodes
            .iter()
            .rev()
            .find(|n| n.name.to_ascii_lowercase().contains(&needle))
    })
}

pub(crate) fn capture_assembly_frame(world: &mut BddWorld, tag: &str) {
    capture_and_verify_vulkan_frame(world, tag);
}

#[given("an assembly document is active in the MCAD Software")]
async fn given_active_assembly_document(world: &mut BddWorld) {
    open_assembly_fixture(world, "fixtures/cad/single-occurrence.oad");
}

#[given(regex = r#"^the saved empty assembly fixture "([^"]+)" is active in the MCAD Software$"#)]
async fn given_saved_empty_assembly_fixture(world: &mut BddWorld, fixture: String) {
    open_assembly_fixture(world, &fixture);
}

/// Closes every open document over the wire so the Given starts from Home.
/// Fails closed: a document that the host refuses to close would leave the
/// "no model document open" precondition false.
fn close_all_open_documents(world: &BddWorld) {
    let client = world
        .client()
        .unwrap_or_else(|e| panic!("wire client to close open documents: {e}"));
    let args = oblikovati_api::wire::CloseAllDocumentsArgs { force: true };
    client
        .documents()
        .close_all(&args)
        .unwrap_or_else(|e| panic!("documents.closeAll (force): {e}"));
}

#[given("Home is active with no model document open in the MCAD Software")]
async fn given_home_active_no_document(world: &mut BddWorld) {
    if world.process.is_none() {
        world
            .launch_app(&[])
            .unwrap_or_else(|e| panic!("launch live window at Home: {e}"));
    } else {
        close_all_open_documents(world);
    }
    world.shell.active_document_id = None;
    world.shell.active_document_name = None;
    world.shell.open_documents.clear();
}

#[given(regex = r#"^a fresh MCAD Software session loads `([^`]+)` as its active project$"#)]
async fn given_fresh_session_loads_project(world: &mut BddWorld, project: String) {
    launch_with_files(world, &[&project]);
}

/// Start the application with pinned files on its command line. A project is not a document, thus
/// `documents.open` cannot open it.
pub(in crate::steps) fn launch_with_files(world: &mut BddWorld, files: &[&str]) {
    let stage = |file: &&str| {
        let staged = world.copy_pinned_fixture(file);
        staged.unwrap_or_else(|e| panic!("stage fixture {file}: {e}"))
    };
    let staged: Vec<_> = files.iter().map(stage).collect();
    world
        .launch_app(&staged)
        .unwrap_or_else(|e| panic!("launch live window with {files:?}: {e}"));
}

/// Sorted wire `(id, transform.cells)` snapshot for every occurrence in the active assembly.
pub(crate) fn sorted_occurrence_placements(world: &BddWorld) -> Vec<(u64, [f64; 16])> {
    let mut placements: Vec<(u64, [f64; 16])> = list_occurrences(world)
        .into_iter()
        .map(|o| (o.id, o.transform.cells))
        .collect();
    placements.sort_by_key(|(id, _)| *id);
    placements
}

/// Verify the active viewport camera has finite coordinates and a non-zero view vector.
pub(crate) fn assert_camera_valid(world: &BddWorld) -> oblikovati_api::wire::CameraView {
    let camera = world
        .client()
        .expect("wire client")
        .view()
        .camera()
        .expect("view.getCamera");
    let dx = camera.eye.x - camera.target.x;
    let dy = camera.eye.y - camera.target.y;
    let dz = camera.eye.z - camera.target.z;
    let dist_sq = dx * dx + dy * dy + dz * dz;
    assert!(
        dist_sq.is_finite() && dist_sq > 1e-12,
        "expected valid non-degenerate camera, got {camera:?}"
    );
    camera
}

/// Record baseline occurrence placements and camera pose before a non-mutating UI action.
pub(crate) fn record_assembly_viewport_baseline(world: &mut BddWorld) {
    world.assembly.recorded_placements = sorted_occurrence_placements(world);
    let camera = assert_camera_valid(world);
    world.shell.cameras_before_navigation = vec![camera];
}

/// Assert active assembly occurrences and camera view still match the recorded baseline.
pub(crate) fn assert_assembly_viewport_unchanged(world: &BddWorld) {
    crate::steps::expect::active_document(world, "assembly");
    assert!(
        !world.assembly.recorded_placements.is_empty(),
        "expected baseline occurrence placements recorded before checking viewport unchanged"
    );
    assert_eq!(
        sorted_occurrence_placements(world),
        world.assembly.recorded_placements,
        "expected assembly occurrence placements to remain unchanged"
    );
    let before = world
        .shell
        .cameras_before_navigation
        .first()
        .expect("expected baseline camera recorded");
    let now = assert_camera_valid(world);
    let delta = camera_delta(before, &now);
    assert!(
        delta <= 1e-4,
        "camera changed: before={before:?}, now={now:?}"
    );
}

fn camera_delta(a: &oblikovati_api::wire::CameraView, b: &oblikovati_api::wire::CameraView) -> f64 {
    (a.eye.x - b.eye.x).abs()
        + (a.eye.y - b.eye.y).abs()
        + (a.eye.z - b.eye.z).abs()
        + (a.target.x - b.target.x).abs()
        + (a.target.y - b.target.y).abs()
        + (a.target.z - b.target.z).abs()
}

#[cfg(test)]
mod tests {
    use super::last_widget_named;
    use crate::A11yNode;

    fn node(name: &str, x: i16) -> A11yNode {
        A11yNode {
            name: name.into(),
            role: "button".into(),
            bounds: Some([x, 0, 10, 10]),
            enabled: true,
            checked: false,
            focused: false,
            value: String::new(),
            modal: false,
        }
    }

    #[test]
    fn last_widget_named_prefers_the_latest_exact_match_then_a_substring() {
        let nodes = vec![
            node("OK", 1),
            node("Cancel", 2),
            node(" ok ", 3),
            node("OK All", 4),
        ];
        assert_eq!(
            last_widget_named(&nodes, "OK").map(|n| n.bounds),
            Some(Some([3, 0, 10, 10]))
        );
        assert_eq!(
            last_widget_named(&nodes, "all").map(|n| n.name.as_str()),
            Some("OK All")
        );
        assert!(last_widget_named(&nodes, "Help").is_none());
    }
}
