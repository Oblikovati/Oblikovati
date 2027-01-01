// SPDX-License-Identifier: GPL-2.0-only
//! Steps for the lists of canvases, layer categories, construction planes, and cross sections, and
//! for the control panel (#4304).

use super::win_history_obj::click_row;
use crate::steps::{
    advanced_surfacing::{
        audit::{
            collections::{
                add_flat_patch, body_box, body_keys, create_collection, find_collection,
            },
            drawn_panels::assert_drawn,
            saved_planes::create_named_plane,
        },
        canvas_marks::{CanvasFile, assert_canvas_at, import_canvas, write_picture},
        eval::blackbox::ensure_part_doc,
        geometry_probe::{edge_samples, nearest_on_surface},
        shared::{click_ui_widget, create_nurbs_primitive, list_model_features, send_key},
        tool_windows::{enter, fill_field, fill_tool, open_tool, set_checked},
    },
    expect,
    shell::live_controls::click,
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

/// The large canvas goes around the small one.
const CANVASES: [CanvasFile; 2] = [
    CanvasFile {
        name: "side-view",
        side: 256,
        ink: [220, 60, 20],
    },
    CanvasFile {
        name: "top-view",
        side: 96,
        ink: [30, 90, 220],
    },
];
/// A place that only the large canvas has, and a place that the two have.
const IN_LARGE: [f64; 3] = [2.5, 2.0, 0.0];
const IN_BOTH: [f64; 3] = [0.6, 0.5, 0.0];
const LISTER: &str = "Canvas Lister";
const LAYERS: [&str; 4] = ["Layer1", "Layer2", "Layer3", "Layer4"];
const PLANES: [(&str, f64); 2] = [("FirstPlane", 1.0), ("SecondPlane", 2.0)];
const XY_PLANE: &str = "XY Plane";
const TESSELLATED: &str = "TolerancedPatch";
const SECTIONED: &str = "CrossSectionBody";
/// Distance between two cross sections: 50 mm.
const STEP_CM: f64 = 5.0;

fn surface_on(layer: &str) -> String {
    format!("SurfaceOn{layer}")
}

/// Add a layer with one surface. The surfaces of the layers are side by side.
fn add_layer(world: &mut BddWorld, layer: &str) {
    let start = 15.0 * list_model_features(world).len() as f64;
    let surface = surface_on(layer);
    add_flat_patch(world, &surface, [start, start + 10.0], [0.0, 10.0]);
    let keys = body_keys(world, &[&surface]);
    create_collection(world, layer, None, Some(keys));
}

fn add_category(world: &mut BddWorld, name: &str, layers: &[&str]) {
    open_tool(world, "Categories Lister");
    click_ui_widget(world, "New Category");
    fill_field(world, "Name", name);
    for layer in layers {
        set_checked(world, &format!("Layer {layer}"), true);
    }
    expect::field_value(world, "Category", name);
}

#[given("two canvases")]
fn given_two_canvases(world: &mut BddWorld) {
    for canvas in &CANVASES {
        import_canvas(world, canvas);
    }
}

#[given("a linked canvas whose source file was modified after import")]
fn given_linked_canvas_modified(world: &mut BddWorld) {
    let [canvas, _] = CANVASES;
    import_canvas(world, &canvas);
    open_tool(world, LISTER);
    expect::text_shown(world, &[&check_box(&canvas), "Linked file"]);
    click_ui_widget(world, "OK");
    let ink = [20, 200, 60];
    write_picture(world, &CanvasFile { ink, ..canvas });
}

#[when(regex = r"^I open the [Cc]anvas [Ll]ister$")]
fn when_open_canvas_lister(world: &mut BddWorld) {
    open_tool(world, LISTER);
}

#[then("both canvases are listed with visibility controls")]
fn then_both_canvases_listed(world: &mut BddWorld) {
    let [large, small] = &CANVASES;
    expect::widget_checked(world, &[&check_box(large), &check_box(small)], true);
    hide_canvas(world, large);
    assert_canvas_at(world, large, IN_LARGE, false);
    assert_canvas_at(world, small, IN_BOTH, true);
    open_tool(world, LISTER);
    expect::widget_checked(world, &[&check_box(small)], true);
    hide_canvas(world, small);
    assert_canvas_at(world, small, IN_BOTH, false);
}

/// The name of the check box of a canvas in the list.
fn check_box(canvas: &CanvasFile) -> String {
    format!("Show {}", canvas.name)
}

/// Clear the check box of the canvas in the open list, and accept the list.
fn hide_canvas(world: &mut BddWorld, canvas: &CanvasFile) {
    set_checked(world, &check_box(canvas), false);
    click_ui_widget(world, "OK");
}

#[then(r#"the canvas row shows "File out-of-date""#)]
fn then_canvas_out_of_date(world: &mut BddWorld) {
    expect::text_shown(world, &[&check_box(&CANVASES[0]), "File out-of-date"]);
}

#[given("four layers")]
fn given_four_layers(world: &mut BddWorld) {
    for layer in LAYERS {
        add_layer(world, layer);
    }
}

#[when("I create a category holding two of them and hide it")]
fn when_create_category_and_hide(world: &mut BddWorld) {
    add_category(world, "Trim category", &LAYERS[..2]);
    click_ui_widget(world, "Hide");
    // The open panel is above a part of the model.
    click_ui_widget(world, "OK");
}

#[then("both layers are hidden")]
fn then_both_layers_hidden(world: &mut BddWorld) {
    for (index, layer) in LAYERS.into_iter().enumerate() {
        let is_visible = find_collection(world, layer).visible;
        assert_eq!(is_visible, index >= 2, "layer {layer:?}: visible");
        assert_drawn(world, &surface_on(layer), index >= 2);
    }
}

#[given(regex = r#"^category "([^"]+)" contains two layers$"#)]
fn given_category_with_two_layers(world: &mut BddWorld, cat_name: String) {
    for layer in &LAYERS[..2] {
        add_layer(world, layer);
    }
    add_category(world, &cat_name, &LAYERS[..2]);
}

#[when("I delete the category")]
fn when_delete_category(world: &mut BddWorld) {
    open_tool(world, "Categories Lister");
    click_ui_widget(world, "Delete");
}

#[then("both layers still exist")]
fn then_both_layers_still_exist(world: &mut BddWorld) {
    for layer in &LAYERS[..2] {
        let members = find_collection(world, layer).body_keys;
        let wanted = body_keys(world, &[&surface_on(layer)]);
        assert_eq!(members, Some(wanted), "surfaces of the layer {layer:?}");
    }
    expect::browser_rows(world, &LAYERS[..2], true);
}

#[given("the control panel is hidden")]
fn given_control_panel_hidden(world: &mut BddWorld) {
    ensure_part_doc(world);
    expect::panel_open(world, &["Control Panel"], false);
}

#[then("the control panel is docked beside the windows")]
fn then_control_panel_docked(world: &mut BddWorld) {
    expect::panel_open(world, &["Control Panel"], true);
}

#[given(regex = r"^Global Tessellation is on with Tolerance ([0-9.]+)$")]
fn given_global_tessellation_on(world: &mut BddWorld, tol: f64) {
    ensure_part_doc(world);
    open_tool(world, "Control Panel");
    click_ui_widget(world, "Global Tessellation");
    enter(world, "Tolerance", &tol.to_string());
}

#[when(regex = r"^a surface has its own tolerance of ([0-9.]+)$")]
fn when_surface_own_tolerance(world: &mut BddWorld, surf_tol: f64) {
    create_nurbs_primitive(world, "cylinder", TESSELLATED);
    click_row(world, TESSELLATED);
    open_tool(world, "Information Window");
    enter(world, "Tolerance", &surf_tol.to_string());
}

#[then(regex = r"^the surface is tessellated at ([0-9.]+)$")]
fn then_surface_tessellated_at(world: &mut BddWorld, expected: f64) {
    open_tool(world, "Information Window");
    expect::field_value(world, "Tessellation Tolerance", &expected.to_string());
}

#[given("two construction planes")]
fn given_two_cplanes(world: &mut BddWorld) {
    for (name, height) in PLANES {
        create_named_plane(world, name, height);
    }
}

#[when("I activate the second plane in the editor")]
fn when_activate_second_cplane(world: &mut BddWorld) {
    open_tool(world, "Construction Plane Editor");
    click_ui_widget(world, PLANES[1].0);
    click_ui_widget(world, "Activate");
}

#[then("it becomes the active modeling plane")]
fn then_second_cplane_active(world: &mut BddWorld) {
    expect::text_shown(world, &[PLANES[1].0, "Active"]);
}

#[when("I try to delete the default XY plane")]
fn when_try_delete_default_xy(world: &mut BddWorld) {
    click(world, "tree item", XY_PLANE);
    send_key(world, "Delete");
}

#[then("it is not deleted and a message explains default planes are protected")]
fn then_default_xy_protected(world: &mut BddWorld) {
    expect::text_shown(world, &["protected"]);
    let client = world.client().expect("wire client");
    let planes = client.work_planes().list().expect("workPlanes.list").planes;
    let planes = planes.unwrap_or_default();
    assert!(
        planes
            .iter()
            .any(|plane| plane.is_origin && plane.name == XY_PLANE),
        "expected {XY_PLANE:?} in {planes:?}"
    );
}

/// A new window shows bodies with shading.
#[given("a shaded body")]
fn given_shaded_body(world: &mut BddWorld) {
    create_nurbs_primitive(world, "cube", SECTIONED);
}

#[when("I create cross sections every 50 mm along X")]
fn when_create_cross_sections_x(world: &mut BddWorld) {
    fill_tool(world, "Cross Section Editor", &[("X Step", "50 mm")]);
}

#[then("section lines are drawn on the body")]
fn then_section_lines_drawn(world: &mut BddWorld) {
    expect::text_shown(world, &["X Sections"]);
}

#[given("visual cross sections exist on a surface")]
fn given_visual_cross_sections(world: &mut BddWorld) {
    create_nurbs_primitive(world, "plane", SECTIONED);
    when_create_cross_sections_x(world);
}

#[when("I promote them")]
fn when_promote_cross_sections(world: &mut BddWorld) {
    open_tool(world, "Cross Section Editor");
    click_ui_widget(world, "Promote");
}

#[then("one NURBS curve per section is created within tolerance")]
fn then_one_nurbs_curve_per_section(world: &mut BddWorld) {
    let [low, high] = body_box(world, SECTIONED);
    let features = list_model_features(world);
    let names: Vec<_> = features.iter().map(|f| f.name.as_str()).collect();
    let curves: Vec<_> = names.iter().filter(|name| **name != SECTIONED).collect();
    let steps = ((high[0] - low[0]) / STEP_CM).floor() as usize;
    assert_eq!(curves.len(), steps + 1, "section curves in {names:?}");
    for name in curves {
        let points = edge_samples(world, name, 0, 9);
        let (gap, _) = nearest_on_surface(world, SECTIONED, &points);
        assert!(gap < 1e-3, "{name:?} is {gap} cm from the surface");
    }
}
