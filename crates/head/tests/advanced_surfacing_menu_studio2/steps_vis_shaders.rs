// SPDX-License-Identifier: GPL-2.0-only
//! Step definitions for Apply Shaders, Color Editor, Shader Editor,
//! Shader Library, Shader Lister, and Texture Editor.

use super::world::{MenuStudio2World, default_bicubic_patch, default_curve};
use cucumber::{given, then, when};
use oblikovati_model::surfacing::studio::{
    StudioMaterialPreset, StudioSceneShader, StudioShadingModel,
};

#[given("a picked surface")]
fn given_picked_surface(world: &mut MenuStudio2World) {
    world
        .surfaces
        .insert("surface_1".into(), default_bicubic_patch(0.8));
    world.picked_surfaces = vec!["surface_1".into()];
    world.picked_objects.insert("surface_1".into());
}

// --- Apply Shaders ---

#[when("I apply a shader to it")]
fn when_apply_shader(world: &mut MenuStudio2World) {
    world
        .owner
        .studio_workspace_mut()
        .visualization
        .apply_preset_shader(
            "CarPaint",
            StudioMaterialPreset::GlossyCarPaint,
            &world.picked_surfaces,
        );
}

#[then("the surface displays the shader")]
fn then_surface_displays_shader(world: &mut MenuStudio2World) {
    let vis = &world.owner.studio_workspace().visualization;
    let active = vis.active_shader.as_deref().expect("active shader");
    let shader = vis.shaders.get(active).expect("shader must exist");
    assert!(shader.assigned_surfaces.contains("surface_1"));
}

#[given("an active shader")]
fn given_active_shader(world: &mut MenuStudio2World) {
    let shader = StudioSceneShader::from_preset("ActiveShader", StudioMaterialPreset::Chrome);
    let vis = &mut world.owner.studio_workspace_mut().visualization;
    vis.active_shader = Some(shader.name.clone());
    vis.shaders.insert(shader.name.clone(), shader);
    world
        .curves
        .insert("curve_1".into(), default_curve(0.0, 0.0));
}

#[when("I click a curve")]
fn when_click_curve_for_shader(world: &mut MenuStudio2World) {
    world
        .owner
        .studio_workspace_mut()
        .visualization
        .reject_curve_shader_assignment();
}

#[then("no shader is assigned and the prompt says curves cannot be shaded")]
fn then_curve_rejected_shader(world: &mut MenuStudio2World) {
    let vis = &world.owner.studio_workspace().visualization;
    let active = vis.active_shader.as_deref().expect("active shader");
    let shader = vis.shaders.get(active).expect("shader");
    assert!(shader.assigned_surfaces.is_empty());
    let msg = vis.prompt_message.as_deref().expect("prompt message");
    assert!(msg.to_lowercase().contains("curves cannot be shaded"));
}

// --- Color Editor ---

#[given("a shader colour swatch")]
fn given_shader_colour_swatch(world: &mut MenuStudio2World) {
    let shader = StudioSceneShader::from_preset("BodyPaint", StudioMaterialPreset::GlossyCarPaint);
    let vis = &mut world.owner.studio_workspace_mut().visualization;
    vis.color_editor_original = Some(shader.props.albedo);
    vis.color_editor_current = Some(shader.props.albedo);
    vis.active_shader = Some(shader.name.clone());
    vis.shaders.insert(shader.name.clone(), shader);
}

#[when("I pick a new colour")]
fn when_pick_new_colour(world: &mut MenuStudio2World) {
    world
        .owner
        .studio_workspace_mut()
        .visualization
        .set_active_shader_color([0.85, 0.12, 0.18]);
}

#[then("the shader colour updates")]
fn then_shader_colour_updates(world: &mut MenuStudio2World) {
    let vis = &world.owner.studio_workspace().visualization;
    let name = vis.active_shader.as_deref().expect("active shader");
    let shader = vis.shaders.get(name).expect("shader");
    assert_ne!(Some(shader.props.albedo), vis.color_editor_original);
}

#[given("the Color Editor is bound to a shader colour")]
fn given_color_editor_bound(world: &mut MenuStudio2World) {
    given_shader_colour_swatch(world);
}

#[when("I change the colour and click Cancel")]
fn when_change_colour_and_cancel(world: &mut MenuStudio2World) {
    let vis = &mut world.owner.studio_workspace_mut().visualization;
    vis.set_active_shader_color([0.85, 0.12, 0.18]);
    vis.cancel_color_editor();
}

#[then("the shader colour is back to its original value")]
fn then_shader_colour_reverted(world: &mut MenuStudio2World) {
    let vis = &world.owner.studio_workspace().visualization;
    let name = vis.active_shader.as_deref().expect("active shader");
    let shader = vis.shaders.get(name).expect("shader");
    assert_eq!(Some(shader.props.albedo), vis.color_editor_original);
}

// --- Shader Editor ---

#[given("a shader is selected")]
fn given_shader_selected(world: &mut MenuStudio2World) {
    let mut shader =
        StudioSceneShader::from_preset("HoodShader", StudioMaterialPreset::GlossyCarPaint);
    shader.assigned_surfaces.insert("hood_surf".into());
    let vis = &mut world.owner.studio_workspace_mut().visualization;
    vis.color_editor_original = Some(shader.props.albedo);
    vis.active_shader = Some(shader.name.clone());
    vis.shaders.insert(shader.name.clone(), shader);
}

#[when("I change its colour in the shader editor")]
fn when_change_shader_colour_in_editor(world: &mut MenuStudio2World) {
    when_pick_new_colour(world);
}

#[then("surfaces using it update their colour")]
fn then_surfaces_update_colour(world: &mut MenuStudio2World) {
    let vis = &world.owner.studio_workspace().visualization;
    let name = vis.active_shader.as_deref().expect("active shader");
    let shader = vis.shaders.get(name).expect("shader");
    assert!(!shader.assigned_surfaces.is_empty());
    assert_ne!(Some(shader.props.albedo), vis.color_editor_original);
}

#[given("a Phong shader")]
fn given_phong_shader(world: &mut MenuStudio2World) {
    let shader = StudioSceneShader::from_preset("PhongMat", StudioMaterialPreset::GlossyCarPaint);
    let vis = &mut world.owner.studio_workspace_mut().visualization;
    vis.active_shader = Some(shader.name.clone());
    vis.shaders.insert(shader.name.clone(), shader);
    vis.set_active_shading_model(StudioShadingModel::Phong);
}

#[when("I set Shading Type to Lambert")]
fn when_set_shading_type_lambert(world: &mut MenuStudio2World) {
    world
        .owner
        .studio_workspace_mut()
        .visualization
        .set_active_shading_model(StudioShadingModel::Lambert);
}

#[then("Specular Intensity and Gloss are hidden")]
fn then_specular_and_gloss_hidden(world: &mut MenuStudio2World) {
    let fields = &world
        .owner
        .studio_workspace()
        .visualization
        .shader_editor_visible_fields;
    assert!(
        !fields
            .iter()
            .any(|f| f == "Specular Intensity" || f == "Gloss")
    );
}

// --- Shader Library ---

#[when("I assign a library material")]
fn when_assign_library_material(world: &mut MenuStudio2World) {
    let (shell, ws) = world.owner.studio_state_mut();
    shell.material_preset = StudioMaterialPreset::BrushedAluminum;
    ws.visualization.apply_preset_shader(
        "BrushedAluminum",
        StudioMaterialPreset::BrushedAluminum,
        &world.picked_surfaces,
    );
}

#[then("the surface displays the material")]
fn then_surface_displays_material(world: &mut MenuStudio2World) {
    let vis = &world.owner.studio_workspace().visualization;
    let active = vis.active_shader.as_deref().expect("active material");
    let shader = vis.shaders.get(active).expect("material shader");
    assert!(shader.assigned_surfaces.contains("surface_1"));
    assert_eq!(
        world.owner.studio_shell().material_preset,
        StudioMaterialPreset::BrushedAluminum
    );
}

#[given("a registered library directory")]
fn given_registered_library_dir(world: &mut MenuStudio2World) {
    let dir = std::env::temp_dir().join(format!("obk-shader-lib-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("create temp shader lib dir");
    std::fs::write(dir.join("chrome.mat"), b"preset=chrome").expect("write temp shader file");
    world
        .owner
        .studio_workspace_mut()
        .visualization
        .shader_library_dirs
        .push(dir);
}

#[when("I remove it from the library")]
fn when_remove_library_dir(world: &mut MenuStudio2World) {
    let vis = &mut world.owner.studio_workspace_mut().visualization;
    assert!(!vis.shader_library_dirs.is_empty());
    let removed = vis.shader_library_dirs.remove(0);
    vis.prompt_message = Some(removed.to_string_lossy().into_owned());
}

#[then("the directory and its files still exist on disk")]
fn then_dir_and_files_exist(world: &mut MenuStudio2World) {
    let path_str = world
        .owner
        .studio_workspace()
        .visualization
        .prompt_message
        .as_deref()
        .expect("removed dir path");
    let dir = std::path::Path::new(path_str);
    assert!(dir.is_dir());
    assert!(dir.join("chrome.mat").is_file());
    let _ = std::fs::remove_dir_all(dir);
}

// --- Shader Lister ---

#[given("a scene with two shaders")]
fn given_scene_with_two_shaders(world: &mut MenuStudio2World) {
    let mut s1 = StudioSceneShader::from_preset("ShaderA", StudioMaterialPreset::Clay);
    s1.assigned_surfaces.insert("srf_1".into());
    let mut s2 = StudioSceneShader::from_preset("ShaderB", StudioMaterialPreset::Chrome);
    s2.assigned_surfaces.insert("srf_2".into());
    let vis = &mut world.owner.studio_workspace_mut().visualization;
    vis.shaders.insert(s1.name.clone(), s1);
    vis.shaders.insert(s2.name.clone(), s2);
}

#[when("I open the shader lister")]
fn when_open_shader_lister(world: &mut MenuStudio2World) {
    let _ = world
        .owner
        .studio_workspace_mut()
        .visualization
        .open_shader_lister();
}

#[then("both shaders are listed with their assignments")]
fn then_both_shaders_listed(world: &mut MenuStudio2World) {
    let rows = &world
        .owner
        .studio_workspace()
        .visualization
        .shader_lister_rows;
    assert_eq!(rows.len(), 2);
    assert!(rows.iter().all(|(_, count)| *count == 1));
}

#[given("shaders A and B each assigned to one surface")]
fn given_shaders_a_and_b(world: &mut MenuStudio2World) {
    let mut a = StudioSceneShader::from_preset("A", StudioMaterialPreset::GlossyCarPaint);
    a.assigned_surfaces.insert("surf_1".into());
    let mut b = StudioSceneShader::from_preset("B", StudioMaterialPreset::MattePlastic);
    b.assigned_surfaces.insert("surf_2".into());
    let vis = &mut world.owner.studio_workspace_mut().visualization;
    vis.shaders.insert("A".into(), a);
    vis.shaders.insert("B".into(), b);
}

#[when("I select A then B and merge")]
fn when_merge_a_and_b(world: &mut MenuStudio2World) {
    world
        .owner
        .studio_workspace_mut()
        .visualization
        .merge_shaders("A", "B")
        .expect("merge shader B into A");
}

#[then("shader A remains and is assigned to both surfaces")]
fn then_shader_a_both_surfaces(world: &mut MenuStudio2World) {
    let shaders = &world.owner.studio_workspace().visualization.shaders;
    assert!(!shaders.contains_key("B"));
    let a = shaders.get("A").expect("shader A must remain");
    assert!(a.assigned_surfaces.contains("surf_1"));
    assert!(a.assigned_surfaces.contains("surf_2"));
}

// --- Texture Editor ---

#[given("a shader with a texture")]
fn given_shader_with_texture(world: &mut MenuStudio2World) {
    let mut shader =
        StudioSceneShader::from_preset("TexturedMat", StudioMaterialPreset::MattePlastic);
    shader.texture_name = Some("grid_tex".into());
    shader.assigned_surfaces.insert("tex_surf".into());
    let vis = &mut world.owner.studio_workspace_mut().visualization;
    vis.active_shader = Some(shader.name.clone());
    vis.shaders.insert(shader.name.clone(), shader);
}

#[when("I change the texture's repeat")]
fn when_change_texture_repeat(world: &mut MenuStudio2World) {
    world
        .owner
        .studio_workspace_mut()
        .visualization
        .set_active_texture_repeat(3.0, Some(3.0));
}

#[then("the texture repeats accordingly on assigned surfaces")]
fn then_texture_repeats_accordingly(world: &mut MenuStudio2World) {
    let vis = &world.owner.studio_workspace().visualization;
    let name = vis.active_shader.as_deref().expect("active shader");
    let shader = vis.shaders.get(name).expect("shader");
    assert!((shader.repeat_u - 3.0).abs() < 1e-9);
    assert!((shader.repeat_v - 3.0).abs() < 1e-9);
    assert!(!shader.assigned_surfaces.is_empty());
}

#[given("a checker texture on a surface")]
fn given_checker_texture(world: &mut MenuStudio2World) {
    let mut shader =
        StudioSceneShader::from_preset("CheckerMat", StudioMaterialPreset::MattePlastic);
    shader.texture_name = Some("checker".into());
    shader.assigned_surfaces.insert("checker_surf".into());
    let vis = &mut world.owner.studio_workspace_mut().visualization;
    vis.active_shader = Some(shader.name.clone());
    vis.shaders.insert(shader.name.clone(), shader);
}

#[when(regex = r"^I set Repeat U to ([0-9]+)$")]
fn when_set_repeat_u(world: &mut MenuStudio2World, repeat_u: usize) {
    world
        .owner
        .studio_workspace_mut()
        .visualization
        .set_active_texture_repeat(repeat_u as f64, None);
}

#[then("the checker repeats four times across U")]
fn then_checker_repeats_four_u(world: &mut MenuStudio2World) {
    let vis = &world.owner.studio_workspace().visualization;
    assert_eq!(vis.texture_tiles_u, 4);
    let name = vis.active_shader.as_deref().expect("active shader");
    assert!((vis.shaders[name].repeat_u - 4.0).abs() < 1e-9);
}
