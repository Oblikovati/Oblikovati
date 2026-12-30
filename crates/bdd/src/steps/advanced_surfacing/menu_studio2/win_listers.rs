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
        eval::blackbox::ensure_part_doc,
        geometry_probe::{edge_samples, nearest_on_surface},
        shared::{click_ui_widget, create_nurbs_primitive, list_model_features, send_key},
        tool_windows::{enter, fill_tool, open_tool},
    },
    expect,
    shell::live_controls::click,
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

const CANVASES: [&str; 2] = ["side-view", "top-view"];
const LAYERS: [&str; 4] = ["Layer1", "Layer2", "Layer3", "Layer4"];
const PLANES: [(&str, f64); 2] = [("FirstPlane", 1.0), ("SecondPlane", 2.0)];
const XY_PLANE: &str = "XY Plane";
const TESSELLATED: &str = "TolerancedPatch";
const SECTIONED: &str = "CrossSectionBody";
/// Distance between two cross sections: 50 mm.
const STEP_CM: f64 = 5.0;

/// Write a picture of 8 x 8 points with one grey value, and return its path.
fn write_picture(world: &mut BddWorld, name: &str, grey: u8) -> String {
    let folder = world.ensure_scratch_dir().expect("scenario scratch dir");
    let path = folder.join(format!("{name}.png"));
    let file = std::fs::File::create(&path).unwrap_or_else(|e| panic!("create {path:?}: {e}"));
    let mut picture = png::Encoder::new(file, 8, 8);
    picture.set_color(png::ColorType::Grayscale);
    let mut lines = picture.write_header().expect("header of the picture");
    lines
        .write_image_data(&[grey; 64])
        .unwrap_or_else(|e| panic!("write {path:?}: {e}"));
    drop(lines);
    path.to_string_lossy().into_owned()
}

fn import_canvas(world: &mut BddWorld, name: &str) {
    ensure_part_doc(world);
    let path = write_picture(world, name, 90);
    fill_tool(world, "Import Canvas", &[("File", &path)]);
}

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
    enter(world, "Name", name);
    for layer in layers {
        click_ui_widget(world, layer);
    }
    click_ui_widget(world, "Add Layers");
}

#[given("two canvases")]
fn given_two_canvases(world: &mut BddWorld) {
    for name in CANVASES {
        import_canvas(world, name);
    }
}

#[given("a linked canvas whose source file was modified after import")]
fn given_linked_canvas_modified(world: &mut BddWorld) {
    import_canvas(world, CANVASES[0]);
    write_picture(world, CANVASES[0], 200);
}

#[when(regex = r"^I open the [Cc]anvas [Ll]ister$")]
fn when_open_canvas_lister(world: &mut BddWorld) {
    open_tool(world, "Canvas Lister");
}

#[then("both canvases are listed with visibility controls")]
fn then_both_canvases_listed(world: &mut BddWorld) {
    expect::text_shown(world, &CANVASES);
    expect::widget_checked(world, &["Visible"], true);
}

#[then(r#"the canvas row shows "File out-of-date""#)]
fn then_canvas_out_of_date(world: &mut BddWorld) {
    expect::text_shown(world, &[CANVASES[0], "File out-of-date"]);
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
