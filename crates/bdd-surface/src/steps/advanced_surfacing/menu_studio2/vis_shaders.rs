// SPDX-License-Identifier: GPL-2.0-only
//! Steps that assign, edit, list, and merge shaders. A shader is an appearance here (#4304).

use super::shown::{assert_new_colour, assert_same_colour, remember_colour};
use crate::steps::{
    advanced_surfacing::{
        audit::{
            collections::{add_flat_patch, body_box, body_keys},
            drawn_panels::{area_at, click_place, look_down_at},
            notes::{recall, remember},
        },
        domain_checks::create_keypoint_line,
        edit_panel::{set_open_choice, show_field},
        eval::blackbox::create_studio_appearance,
        shared::{click_ui_widget, create_nurbs_primitive, send_key},
        tool_windows::{enter, fill_tool, open_tool, window_opens},
    },
    drawing::frame_probe::pictures_at,
    expect,
    shell::appearance::open_browser,
    shell::live_controls::{
        await_absent, await_control, click, click_menu_row, click_node, control, eventually, nodes,
    },
};
use crate::{a11y::A11yNode, world::BddWorld};
use cucumber::{given, then, when};
use oblikovati_api::{
    types::{Color3, OpenPBRBase},
    wire::{AppearanceInfo, AssignAppearanceArgs, UpdateAppearanceArgs},
};
use std::path::PathBuf;

/// The binding of "a picked surface" in `shared_steps.rs` makes this surface.
const PICKED: &str = "Srf1";
pub(super) const SHADER: &str = "StudioShader";
const CURVE: &str = "UnshadedCurve";
const MERGED: [&str; 2] = ["Shader A", "Shader B"];
const SURFACES: [&str; 2] = ["SurfaceA", "SurfaceB"];
/// A basic colour of the colour dialog.
const NEW_COLOUR: [u8; 3] = [0, 128, 192];
const RED: [f32; 3] = [0.8, 0.05, 0.05];
const GREEN: [f32; 3] = [0.05, 0.6, 0.1];
const LIBRARY_MATERIAL: &str = "Copper";
const LIBRARY_CATEGORY: &str = "Metals";
const LIBRARY_FOLDER: &str = "shader-library";
const LIBRARY_FILE: &str = "red.shader";

fn library_folder(world: &mut BddWorld) -> PathBuf {
    let folder = world.ensure_scratch_dir().expect("scenario scratch dir");
    folder.join(LIBRARY_FOLDER)
}

/// A row of a list is there one frame after the window opens.
fn right_click(world: &mut BddWorld, name: &str) {
    await_control(world, "list item", name);
    let clicked = world.right_click_widget(name);
    clicked.unwrap_or_else(|e| panic!("right-click {name:?}: {e}"));
}

/// Add the shader `name` with a colour that is not the default one.
fn create_shader(world: &mut BddWorld, name: &str, [r, g, b]: [f32; 3]) {
    create_studio_appearance(world, name);
    let args = with_colour(find_shader(world, name), Color3 { r, g, b });
    let client = world.client().expect("wire client");
    let updated = client.appearances().update(&args);
    updated.unwrap_or_else(|e| panic!("appearances.update({name:?}): {e}"));
}

/// The shader `look` with the base colour `color` and no other change.
fn with_colour(look: AppearanceInfo, color: Color3) -> UpdateAppearanceArgs {
    UpdateAppearanceArgs {
        id: look.id,
        display_name: look.display_name,
        base: OpenPBRBase { color, ..look.base },
        specular: look.specular,
        transmission: look.transmission,
        subsurface: look.subsurface,
        coat: look.coat,
        fuzz: look.fuzz,
        thin_film: look.thin_film,
        emission: look.emission,
        geometry: look.geometry,
    }
}

/// Give the surface `surface` the shader `shader`, for the start of a scenario.
fn assign(world: &BddWorld, shader: &str, surface: &str) {
    let args = AssignAppearanceArgs {
        scope: "body".into(),
        key: body_keys(world, &[surface]).remove(0),
        appearance_id: find_shader(world, shader).id,
    };
    let client = world.client().expect("wire client");
    let assigned = client.appearances().assign(&args);
    assigned.unwrap_or_else(|e| panic!("appearances.assign({args:?}): {e}"));
}

/// The colour in the open editor, for example "RGB 0 128 192".
fn shown_colour(world: &BddWorld) -> String {
    await_control(world, "button", "Generic Color").value
}

fn open_shader_editor(world: &mut BddWorld) {
    open_browser(world);
    right_click(world, SHADER);
    click_menu_row(world, "Edit");
}

/// The browser lists the appearances that the part uses, thus one surface has the shader.
fn use_new_shader(world: &mut BddWorld) {
    create_shader(world, SHADER, RED);
    add_flat_patch(world, "ShadedPatch", [30.0, 40.0], [0.0, 10.0]);
    assign(world, SHADER, "ShadedPatch");
}

/// The editor of a new shader with a red colour is open.
fn edit_shader(world: &mut BddWorld) {
    use_new_shader(world);
    open_shader_editor(world);
}

/// The editor behind the colour dialog has a button with the same name.
fn is_inside(node: &A11yNode, window: &A11yNode) -> bool {
    let (Some([x, y, _, _]), Some([left, top, width, height])) = (node.bounds, window.bounds)
    else {
        return false;
    };
    (left..left + width).contains(&x) && (top..top + height).contains(&y)
}

fn accept_colour(world: &mut BddWorld) {
    let answer = eventually("answer of the colour dialog", || {
        let window = control(world, "dialog", "Color")?;
        let is_it = |node: &A11yNode| node.name == "OK" && is_inside(node, &window);
        let found = nodes(world).into_iter().find(is_it);
        found.ok_or_else(|| "expected OK in the dialog".into())
    });
    click_node(world, &answer);
    await_absent(world, "dialog", "Color");
}

/// Choose `colour` in the colour dialog of the open editor.
fn choose_colour(world: &mut BddWorld, [r, g, b]: [u8; 3]) {
    click(world, "button", "Generic Color");
    let end = format!("({r}, {g}, {b})");
    let swatch = eventually("colour swatch", || {
        let is_it =
            |node: &A11yNode| node.name.starts_with("basic color") && node.name.ends_with(&end);
        let found = nodes(world).into_iter().find(is_it);
        found.ok_or_else(|| format!("expected a swatch {end}"))
    });
    click_node(world, &swatch);
    accept_colour(world);
}

/// The checker of the shader changes its colour `2 * repeats` times across the surface along U.
fn assert_checks(world: &mut BddWorld, repeats: usize) {
    let [low, high] = body_box(world, PICKED);
    let middle = std::array::from_fn(|axis| (low[axis] + high[axis]) / 2.0);
    look_down_at(world, middle);
    let count = 2 * repeats;
    let step = (high[0] - low[0]) / count as f64;
    let y = low[1] + step / 2.0;
    let centre = |index: usize| [low[0] + (index as f64 + 0.5) * step, y, high[2]];
    let places = (0..count).map(|index| area_at(world, centre(index)));
    let places: Vec<_> = places.collect();
    let pictures = pictures_at(world, &places, 1);
    let is_light = |index: usize| pictures[index][0][0] > 128;
    let changes = (1..count).filter(|index| is_light(*index) != is_light(index - 1));
    let changes = changes.count();
    assert_eq!(changes, count - 1, "changes of colour in {pictures:?}");
}

/// Give the picked surface the document appearance `shader`, as a user does in the browser.
///
/// # Example
/// `assign_to_picked(world, SHADER);`
pub(super) fn assign_to_picked(world: &mut BddWorld, shader: &str) {
    open_browser(world);
    right_click(world, shader);
    click_menu_row(world, "Assign to Selection");
}

fn find_shader(world: &BddWorld, shader: &str) -> AppearanceInfo {
    let client = world.client().expect("wire client");
    let listed = client.appearances().list().expect("appearances.list");
    let listed = listed.appearances.unwrap_or_default();
    let found = listed.iter().find(|look| look.display_name == shader);
    let found = found.unwrap_or_else(|| panic!("expected appearance {shader:?} in {listed:?}"));
    found.clone()
}

/// Paint the picked surface with a shader of the supplied library.
fn paint_from_supplied_library(world: &mut BddWorld) {
    open_tool(world, "Apply Shaders");
    set_open_choice(world, "Library", LIBRARY_CATEGORY);
    show_field(world, LIBRARY_MATERIAL);
    click_ui_widget(world, LIBRARY_MATERIAL);
    click_middle_of_picked(world);
    click_ui_widget(world, "OK");
}

fn click_middle_of_picked(world: &mut BddWorld) {
    let [low, high] = body_box(world, PICKED);
    let middle = std::array::from_fn(|axis| (low[axis] + high[axis]) / 2.0);
    look_down_at(world, middle);
    click_place(world, middle);
}

#[when("I apply a shader to it")]
fn when_apply_shader(world: &mut BddWorld) {
    remember_colour(world, PICKED);
    use_new_shader(world);
    assign_to_picked(world, SHADER);
    assert_new_colour(world, PICKED);
    remember_colour(world, PICKED);
    paint_from_supplied_library(world);
}

#[then("the surface displays the shader")]
fn then_surface_displays_shader(world: &mut BddWorld) {
    assert_new_colour(world, PICKED);
}

#[given("an active shader")]
fn given_active_shader(world: &mut BddWorld) {
    create_keypoint_line(world, CURVE, [0.0; 3], [10.0, 0.0, 0.0]);
    create_shader(world, SHADER, RED);
    open_tool(world, "Apply Shaders");
    click_ui_widget(world, SHADER);
}

#[when("I click a curve")]
fn when_click_curve_for_shader(world: &mut BddWorld) {
    look_down_at(world, [5.0, 0.0, 0.0]);
    click_place(world, [5.0, 0.0, 0.0]);
}

#[then("no shader is assigned and the prompt says curves cannot be shaded")]
fn then_curve_rejected_shader(world: &mut BddWorld) {
    expect::text_shown(world, &["curves cannot be shaded"]);
}

#[given("a shader colour swatch")]
fn given_shader_colour_swatch(world: &mut BddWorld) {
    edit_shader(world);
}

#[when("I pick a new colour")]
fn when_pick_new_colour(world: &mut BddWorld) {
    choose_colour(world, NEW_COLOUR);
}

#[then("the shader colour updates")]
fn then_shader_colour_updates(world: &mut BddWorld) {
    let read = shown_colour(world);
    assert_eq!(read, "RGB 0 128 192", "colour of the shader");
}

#[given("the Color Editor is bound to a shader colour")]
fn given_color_editor_bound(world: &mut BddWorld) {
    edit_shader(world);
    let shown = shown_colour(world);
    let parts = shown.split(' ').filter_map(|part| part.parse().ok());
    remember(world, "shader-colour", &parts.collect::<Vec<f64>>());
}

#[when("I change the colour and click Cancel")]
fn when_change_colour_and_cancel(world: &mut BddWorld) {
    choose_colour(world, NEW_COLOUR);
    then_shader_colour_updates(world);
    click_ui_widget(world, "Cancel");
}

#[then("the shader colour is back to its original value")]
fn then_shader_colour_reverted(world: &mut BddWorld) {
    open_shader_editor(world);
    let parts = recall(world, "shader-colour");
    let wanted = format!("RGB {} {} {}", parts[0], parts[1], parts[2]);
    assert_eq!(shown_colour(world), wanted, "colour after Cancel");
}

#[given("a shader is selected")]
fn given_shader_selected(world: &mut BddWorld) {
    create_nurbs_primitive(world, "plane", PICKED);
    create_shader(world, SHADER, RED);
    assign(world, SHADER, PICKED);
    remember_colour(world, PICKED);
}

#[when("I change its colour in the shader editor")]
fn when_change_shader_colour_in_editor(world: &mut BddWorld) {
    open_shader_editor(world);
    choose_colour(world, NEW_COLOUR);
    click_ui_widget(world, "Apply");
}

#[then("surfaces using it update their colour")]
fn then_surfaces_update_colour(world: &mut BddWorld) {
    then_shader_colour_updates(world);
    assert_new_colour(world, PICKED);
}

#[given("a Phong shader")]
fn given_phong_shader(world: &mut BddWorld) {
    edit_shader(world);
    expect::text_shown(world, &["Specular Intensity", "Gloss"]);
}

#[when("I set Shading Type to Lambert")]
fn when_set_shading_type_lambert(world: &mut BddWorld) {
    set_open_choice(world, "Shading Type", "Lambert");
}

#[then("Specular Intensity and Gloss are hidden")]
fn then_specular_and_gloss_hidden(world: &mut BddWorld) {
    expect::text_absent(world, &["Specular Intensity", "Gloss"]);
}

#[when("I assign a library material")]
fn when_assign_library_material(world: &mut BddWorld) {
    remember_colour(world, PICKED);
    open_browser(world);
    click(world, "text", "Search Appearances");
    let typed = world.type_text(LIBRARY_MATERIAL);
    typed.unwrap_or_else(|e| panic!("search {LIBRARY_MATERIAL:?}: {e}"));
    right_click(world, LIBRARY_MATERIAL);
    click_menu_row(world, "Assign to Selection");
}

#[then("the surface displays the material")]
fn then_surface_displays_material(world: &mut BddWorld) {
    expect::text_shown(world, &[LIBRARY_MATERIAL]);
    assert_new_colour(world, PICKED);
}

#[given("a registered library directory")]
fn given_registered_library_dir(world: &mut BddWorld) {
    let folder = library_folder(world);
    std::fs::create_dir_all(&folder).unwrap_or_else(|e| panic!("create {folder:?}: {e}"));
    let file = folder.join(LIBRARY_FILE);
    std::fs::write(&file, "shader").unwrap_or_else(|e| panic!("write {file:?}: {e}"));
    let path = folder.to_string_lossy().into_owned();
    fill_tool(world, "Shader Library", &[("Add Directory", &path)]);
}

#[when("I remove it from the library")]
fn when_remove_library_dir(world: &mut BddWorld) {
    open_tool(world, "Shader Library");
    right_click(world, LIBRARY_FOLDER);
    click_menu_row(world, "Remove");
    expect::text_absent(world, &[LIBRARY_FOLDER]);
}

#[then("the directory and its files still exist on disk")]
fn then_dir_and_files_exist(world: &mut BddWorld) {
    let file = library_folder(world).join(LIBRARY_FILE);
    assert!(file.is_file(), "expected {file:?} on the disk");
}

#[given("a scene with two shaders")]
fn given_scene_with_two_shaders(world: &mut BddWorld) {
    given_shaders_a_and_b(world);
}

#[when("I open the shader lister")]
fn when_open_shader_lister(world: &mut BddWorld) {
    open_browser(world);
}

#[then("both shaders are listed with their assignments")]
fn then_both_shaders_listed(world: &mut BddWorld) {
    expect::text_shown(world, &MERGED);
    for (shader, surface) in MERGED.into_iter().zip(SURFACES) {
        right_click(world, shader);
        click_menu_row(world, "Where Used");
        expect::text_shown(world, &[surface]);
        send_key(world, "Escape");
    }
}

#[given("shaders A and B each assigned to one surface")]
fn given_shaders_a_and_b(world: &mut BddWorld) {
    let shaders = MERGED.into_iter().zip([RED, GREEN]).zip(SURFACES);
    for (index, ((shader, colour), surface)) in shaders.enumerate() {
        let start = 15.0 * index as f64;
        add_flat_patch(world, surface, [start, start + 10.0], [0.0, 10.0]);
        create_shader(world, shader, colour);
        assign(world, shader, surface);
        remember_colour(world, surface);
    }
}

#[when("I select A then B and merge")]
fn when_merge_a_and_b(world: &mut BddWorld) {
    open_tool(world, "Shader Lister");
    for shader in MERGED {
        click_ui_widget(world, shader);
    }
    click_ui_widget(world, "Merge");
}

#[then("shader A remains and is assigned to both surfaces")]
fn then_shader_a_both_surfaces(world: &mut BddWorld) {
    assert_same_colour(world, SURFACES[0]);
    assert_new_colour(world, SURFACES[1]);
    expect::text_shown(world, &MERGED[..1]);
    expect::text_absent(world, &MERGED[1..]);
}

#[given("a shader with a texture")]
fn given_shader_with_texture(world: &mut BddWorld) {
    given_checker_texture(world);
}

#[when("I change the texture's repeat")]
fn when_change_texture_repeat(world: &mut BddWorld) {
    let [low, high] = body_box(world, PICKED);
    let half = (high[0] - low[0]) / 2.0;
    enter(world, "Sample Width", &format!("{half} cm"));
    click_ui_widget(world, "Apply");
}

#[then("the texture repeats accordingly on assigned surfaces")]
fn then_texture_repeats_accordingly(world: &mut BddWorld) {
    assert_checks(world, 2);
}

#[given("a checker texture on a surface")]
fn given_checker_texture(world: &mut BddWorld) {
    create_nurbs_primitive(world, "plane", PICKED);
    create_shader(world, SHADER, RED);
    assign(world, SHADER, PICKED);
    open_shader_editor(world);
    click(world, "button", "Generic Image Menu");
    click_menu_row(world, "Checker");
    window_opens(world, &["Texture Editor"]);
}

#[when(regex = r"^I set Repeat U to ([0-9]+)$")]
fn when_set_repeat_u(world: &mut BddWorld, repeat_u: usize) {
    enter(world, "Repeat U", &repeat_u.to_string());
    click_ui_widget(world, "Apply");
}

#[then("the checker repeats four times across U")]
fn then_checker_repeats_four_u(world: &mut BddWorld) {
    assert_checks(world, 4);
}
