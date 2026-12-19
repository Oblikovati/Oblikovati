// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/assembly-constraint-set` (#4302).

mod steps_given;
mod steps_then;
mod steps_when;

use crate::{
    steps::assembly::helpers::{
        click_widget_live, double_click_widget_live, ensure_assembly_document, list_occurrences,
        open_assembly_fixture, record_wire, refresh_assembly_state, right_click_widget_live,
        wait_for_widget,
    },
    world::BddWorld,
};
use oblikovati_api::{
    json::EmptyObject,
    wire::{
        ActivateDocumentArgs, AddFlushArgs, AssemblyConstraintInfo, AssemblyHealthResult,
        ConstraintGeomRef, DocumentInfo, SaveDocumentArgs,
    },
};

pub(super) fn list_constraints(world: &BddWorld) -> Vec<AssemblyConstraintInfo> {
    world
        .client()
        .expect("wire client")
        .assembly_constraints()
        .list(&EmptyObject::default())
        .expect("assemblyConstraints.list should succeed")
        .constraints
        .unwrap_or_default()
}

pub(super) fn list_flushes(world: &BddWorld) -> Vec<AssemblyConstraintInfo> {
    list_constraints(world)
        .into_iter()
        .filter(|c| c.type_.eq_ignore_ascii_case("flush"))
        .collect()
}

pub(super) fn solve_health(world: &mut BddWorld) -> AssemblyHealthResult {
    record_wire(world, "assemblyConstraints.solve");
    world
        .client()
        .expect("wire client")
        .assembly_constraints()
        .solve(&EmptyObject::default())
        .expect("assemblyConstraints.solve should succeed")
}

pub(super) fn sync_relationships(world: &mut BddWorld) {
    let names: Vec<String> = list_constraints(world)
        .into_iter()
        .map(|c| c.name)
        .collect();
    world.assembly.relationship_names = names;
    refresh_assembly_state(world);
}

pub(super) fn open_constraint_set_dialog(world: &mut BddWorld) {
    ensure_assembly_document(world);
    click_widget_live(world, "Constrain");
    wait_for_widget(world, "Place Constraint");
    click_widget_live(world, "Constraint Set");
    world.assembly.active_dialog = Some("Place Constraint".into());
}

pub(super) fn open_staged_assembly(world: &mut BddWorld) {
    open_assembly_fixture(
        world,
        "fixtures/cad/rigid-assembly-separated-relative-candidate.oad",
    );
}

pub(super) fn add_three_flushes_wire(world: &mut BddWorld) {
    let occs = list_occurrences(world);
    let a = occs.first().expect("first occurrence").id;
    let b = occs.get(1).expect("second occurrence").id;
    for plane in ["XY Plane", "YZ Plane", "XZ Plane"] {
        add_single_flush_wire(world, a, b, plane, 0.0);
    }
    sync_relationships(world);
}

fn add_single_flush_wire(world: &mut BddWorld, a: u64, b: u64, plane: &str, offset: f64) {
    record_wire(world, "assemblyConstraints.addFlush");
    world
        .client()
        .expect("wire client")
        .assembly_constraints()
        .add_flush(&AddFlushArgs {
            a: ConstraintGeomRef {
                occurrence: a,
                entity: plane.to_owned(),
            },
            b: ConstraintGeomRef {
                occurrence: b,
                entity: plane.to_owned(),
            },
            offset,
        })
        .unwrap_or_else(|e| panic!("assemblyConstraints.addFlush({plane}): {e}"));
}

pub(super) fn browser_flush_names(world: &BddWorld) -> Vec<String> {
    let nodes = world.query_widgets().expect("query live AccessKit widgets");
    let mut out = Vec::new();
    for n in &nodes {
        if let Some(prefix) = n.name.split_whitespace().next()
            && prefix.starts_with("Flush:")
            && !out.iter().any(|existing| existing == prefix)
        {
            out.push(prefix.to_owned());
        }
    }
    out
}

pub(super) fn flush_name_at(world: &BddWorld, idx: usize) -> String {
    let names = browser_flush_names(world);
    if let Some(name) = names.get(idx) {
        return name.clone();
    }
    let flushes = list_flushes(world);
    flushes
        .get(idx)
        .unwrap_or_else(|| panic!("expected Flush at index {idx}, found {}", flushes.len()))
        .name
        .clone()
}

pub(super) fn open_flush_edit_at(world: &mut BddWorld, idx: usize) {
    let name = flush_name_at(world, idx);
    double_click_widget_live(world, &name);
    wait_for_widget(world, "Edit Constraint");
    world.assembly.active_dialog = Some("Edit Constraint".into());
}

pub(super) fn toggle_flush_suppress_menu(world: &mut BddWorld, idx: usize) {
    let name = flush_name_at(world, idx);
    right_click_widget_live(world, &name);
    click_widget_live(world, "Suppress");
    sync_relationships(world);
}

pub(super) fn enter_text_in_widget(world: &mut BddWorld, widget: &str, text: &str) {
    click_widget_live(world, widget);
    let ctrl = crate::named_key_keysym("ctrl").expect("ctrl keysym");
    let key_a = crate::named_key_keysym("a").expect("a keysym");
    world
        .key_combo(&[ctrl], key_a)
        .unwrap_or_else(|e| panic!("select all in {widget:?}: {e}"));
    world
        .tap_key("BackSpace")
        .unwrap_or_else(|e| panic!("clear {widget:?}: {e}"));
    world
        .type_text(text)
        .unwrap_or_else(|e| panic!("type {text:?} into {widget:?}: {e}"));
    world
        .tap_key("Return")
        .unwrap_or_else(|e| panic!("confirm {widget:?} with Return: {e}"));
}

pub(super) fn click_viewport_center(world: &mut BddWorld) {
    let center = world
        .shell
        .os_window
        .as_ref()
        .expect("live OS window bounds required for viewport click")
        .center();
    world
        .click_at(center)
        .unwrap_or_else(|e| panic!("click viewport center {center:?}: {e}"));
}

pub(super) fn create_ucs_in_staged_component(world: &mut BddWorld) {
    open_staged_assembly(world);
    let docs = list_documents(world);
    let part_id = staged_document_id(&docs, ".opd", "part", "component");
    let asm_id = staged_document_id(&docs, ".oad", "assembly", "assembly");
    activate_document(world, part_id, "activate staged component");
    place_part_ucs_live(world);
    world
        .client()
        .expect("wire client")
        .documents()
        .save(&SaveDocumentArgs { document: part_id })
        .expect("save staged component");
    activate_document(world, asm_id, "reactivate staged assembly");
    refresh_assembly_state(world);
}

/// Lists every open document over the wire.
fn list_documents(world: &BddWorld) -> Vec<DocumentInfo> {
    world
        .client()
        .expect("wire client")
        .documents()
        .list()
        .expect("documents.list")
        .documents
        .unwrap_or_default()
}

/// Finds the staged fixture document by file extension or document type; the UCS
/// round-trip needs both the component and its owning assembly.
fn staged_document_id(docs: &[DocumentInfo], ext: &str, type_: &str, label: &str) -> u64 {
    docs.iter()
        .find(|d| d.name.to_ascii_lowercase().contains(ext) || d.type_.eq_ignore_ascii_case(type_))
        .unwrap_or_else(|| panic!("expected staged {ext} {label} in {docs:?}"))
        .id
}

/// Activates one document over the wire, panicking with the caller's step context.
fn activate_document(world: &mut BddWorld, id: u64, context: &str) {
    world
        .client()
        .expect("wire client")
        .documents()
        .activate(&ActivateDocumentArgs { id })
        .expect(context);
}

fn place_part_ucs_live(world: &mut BddWorld) {
    if world.find_widget("UCS1").is_ok() {
        return;
    }
    zoom_all_before_ucs_pick(world);
    open_ucs_command(world);
    let (vx, vy) = ucs_pick_anchor(world);
    pick_ucs_origin_vertex(world, vx, vy);
    world
        .click_at([vx.saturating_add(60), vy])
        .expect("pick UCS X axis");
    std::thread::sleep(std::time::Duration::from_millis(80));
    world
        .click_at([vx, vy.saturating_sub(60)])
        .expect("pick UCS Y axis");
    wait_for_widget(world, "UCS1");
}

/// Viewport anchor (2/3 across, half down the window) the UCS picks are made around.
fn ucs_pick_anchor(world: &BddWorld) -> (i16, i16) {
    let win = world
        .shell
        .os_window
        .as_ref()
        .expect("live OS window bounds")
        .bounds;
    let vx = win[0].saturating_add(win[2] * 2 / 3);
    let vy = win[1].saturating_add(win[3] / 2);
    (vx, vy)
}

/// Frames the whole part so the origin-vertex search below hits visible geometry.
fn zoom_all_before_ucs_pick(world: &mut BddWorld) {
    world
        .client()
        .expect("wire client")
        .commands()
        .execute(&oblikovati_api::wire::ExecuteCommandArgs {
            id: "View.ZoomAll".into(),
        })
        .unwrap_or_else(|e| panic!("View.ZoomAll before the UCS pick failed: {e}"));
}

/// Starts the UCS command, expanding the Work Features group first when it hides the button.
fn open_ucs_command(world: &mut BddWorld) {
    if world.find_widget("UCS").is_err() && world.find_widget("Work Features").is_ok() {
        click_widget_live(world, "Work Features");
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    click_widget_live(world, "UCS");
    wait_for_widget(world, "Select origin vertex for UCS");
}

/// Searches growing rings around the viewport anchor until a click lands on a vertex.
fn pick_ucs_origin_vertex(world: &mut BddWorld, vx: i16, vy: i16) {
    for radius in [0i16, 20, 40, 65, 90, 120, 155, 190] {
        if pick_ucs_origin_on_ring(world, vx, vy, radius) {
            return;
        }
    }
}

/// Clicks each probe of one ring; true once the command advances to the X-axis prompt.
fn pick_ucs_origin_on_ring(world: &mut BddWorld, vx: i16, vy: i16, radius: i16) -> bool {
    for (dx, dy) in ucs_ring_offsets(radius) {
        let pt = [vx.saturating_add(dx), vy.saturating_add(dy)];
        world.click_at(pt).expect("pick UCS origin vertex");
        std::thread::sleep(std::time::Duration::from_millis(35));
        if world.find_widget("Specify X-axis").is_ok() {
            return true;
        }
        if radius == 0 {
            return false;
        }
    }
    false
}

/// The nine probe offsets (centre, axes, diagonals) of one search ring.
fn ucs_ring_offsets(radius: i16) -> [(i16, i16); 9] {
    [
        (0, 0),
        (radius, 0),
        (-radius, 0),
        (0, radius),
        (0, -radius),
        (radius, radius),
        (-radius, -radius),
        (radius, -radius),
        (-radius, radius),
    ]
}

pub(super) fn click_assembly_ucs(world: &mut BddWorld) {
    click_widget_live(world, "UCS1");
}

fn find_ucs_after_occurrence(world: &BddWorld, occ_name: &str) -> Option<[i16; 4]> {
    let nodes = world.query_widgets().expect("query live AccessKit widgets");
    nodes
        .iter()
        .skip_while(|n| !n.name.eq_ignore_ascii_case(occ_name))
        .skip(1)
        .find(|n| n.name.eq_ignore_ascii_case("UCS1"))
        .and_then(|n| n.bounds)
}

pub(super) fn click_occurrence_ucs(world: &mut BddWorld, occ_name: &str) {
    expand_occurrence_row_if_needed(world, occ_name);
    let mut collapsed_rels = false;
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
    loop {
        let Some(b) = find_ucs_after_occurrence(world, occ_name) else {
            assert!(
                std::time::Instant::now() < deadline,
                "expected UCS1 under occurrence {occ_name:?}"
            );
            std::thread::sleep(std::time::Duration::from_millis(50));
            continue;
        };
        if !collapsed_rels && ucs_row_near_window_bottom(world, b) {
            collapsed_rels = true;
            collapse_relationships_branch(world);
            continue;
        }
        click_occurrence_ucs_row(world, b);
        return;
    }
}

/// Clicks the centre of the located occurrence UCS1 row.
fn click_occurrence_ucs_row(world: &mut BddWorld, b: [i16; 4]) {
    let pt = [b[0].saturating_add(b[2] / 2), b[1].saturating_add(b[3] / 2)];
    world.click_at(pt).expect("click occurrence UCS1 row");
}

/// Expands the occurrence row when its UCS1 child is not yet listed in the browser.
fn expand_occurrence_row_if_needed(world: &mut BddWorld, occ_name: &str) {
    if find_ucs_after_occurrence(world, occ_name).is_some() {
        return;
    }
    let occ = wait_for_widget(world, occ_name);
    let b = occ.bounds.expect("occurrence bounds");
    let arrow = [b[0].saturating_add(8), b[1].saturating_add(b[3] / 2)];
    world.click_at(arrow).expect("expand occurrence row");
    std::thread::sleep(std::time::Duration::from_millis(100));
}

/// True when the UCS1 row is clipped by (or within 24 px of) the window bottom.
fn ucs_row_near_window_bottom(world: &BddWorld, b: [i16; 4]) -> bool {
    let win_bottom = world
        .shell
        .os_window
        .as_ref()
        .map(|w| w.bounds[1].saturating_add(w.bounds[3]))
        .unwrap_or(768);
    b[1].saturating_add(b[3]) > win_bottom.saturating_sub(24)
}

/// Collapses the Relationships branch so the occurrence UCS row scrolls into view.
fn collapse_relationships_branch(world: &mut BddWorld) {
    let Ok(rel) = world.find_widget("Relationships") else {
        return;
    };
    let Some(rb) = rel.bounds else {
        return;
    };
    let arrow = [rb[0].saturating_add(8), rb[1].saturating_add(rb[3] / 2)];
    world
        .click_at(arrow)
        .expect("click Relationships collapse arrow");
    std::thread::sleep(std::time::Duration::from_millis(80));
}

pub(super) fn wait_browser_flushes_at_least(world: &BddWorld, min_count: usize) -> usize {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
    loop {
        let count = count_browser_flushes(world);
        if count >= min_count || std::time::Instant::now() >= deadline {
            return count;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
}

pub(super) fn count_browser_flushes(world: &BddWorld) -> usize {
    let nodes = world.query_widgets().expect("query live AccessKit widgets");
    let mut names = std::collections::BTreeSet::new();
    for n in &nodes {
        if let Some(prefix) = n.name.split_whitespace().next()
            && prefix.starts_with("Flush:")
        {
            names.insert(prefix.to_owned());
        }
    }
    names.len()
}
