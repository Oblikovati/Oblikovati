// SPDX-License-Identifier: GPL-2.0-only
//! The part of a scenario, and its geometry that follows the parameters.

use crate::steps::shell::{live_controls, shared};
use crate::world::BddWorld;
use cucumber::{given, then};
use oblikovati_api::{
    types::{VariantValue, WORK_PLANE_OFFSET},
    wire::{BodyRangeBoxArgs, CreateWorkPlaneArgs, ListPropertiesArgs, SketchArgs},
};
use oblikovati_bdd_core::steps::sketch::primitives_group::rect_shape;

/// The wire has lengths in centimeters.
const MM: f64 = 10.;
/// The shown values have three decimals.
const NEAR_MM: f64 = 0.001;

/// Open the window with its button; an open window stays.
pub(super) fn open_parameters(world: &mut BddWorld) {
    if live_controls::control(world, "text", "Keyword").is_err() {
        live_controls::click(world, "button", "Parameters");
    }
    let _ = live_controls::await_control(world, "text", "Keyword");
}

#[given(expr = "the Parameters window is open on the part {string}")]
fn open_part(world: &mut BddWorld, fixture: String) {
    shared::ensure_app_running(world);
    let copy = world.copy_pinned_fixture(&fixture);
    let copy = copy.expect("copy the fixture");
    super::files::open(world, copy.to_string_lossy().into_owned());
    world.shell.staged_document_path = Some(copy);
    open_parameters(world);
}

/// The offset is an equation, as the user writes it in the mini-toolbar.
#[given(expr = "the part has a work plane with the offset {string} from the XY plane")]
fn offset_plane(world: &mut BddWorld, offset: String) {
    let args = CreateWorkPlaneArgs {
        kind: WORK_PLANE_OFFSET.0.into_owned(),
        refs: Some(vec!["origin/plane/xy".into()]),
        offset,
        ..Default::default()
    };
    let client = world.client().expect("wire client");
    let made = client.work_planes().create(&args);
    made.unwrap_or_else(|cause| panic!("workPlanes.create({args:?}): {cause}"));
}

#[then(expr = "the last work plane is {float} mm above the XY plane")]
fn plane_height(world: &mut BddWorld, millimeters: f64) {
    live_controls::eventually("height of the work plane", || {
        let listed = world.client()?.work_planes().list();
        let planes = listed.map_err(|cause| cause.to_string())?.planes;
        let last = planes.unwrap_or_default().pop().ok_or("a work plane")?;
        let height = last.origin.as_deref().and_then(|origin| origin.get(2));
        expect_length(height.copied(), millimeters)
    });
}

/// The property is the one that the export mark of the parameter makes.
#[then(expr = "the parameter {string} gives the document property {string}")]
fn document_property(world: &mut BddWorld, parameter: String, text: String) {
    live_controls::eventually("property of the document", || {
        let mut documents = shared::list_documents(world).into_iter();
        let active = documents.find(|document| document.active);
        let document = active.ok_or("expected an active document")?.id;
        let documents = world.client()?;
        let listed = documents
            .documents()
            .list_properties(&ListPropertiesArgs { document });
        let listed = listed.map_err(|cause| cause.to_string())?.properties;
        let mut properties = listed.unwrap_or_default().into_iter();
        let own = properties.find(|property| property.from_parameter == parameter);
        let value = own
            .ok_or("expected a property of the parameter")?
            .value
            .value;
        let message = || format!("{parameter}: expected {text:?}, got {value:?}");
        let is_shown = value == VariantValue::String(text.clone());
        is_shown.then_some(()).ok_or_else(message)
    });
}

#[then(expr = "the solid is {float} mm high")]
fn solid_height(world: &mut BddWorld, millimeters: f64) {
    live_controls::eventually("height of the solid", || {
        let args = BodyRangeBoxArgs {
            precise: true,
            ..Default::default()
        };
        let bounds = world.client()?.body().range_box(&args);
        let bounds = bounds.map_err(|cause| cause.to_string())?;
        let z = |corner: Option<Vec<f64>>| corner.and_then(|it| it.get(2).copied());
        let height = z(bounds.max).zip(z(bounds.min));
        expect_length(height.map(|(top, bottom)| top - bottom), millimeters)
    });
}

#[then(expr = "a line of the first sketch is {float} mm long")]
fn line_length(world: &mut BddWorld, millimeters: f64) {
    live_controls::eventually("length of a sketch line", || {
        let args = SketchArgs { sketch_index: 0 };
        let listed = world.client()?.sketch().entities(&args);
        let entities = listed.map_err(|cause| cause.to_string())?.entities;
        let mut lines = entities.unwrap_or_default();
        lines.retain(|entity| entity.kind == "line");
        let lengths = lines.iter().map(|line| {
            let [start, end] = rect_shape::ends_of(line);
            (end[0] - start[0]).hypot(end[1] - start[1])
        });
        let lengths: Vec<_> = lengths.collect();
        let mut near = lengths.iter();
        let is_there = near.any(|length| expect_length(Some(*length), millimeters).is_ok());
        let message = || format!("expected {millimeters} mm, got {lengths:?} cm");
        is_there.then_some(()).ok_or_else(message)
    });
}

fn expect_length(centimeters: Option<f64>, millimeters: f64) -> Result<(), String> {
    let found = centimeters.ok_or("expected a length, found none")? * MM;
    let message = || format!("expected {millimeters} mm, got {found} mm");
    let is_near = (found - millimeters).abs() <= NEAR_MM;
    is_near.then_some(()).ok_or_else(message)
}

#[test]
fn a_length_of_the_wire_is_in_centimeters() {
    assert_eq!(expect_length(Some(2.5), 25.), Ok(()));
    assert!(expect_length(Some(2.5), 2.5).is_err());
    assert!(expect_length(None, 1.).is_err());
}
