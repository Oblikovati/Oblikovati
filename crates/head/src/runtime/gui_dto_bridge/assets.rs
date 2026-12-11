// SPDX-License-Identifier: GPL-2.0-only
//! Boundary conversions for appearance and material editor view-model DTOs (#4308).

use oblikovati_gui::declarative::view_models::assets as gui;
use oblikovati_model::assets as model;

pub(crate) fn appearance_metadata_to_gui(
    src: &model::AppearanceMetadata,
) -> gui::GuiAppearanceMetadata {
    gui::GuiAppearanceMetadata {
        description: src.description.clone(),
        keywords: src.keywords.clone(),
        reflectivity: src.reflectivity.map(|r| gui::GuiAppearanceReflectivity {
            enabled: r.enabled,
            direct: r.direct,
            oblique: r.oblique,
        }),
        transparency: src.transparency.map(|t| gui::GuiAppearanceTransparency {
            enabled: t.enabled,
            amount: t.amount,
            translucency: t.translucency,
            refraction: refraction_to_gui(t.refraction),
            custom_index_milli: t.custom_index_milli,
        }),
        generic_effects: src.generic_effects.as_ref().map(effects_to_gui),
        checker: src.checker.map(checker_to_gui),
        ceramic: src.ceramic.as_ref().map(ceramic_to_gui),
        concrete: src.concrete.as_ref().map(concrete_to_gui),
        metal: src.metal.as_ref().map(metal_to_gui),
    }
}

pub(crate) fn appearance_metadata_from_gui(
    src: &gui::GuiAppearanceMetadata,
) -> model::AppearanceMetadata {
    let mut dst = model::AppearanceMetadata {
        description: src.description.clone(),
        keywords: src.keywords.clone(),
        generic_effects: src.generic_effects.as_ref().map(effects_from_gui),
        checker: src.checker.map(checker_from_gui),
        ceramic: src.ceramic.as_ref().map(ceramic_from_gui),
        concrete: src.concrete.as_ref().map(concrete_from_gui),
        metal: src.metal.as_ref().map(metal_from_gui),
        ..Default::default()
    };
    if let Some(r) = src.reflectivity {
        let out = dst.reflectivity.get_or_insert_with(Default::default);
        out.enabled = r.enabled;
        out.direct = r.direct;
        out.oblique = r.oblique;
    }
    if let Some(t) = src.transparency {
        let out = dst.transparency.get_or_insert_with(Default::default);
        out.enabled = t.enabled;
        out.amount = t.amount;
        out.translucency = t.translucency;
        out.refraction = refraction_from_gui(t.refraction);
        out.custom_index_milli = t.custom_index_milli;
    }
    dst
}

pub(crate) fn material_metadata_to_gui(src: &model::MaterialMetadata) -> gui::GuiMaterialMetadata {
    gui::GuiMaterialMetadata {
        description: src.description.clone(),
        material_type: material_type_to_gui(src.material_type),
        comments: src.comments.clone(),
        keywords: src.keywords.clone(),
        manufacturer: src.manufacturer.clone(),
        model: src.model.clone(),
        cost: src.cost.clone(),
        url: src.url.clone(),
        keynote: src.keynote.clone(),
        mark: src.mark.clone(),
        shear_modulus: src.shear_modulus,
        damping_coefficient: src.damping_coefficient,
        thermally_treated: src.thermally_treated,
        thermal_conductivity_xyz: src.thermal_conductivity_xyz,
    }
}

pub(crate) fn material_metadata_from_gui(
    src: &gui::GuiMaterialMetadata,
) -> model::MaterialMetadata {
    model::MaterialMetadata {
        description: src.description.clone(),
        material_type: material_type_from_gui(src.material_type),
        comments: src.comments.clone(),
        keywords: src.keywords.clone(),
        manufacturer: src.manufacturer.clone(),
        model: src.model.clone(),
        cost: src.cost.clone(),
        url: src.url.clone(),
        keynote: src.keynote.clone(),
        mark: src.mark.clone(),
        shear_modulus: src.shear_modulus,
        damping_coefficient: src.damping_coefficient,
        thermally_treated: src.thermally_treated,
        thermal_conductivity_xyz: src.thermal_conductivity_xyz,
    }
}

fn refraction_to_gui(r: model::RefractionPreset) -> gui::GuiRefractionPreset {
    match r {
        model::RefractionPreset::Air => gui::GuiRefractionPreset::Air,
        model::RefractionPreset::Water => gui::GuiRefractionPreset::Water,
        model::RefractionPreset::Alcohol => gui::GuiRefractionPreset::Alcohol,
        model::RefractionPreset::Quartz => gui::GuiRefractionPreset::Quartz,
        model::RefractionPreset::Glass => gui::GuiRefractionPreset::Glass,
        model::RefractionPreset::Diamond => gui::GuiRefractionPreset::Diamond,
        model::RefractionPreset::Custom => gui::GuiRefractionPreset::Custom,
    }
}

fn refraction_from_gui(r: gui::GuiRefractionPreset) -> model::RefractionPreset {
    match r {
        gui::GuiRefractionPreset::Air => model::RefractionPreset::Air,
        gui::GuiRefractionPreset::Water => model::RefractionPreset::Water,
        gui::GuiRefractionPreset::Alcohol => model::RefractionPreset::Alcohol,
        gui::GuiRefractionPreset::Quartz => model::RefractionPreset::Quartz,
        gui::GuiRefractionPreset::Glass => model::RefractionPreset::Glass,
        gui::GuiRefractionPreset::Diamond => model::RefractionPreset::Diamond,
        gui::GuiRefractionPreset::Custom => model::RefractionPreset::Custom,
    }
}

fn height_map_to_gui(m: &model::AppearanceHeightMap) -> gui::GuiAppearanceHeightMap {
    gui::GuiAppearanceHeightMap::new(m.name().to_owned(), m.samples().to_vec())
        .expect("model height map invariant guarantees valid gui height map")
}

fn height_map_from_gui(m: &gui::GuiAppearanceHeightMap) -> model::AppearanceHeightMap {
    model::AppearanceHeightMap::new(m.name().to_owned(), m.samples().to_vec())
        .expect("gui height map invariant guarantees valid model height map")
}

fn effects_to_gui(e: &model::GenericAppearanceEffects) -> gui::GuiGenericAppearanceEffects {
    gui::GuiGenericAppearanceEffects {
        cutouts_enabled: e.cutouts_enabled,
        bump: gui::GuiAppearanceBump {
            enabled: e.bump.enabled,
            amount: e.bump.amount,
        },
        illumination: gui::GuiAppearanceIllumination {
            enabled: e.illumination.enabled,
            color: e.illumination.color,
            luminance: e.illumination.luminance,
            temperature: e.illumination.temperature,
        },
        tint: gui::GuiAppearanceTint {
            enabled: e.tint.enabled,
            color: e.tint.color,
        },
        rough_surface: e.rough_surface.as_deref().map(|r| {
            Box::new(gui::GuiGenericRoughSurface {
                bump_image: r.bump_image.as_ref().map(height_map_to_gui),
                relief: gui::GuiAppearanceBump {
                    enabled: r.relief.enabled,
                    amount: r.relief.amount,
                },
                relief_image: r.relief_image.as_ref().map(height_map_to_gui),
            })
        }),
        concrete_surface: e
            .concrete_surface
            .as_deref()
            .map(|c| Box::new(concrete_to_gui(c))),
        metal_surface: e
            .metal_surface
            .as_deref()
            .map(|m| Box::new(metal_to_gui(m))),
    }
}

fn effects_from_gui(e: &gui::GuiGenericAppearanceEffects) -> model::GenericAppearanceEffects {
    let mut dst = model::GenericAppearanceEffects {
        cutouts_enabled: e.cutouts_enabled,
        concrete_surface: e
            .concrete_surface
            .as_deref()
            .map(|c| Box::new(concrete_from_gui(c))),
        metal_surface: e
            .metal_surface
            .as_deref()
            .map(|m| Box::new(metal_from_gui(m))),
        ..Default::default()
    };
    dst.bump.enabled = e.bump.enabled;
    dst.bump.amount = e.bump.amount;
    dst.illumination.enabled = e.illumination.enabled;
    dst.illumination.color = e.illumination.color;
    dst.illumination.luminance = e.illumination.luminance;
    dst.illumination.temperature = e.illumination.temperature;
    dst.tint.enabled = e.tint.enabled;
    dst.tint.color = e.tint.color;
    if let Some(r) = e.rough_surface.as_deref() {
        let out = dst.rough_surface.get_or_insert_with(Default::default);
        out.bump_image = r.bump_image.as_ref().map(height_map_from_gui);
        out.relief.enabled = r.relief.enabled;
        out.relief.amount = r.relief.amount;
        out.relief_image = r.relief_image.as_ref().map(height_map_from_gui);
    }
    dst
}

fn repeat_to_gui(r: model::TextureRepeat) -> gui::GuiTextureRepeat {
    match r {
        model::TextureRepeat::Tile => gui::GuiTextureRepeat::Tile,
        model::TextureRepeat::Mirror => gui::GuiTextureRepeat::Mirror,
        model::TextureRepeat::Clamp => gui::GuiTextureRepeat::Clamp,
    }
}

fn repeat_from_gui(r: gui::GuiTextureRepeat) -> model::TextureRepeat {
    match r {
        gui::GuiTextureRepeat::Tile => model::TextureRepeat::Tile,
        gui::GuiTextureRepeat::Mirror => model::TextureRepeat::Mirror,
        gui::GuiTextureRepeat::Clamp => model::TextureRepeat::Clamp,
    }
}

fn checker_to_gui(c: model::AppearanceChecker) -> gui::GuiAppearanceChecker {
    gui::GuiAppearanceChecker {
        colors: c.colors,
        soften: c.soften,
        fade: c.fade,
        offset_mm: c.offset_mm,
        rotation_degrees: c.rotation_degrees,
        size_mm: c.size_mm,
        link_scale: c.link_scale,
        repeat: c.repeat.map(repeat_to_gui),
    }
}

fn checker_from_gui(c: gui::GuiAppearanceChecker) -> model::AppearanceChecker {
    model::AppearanceChecker {
        colors: c.colors,
        soften: c.soften,
        fade: c.fade,
        offset_mm: c.offset_mm,
        rotation_degrees: c.rotation_degrees,
        size_mm: c.size_mm,
        link_scale: c.link_scale,
        repeat: c.repeat.map(repeat_from_gui),
    }
}

fn ceramic_to_gui(c: &model::CeramicAppearance) -> gui::GuiCeramicAppearance {
    gui::GuiCeramicAppearance {
        kind: match c.kind {
            model::CeramicKind::Ceramic => gui::GuiCeramicKind::Ceramic,
            model::CeramicKind::Porcelain => gui::GuiCeramicKind::Porcelain,
        },
        finish: match c.finish {
            model::CeramicFinish::Glazed => gui::GuiCeramicFinish::Glazed,
            model::CeramicFinish::Satin => gui::GuiCeramicFinish::Satin,
            model::CeramicFinish::Matte => gui::GuiCeramicFinish::Matte,
        },
        finish_bumps: gui::GuiAppearanceBump {
            enabled: c.finish_bumps.enabled,
            amount: c.finish_bumps.amount,
        },
        relief: gui::GuiAppearanceBump {
            enabled: c.relief.enabled,
            amount: c.relief.amount,
        },
        custom_bump: c.custom_bump.as_ref().map(height_map_to_gui),
        relief_image: c.relief_image.as_ref().map(height_map_to_gui),
        tint: gui::GuiAppearanceTint {
            enabled: c.tint.enabled,
            color: c.tint.color,
        },
    }
}

fn ceramic_from_gui(c: &gui::GuiCeramicAppearance) -> model::CeramicAppearance {
    let mut dst = model::CeramicAppearance {
        kind: match c.kind {
            gui::GuiCeramicKind::Ceramic => model::CeramicKind::Ceramic,
            gui::GuiCeramicKind::Porcelain => model::CeramicKind::Porcelain,
        },
        finish: match c.finish {
            gui::GuiCeramicFinish::Glazed => model::CeramicFinish::Glazed,
            gui::GuiCeramicFinish::Satin => model::CeramicFinish::Satin,
            gui::GuiCeramicFinish::Matte => model::CeramicFinish::Matte,
        },
        custom_bump: c.custom_bump.as_ref().map(height_map_from_gui),
        relief_image: c.relief_image.as_ref().map(height_map_from_gui),
        ..Default::default()
    };
    dst.finish_bumps.enabled = c.finish_bumps.enabled;
    dst.finish_bumps.amount = c.finish_bumps.amount;
    dst.relief.enabled = c.relief.enabled;
    dst.relief.amount = c.relief.amount;
    dst.tint.enabled = c.tint.enabled;
    dst.tint.color = c.tint.color;
    dst
}

fn concrete_to_gui(c: &model::ConcreteAppearance) -> gui::GuiConcreteAppearance {
    gui::GuiConcreteAppearance {
        sealant: match c.sealant {
            model::ConcreteSealant::None => gui::GuiConcreteSealant::None,
            model::ConcreteSealant::Epoxy => gui::GuiConcreteSealant::Epoxy,
            model::ConcreteSealant::Acrylic => gui::GuiConcreteSealant::Acrylic,
        },
        finish: match c.finish {
            model::ConcreteFinish::BroomStraight => gui::GuiConcreteFinish::BroomStraight,
            model::ConcreteFinish::BroomCurved => gui::GuiConcreteFinish::BroomCurved,
            model::ConcreteFinish::Smooth => gui::GuiConcreteFinish::Smooth,
            model::ConcreteFinish::Polished => gui::GuiConcreteFinish::Polished,
            model::ConcreteFinish::Stamped => gui::GuiConcreteFinish::Stamped,
        },
        weathering: c.weathering,
        tint: gui::GuiAppearanceTint {
            enabled: c.tint.enabled,
            color: c.tint.color,
        },
        stamped_image: c.stamped_image.as_ref().map(height_map_to_gui),
        weathering_image: c.weathering_image.as_ref().map(height_map_to_gui),
    }
}

fn concrete_from_gui(c: &gui::GuiConcreteAppearance) -> model::ConcreteAppearance {
    let mut dst = model::ConcreteAppearance {
        sealant: match c.sealant {
            gui::GuiConcreteSealant::None => model::ConcreteSealant::None,
            gui::GuiConcreteSealant::Epoxy => model::ConcreteSealant::Epoxy,
            gui::GuiConcreteSealant::Acrylic => model::ConcreteSealant::Acrylic,
        },
        finish: match c.finish {
            gui::GuiConcreteFinish::BroomStraight => model::ConcreteFinish::BroomStraight,
            gui::GuiConcreteFinish::BroomCurved => model::ConcreteFinish::BroomCurved,
            gui::GuiConcreteFinish::Smooth => model::ConcreteFinish::Smooth,
            gui::GuiConcreteFinish::Polished => model::ConcreteFinish::Polished,
            gui::GuiConcreteFinish::Stamped => model::ConcreteFinish::Stamped,
        },
        weathering: c.weathering,
        stamped_image: c.stamped_image.as_ref().map(height_map_from_gui),
        weathering_image: c.weathering_image.as_ref().map(height_map_from_gui),
        ..Default::default()
    };
    dst.tint.enabled = c.tint.enabled;
    dst.tint.color = c.tint.color;
    dst
}

fn metal_to_gui(m: &model::MetalAppearance) -> gui::GuiMetalAppearance {
    gui::GuiMetalAppearance {
        kind: match m.kind {
            model::MetalKind::Aluminum => gui::GuiMetalKind::Aluminum,
            model::MetalKind::AnodizedAluminum => gui::GuiMetalKind::AnodizedAluminum,
            model::MetalKind::Chrome => gui::GuiMetalKind::Chrome,
            model::MetalKind::Copper => gui::GuiMetalKind::Copper,
            model::MetalKind::Brass => gui::GuiMetalKind::Brass,
            model::MetalKind::Bronze => gui::GuiMetalKind::Bronze,
            model::MetalKind::StainlessSteel => gui::GuiMetalKind::StainlessSteel,
            model::MetalKind::Zinc => gui::GuiMetalKind::Zinc,
        },
        finish: match m.finish {
            model::MetalFinish::Polished => gui::GuiMetalFinish::Polished,
            model::MetalFinish::SemiPolished => gui::GuiMetalFinish::SemiPolished,
            model::MetalFinish::Satin => gui::GuiMetalFinish::Satin,
            model::MetalFinish::Brushed => gui::GuiMetalFinish::Brushed,
        },
        relief: gui::GuiAppearanceBump {
            enabled: m.relief.enabled,
            amount: m.relief.amount,
        },
        cutouts: m.cutouts,
        tint: gui::GuiAppearanceTint {
            enabled: m.tint.enabled,
            color: m.tint.color,
        },
        relief_image: m.relief_image.as_ref().map(height_map_to_gui),
        cutout_image: m.cutout_image.as_ref().map(height_map_to_gui),
    }
}

fn metal_from_gui(m: &gui::GuiMetalAppearance) -> model::MetalAppearance {
    let mut dst = model::MetalAppearance {
        kind: match m.kind {
            gui::GuiMetalKind::Aluminum => model::MetalKind::Aluminum,
            gui::GuiMetalKind::AnodizedAluminum => model::MetalKind::AnodizedAluminum,
            gui::GuiMetalKind::Chrome => model::MetalKind::Chrome,
            gui::GuiMetalKind::Copper => model::MetalKind::Copper,
            gui::GuiMetalKind::Brass => model::MetalKind::Brass,
            gui::GuiMetalKind::Bronze => model::MetalKind::Bronze,
            gui::GuiMetalKind::StainlessSteel => model::MetalKind::StainlessSteel,
            gui::GuiMetalKind::Zinc => model::MetalKind::Zinc,
        },
        finish: match m.finish {
            gui::GuiMetalFinish::Polished => model::MetalFinish::Polished,
            gui::GuiMetalFinish::SemiPolished => model::MetalFinish::SemiPolished,
            gui::GuiMetalFinish::Satin => model::MetalFinish::Satin,
            gui::GuiMetalFinish::Brushed => model::MetalFinish::Brushed,
        },
        cutouts: m.cutouts,
        relief_image: m.relief_image.as_ref().map(height_map_from_gui),
        cutout_image: m.cutout_image.as_ref().map(height_map_from_gui),
        ..Default::default()
    };
    dst.relief.enabled = m.relief.enabled;
    dst.relief.amount = m.relief.amount;
    dst.tint.enabled = m.tint.enabled;
    dst.tint.color = m.tint.color;
    dst
}

fn material_type_to_gui(t: model::MaterialType) -> gui::GuiMaterialType {
    match t {
        model::MaterialType::Plastic => gui::GuiMaterialType::Plastic,
        model::MaterialType::Metal => gui::GuiMaterialType::Metal,
        model::MaterialType::Wood => gui::GuiMaterialType::Wood,
        model::MaterialType::Glass => gui::GuiMaterialType::Glass,
        model::MaterialType::Ceramic => gui::GuiMaterialType::Ceramic,
        model::MaterialType::Stone => gui::GuiMaterialType::Stone,
        model::MaterialType::Liquid => gui::GuiMaterialType::Liquid,
        model::MaterialType::Gas => gui::GuiMaterialType::Gas,
        model::MaterialType::Masonry => gui::GuiMaterialType::Masonry,
        model::MaterialType::Textile => gui::GuiMaterialType::Textile,
        model::MaterialType::PaintCoating => gui::GuiMaterialType::PaintCoating,
        model::MaterialType::Earth => gui::GuiMaterialType::Earth,
        model::MaterialType::Generic => gui::GuiMaterialType::Generic,
        model::MaterialType::Concrete => gui::GuiMaterialType::Concrete,
    }
}

fn material_type_from_gui(t: gui::GuiMaterialType) -> model::MaterialType {
    match t {
        gui::GuiMaterialType::Plastic => model::MaterialType::Plastic,
        gui::GuiMaterialType::Metal => model::MaterialType::Metal,
        gui::GuiMaterialType::Wood => model::MaterialType::Wood,
        gui::GuiMaterialType::Glass => model::MaterialType::Glass,
        gui::GuiMaterialType::Ceramic => model::MaterialType::Ceramic,
        gui::GuiMaterialType::Stone => model::MaterialType::Stone,
        gui::GuiMaterialType::Liquid => model::MaterialType::Liquid,
        gui::GuiMaterialType::Gas => model::MaterialType::Gas,
        gui::GuiMaterialType::Masonry => model::MaterialType::Masonry,
        gui::GuiMaterialType::Textile => model::MaterialType::Textile,
        gui::GuiMaterialType::PaintCoating => model::MaterialType::PaintCoating,
        gui::GuiMaterialType::Earth => model::MaterialType::Earth,
        gui::GuiMaterialType::Generic => model::MaterialType::Generic,
        gui::GuiMaterialType::Concrete => model::MaterialType::Concrete,
    }
}
