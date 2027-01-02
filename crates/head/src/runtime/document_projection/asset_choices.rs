// SPDX-License-Identifier: GPL-2.0-only
//! Materials and appearances that the property dialogs and the asset browsers of a part offer,
//! each with its category, its library and its color (#4308, #4429).

use oblikovati_api::{
    types::Color3,
    wire::{AppearanceInfo, MaterialInfo},
};
use oblikovati_gui::{GuiAssetChoice, GuiAssetLibrary, GuiModelBrowser};
use oblikovati_workspace::{DocumentFiles, Workspace};
use std::collections::{BTreeMap, BTreeSet};

/// The color of each appearance that the part can use.
pub(super) type Swatches = BTreeMap<String, [u8; 3]>;

pub(super) fn swatches(infos: &[AppearanceInfo]) -> Swatches {
    let known = infos.iter();
    known
        .map(|info| (info.id.clone(), display_color(&info.base.color)))
        .collect()
}

pub(super) fn materials<F: DocumentFiles>(
    infos: Vec<MaterialInfo>,
    swatches: &Swatches,
    workspace: &Workspace<F>,
) -> Vec<GuiAssetChoice> {
    let known = workspace.preferences();
    let used = used_materials(workspace);
    let assets = workspace.active_document().and_then(|it| it.assets());
    let in_project = |id: &str| known.project_assets.materials().get(id).is_some();
    let is_supplied = |id: &str| known.builtin_assets.materials().get(id).is_some();
    let rows = infos.into_iter().map(|info| GuiAssetChoice {
        swatch: swatches.get(&info.appearance_id).copied(),
        category: known.builtin_assets.material_category(&info.id),
        document: assets.is_some_and(|own| own.materials().get(&info.id).is_some()),
        used: used.contains(&info.id),
        library: library(in_project(&info.id), is_supplied(&info.id)),
        ..choice(info.id, info.display_name)
    });
    rows.collect()
}

pub(super) fn appearances<F: DocumentFiles>(
    infos: Vec<AppearanceInfo>,
    swatches: &Swatches,
    workspace: &Workspace<F>,
) -> Vec<GuiAssetChoice> {
    let known = workspace.preferences();
    let used = used_appearances(workspace);
    let assets = workspace.active_document().and_then(|it| it.assets());
    let in_project = |id: &str| known.project_assets.appearances().get(id).is_some();
    let is_supplied = |id: &str| known.builtin_assets.appearances().get(id).is_some();
    let rows = infos.into_iter().map(|info| GuiAssetChoice {
        swatch: swatches.get(&info.id).copied(),
        category: known.builtin_assets.appearance_category(&info.id),
        document: assets.is_some_and(|own| own.appearances().get(&info.id).is_some()),
        used: used.contains(&info.id),
        library: library(in_project(&info.id), is_supplied(&info.id)),
        ..choice(info.id, info.display_name)
    });
    rows.collect()
}

/// An asset of the project hides the supplied one with the same identity. An asset that only the
/// document has is in no library.
fn library(is_in_project: bool, is_supplied: bool) -> Option<GuiAssetLibrary> {
    let supplied = is_supplied.then_some(GuiAssetLibrary::Shipped);
    is_in_project
        .then_some(GuiAssetLibrary::Project)
        .or(supplied)
}

fn used_materials<F: DocumentFiles>(workspace: &Workspace<F>) -> BTreeSet<String> {
    let assets = workspace.active_document().and_then(|it| it.assets());
    let Some(assigned) = assets.map(|it| &it.assignments) else {
        return BTreeSet::new();
    };
    let bodies = assigned.body_materials().map(|(_, id)| id);
    let used = assigned.part_material_id().into_iter().chain(bodies);
    used.map(str::to_owned).collect()
}

/// The appearances of the part, of its bodies and faces, and of the materials that it uses.
fn used_appearances<F: DocumentFiles>(workspace: &Workspace<F>) -> BTreeSet<String> {
    let Some(assets) = workspace.active_document().and_then(|it| it.assets()) else {
        return BTreeSet::new();
    };
    let assigned = &assets.assignments;
    let bodies = assigned.body_appearances().map(|(_, id)| id);
    let faces = assigned.face_appearances().map(|(_, id)| id);
    let direct = assigned.part_appearance_id().into_iter();
    let named = direct.chain(bodies).chain(faces);
    let mut used: BTreeSet<String> = named.map(str::to_owned).collect();
    let known = workspace.preferences();
    let materials = used_materials(workspace).into_iter();
    used.extend(materials.filter_map(|id| {
        let found = assets.resolve_material(&known.project_assets, &known.builtin_assets, &id);
        Some(found.ok()?.info().appearance_id)
    }));
    used
}

/// The bytes of a color that is stored as linear light.
pub(in crate::runtime) fn display_color(color: &Color3) -> [u8; 3] {
    [color.r, color.g, color.b].map(|light| {
        let light = f64::from(light).clamp(0., 1.);
        let curve = if light <= 0.003_130_8 {
            12.92 * light
        } else {
            1.055 * light.powf(1. / 2.4) - 0.055
        };
        (255. * curve).round() as u8
    })
}

/// The body list of the API does not tell the appearance that belongs to one body.
pub(super) fn show_body_appearances<'a>(
    browser: &mut GuiModelBrowser,
    assigned: impl Iterator<Item = (&'a str, &'a str)>,
) {
    for (key, id) in assigned {
        let bodies = browser.bodies.iter_mut().chain(&mut browser.surface_bodies);
        for body in bodies.filter(|body| body.key == key) {
            body.appearance = id.to_owned();
        }
    }
}

fn choice(id: String, name: String) -> GuiAssetChoice {
    GuiAssetChoice {
        id,
        name,
        ..GuiAssetChoice::default()
    }
}
