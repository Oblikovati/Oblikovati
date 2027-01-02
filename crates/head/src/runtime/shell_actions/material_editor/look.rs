// SPDX-License-Identifier: GPL-2.0-only
//! The appearance that a material names, for the Appearance tab of the Material Editor (#4429).

use crate::runtime::document_projection::asset_choices::display_color;
use oblikovati_api::wire::AppearanceInfo;
use oblikovati_gui::GuiMaterialAppearance;
use oblikovati_workspace::{DocumentFiles, Workspace};
use serde_json::Value;

/// The look of the appearance `id`; empty when the material names no known appearance.
pub(super) fn of<F: DocumentFiles>(workspace: &Workspace<F>, id: &str) -> GuiMaterialAppearance {
    let assets = workspace.active_document().and_then(|it| it.assets());
    let Some(assets) = assets else {
        return GuiMaterialAppearance::default();
    };
    let known = workspace.preferences();
    let found = assets.resolve_appearance(&known.project_assets, &known.builtin_assets, id);
    let Ok(asset) = found else {
        return GuiMaterialAppearance::default();
    };
    // An appearance from a library has no settings, only its record.
    let settings = assets
        .appearance_metadata(id)
        .and_then(|more| serde_json::to_value(more.surface.as_ref()?).ok())
        .unwrap_or_default();
    from_record(&asset.info(), &settings)
}

/// `settings` are the saved values of the Appearance Editor.
fn from_record(info: &AppearanceInfo, settings: &Value) -> GuiMaterialAppearance {
    let values = &settings["values"];
    let is_on = |section: &str| values[section].as_bool();
    let [red, green, blue] = display_color(&info.base.color);
    let is_metal = info.base.metalness > 0.5;
    GuiMaterialAppearance {
        color: format!("RGB({red}, {green}, {blue})"),
        image: image_name(&settings["textures"]["image"]),
        image_fade: values["fade"].as_f64().unwrap_or(100.),
        glossiness: 100. * (1. - f64::from(info.specular.roughness)),
        highlights: ["Non-Metallic", "Metallic"][usize::from(is_metal)].to_owned(),
        reflectivity_enabled: is_on("reflectivity").unwrap_or_default(),
        transparency_enabled: is_on("transparency").unwrap_or(info.geometry.opacity < 1.),
        cutouts_enabled: is_on("cutouts").unwrap_or_default(),
        self_illumination_enabled: is_on("illumination").unwrap_or(info.emission.luminance > 0.),
        bump_enabled: is_on("bump").unwrap_or_default(),
        tint_enabled: is_on("tint").unwrap_or_default(),
    }
}

/// The file of a picture, or the kind of a computed texture such as "Checker".
fn image_name(texture: &Value) -> String {
    let name = texture["picture"]["name"].as_str();
    name.or(texture["kind"].as_str())
        .unwrap_or("None")
        .to_owned()
}
