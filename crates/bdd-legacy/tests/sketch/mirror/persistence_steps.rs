// SPDX-License-Identifier: GPL-2.0-only
//! Step definitions for `features/sketch/mirror` scenario 16 (save, close, and reopen persistence).
use super::ApplicationWorld;
use super::mirror_circle_measure_steps::{
    find_source_diameter_param, then_reflected_center_coords,
};
use super::mirror_helpers as h;
use crate::work_sketch::HeadSketchWork;
use cucumber::{given, then, when};
use oblikovati_gui::GuiDimensionAction;
use oblikovati_viewport::ViewportPhysicalKey;

#[given("the user finishes the sketch and saves the working native document")]
fn given_finish_sketch_and_save(world: &mut ApplicationWorld) {
    let _ = world.app().owner.finish_sketch_edit();
    world.pump(Vec::new());
    let path = h::MIRROR_MEM
        .with(|m| m.borrow().saved_path.clone())
        .or_else(super::move_helpers::saved_path)
        .or_else(|| world.saved_path.clone())
        .unwrap_or_else(|| world.scratch_folder().join("Part6.opd"));
    let document = world.active_id();
    oblikovati_api::client::Client::new(world.app().owner.document_host())
        .documents()
        .save_as(&oblikovati_api::wire::SaveDocumentAsArgs {
            document,
            new_full_document_name: path.to_string_lossy().into_owned(),
        })
        .expect("save part");
    world.saved_path = Some(path);
    world.pump(Vec::new());
}

#[given("the recorded reflected circle and source diameter edit have been saved")]
fn given_saved_part_exists(_world: &mut ApplicationWorld) {
    let path = h::MIRROR_MEM.with(|m| m.borrow().saved_path.clone().expect("saved path"));
    assert!(path.exists(), "expected saved document at {path:?}");
}

#[when("the user close and reopen the part in the same session")]
fn when_close_and_reopen_part(world: &mut ApplicationWorld) {
    let document = world.active_id();
    oblikovati_api::client::Client::new(world.app().owner.document_host())
        .documents()
        .close(&oblikovati_api::wire::CloseDocumentArgs {
            id: document,
            force: true,
        })
        .expect("close part");
    world.pump(Vec::new());
    let path = h::MIRROR_MEM.with(|m| m.borrow().saved_path.clone().expect("saved path"));
    let reopened = world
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
            .session(reopened)
            .expect("reopened session");
        session
            .snapshot()
            .sketches
            .sketches()
            .first()
            .expect("Sketch1")
            .id()
    };
    world
        .app()
        .owner
        .begin_sketch_edit(reopened, sketch_id)
        .expect("re-edit Sketch1");
    world.pump(Vec::new());
    world.remember_edited_sketch(Vec::new());
    h::zoom_all(world);
}

#[when("edit the saved sketch and inspect the source diameter dimension")]
fn when_edit_saved_sketch_and_inspect_diameter(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    let label = world
        .state()
        .dimension_labels
        .into_iter()
        .find(|l| l.text.contains("80"))
        .or_else(|| world.state().dimension_labels.into_iter().next());
    if let Some(label) = label {
        if !world.state().dimension_tool_active {
            world.key(ViewportPhysicalKey::D, false);
            world.pump(Vec::new());
        }
        world.sketch_click(label.pixel);
        world.pump(Vec::new());
    }
}

#[then("its retained value is 80 mm")]
fn then_retained_value_is_80_mm(world: &mut ApplicationWorld) {
    let param = find_source_diameter_param(world);
    let detail = oblikovati_api::client::Client::new(world.app().owner.document_host())
        .parameters()
        .get_detail(&oblikovati_api::wire::ParameterNameArgs { name: param })
        .expect("parameter detail");
    assert!(
        detail.parameter_info.expression.contains("80"),
        "expected retained 80 mm expression, got {:?}",
        detail.parameter_info.expression
    );
}

#[when("the user cancel parameter inspection and measure the reflected circle")]
fn when_cancel_inspection_and_measure_reflected(world: &mut ApplicationWorld) {
    if let Some(draft) = world.state().dimension_draft {
        let _ = world
            .app()
            .owner
            .dimension_tool_from_gui(&GuiDimensionAction::Cancel { id: draft.id });
        world.pump(Vec::new());
    }
    world.escape();
    world.pump(Vec::new());
    let g = h::current_sketch(world);
    let (_, refl) = h::find_measured_circles(&g);
    h::open_measure(world);
    h::click_circle_rim(world, refl.id, 0.0);
    let rows = world.state().measure.expect("Measure").rows;
    h::MIRROR_MEM.with(|m| m.borrow_mut().measured_reflected_rows = rows);
}

#[then("it reports diameter 80.000 mm and center (0.000, -129.560, -338.229) mm")]
fn then_reflected_reports_80_and_center(world: &mut ApplicationWorld) {
    then_reflected_center_coords(world);
    h::MIRROR_MEM.with(|m| {
        let rows = &m.borrow().measured_reflected_rows;
        assert!(
            rows.iter().any(|r| r.contains("80.000")),
            "expected diameter 80.000 mm in {rows:?}"
        );
    });
}

#[then("Measure closes and the reflected circle remains")]
fn then_measure_closes_and_reflected_remains(world: &mut ApplicationWorld) {
    assert!(world.state().measure.is_none(), "Measure closed");
    let g = h::current_sketch(world);
    assert_eq!(g.circles().len(), 2, "reflected circle remains");
}
