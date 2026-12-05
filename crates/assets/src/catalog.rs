// SPDX-License-Identifier: GPL-2.0-only
//! Physical `Material`, visual `Appearance`, `AssetCatalog`, `DocumentAssets`,
//! hierarchical `AppearanceOverride`, `ColorScheme`, and private `.opd` codec.

use oblikovati_foundation::{BodyKey, DomainError, FaceKey, OccurrenceId, RawPackageSections};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// OpenPBR / Inventor appearance material family.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum AppearanceFamily {
    Generic,
    Ceramic,
    Concrete,
    Metal,
}

/// Physical engineering material definition (density, elastic/thermal properties, default appearance).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Material {
    pub id: String,
    pub display_name: String,
    pub density_g_cm3: f64,
    pub youngs_modulus_mpa: f64,
    pub poissons_ratio: f64,
    pub yield_strength_mpa: f64,
    pub default_appearance_id: String,
}

/// Visual PBR appearance definition with family, color, reflectivity, transparency, and maps.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Appearance {
    pub id: String,
    pub display_name: String,
    pub family: AppearanceFamily,
    pub base_color_rgb: [f32; 3],
    pub roughness: f32,
    pub metallic: f32,
    pub reflectivity: f32,
    pub transparency: f32,
    pub ior: f32,
    pub cutout_map: Option<String>,
    pub texture_maps: BTreeMap<String, String>,
}

/// Target scope for an `AppearanceOverride` or `AssetAssignment`.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub enum AssignmentTarget {
    Document,
    Body(BodyKey),
    Face(FaceKey),
    Occurrence(OccurrenceId),
}

/// Viewport and canvas color scheme preset.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ColorScheme {
    pub id: String,
    pub display_name: String,
    pub background_top_rgb: [f32; 3],
    pub background_bottom_rgb: [f32; 3],
    pub highlight_rgb: [f32; 3],
}

/// Built-in library catalog of materials, appearances, and color schemes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AssetCatalog {
    materials: BTreeMap<String, Material>,
    appearances: BTreeMap<String, Appearance>,
    color_schemes: BTreeMap<String, ColorScheme>,
}

impl Default for AssetCatalog {
    fn default() -> Self {
        Self::with_builtins()
    }
}

impl AssetCatalog {
    pub fn with_builtins() -> Self {
        let mut catalog = Self {
            materials: BTreeMap::new(),
            appearances: BTreeMap::new(),
            color_schemes: BTreeMap::new(),
        };
        let defaults = [
            Appearance {
                id: "generic-default".into(),
                display_name: "Default".into(),
                family: AppearanceFamily::Generic,
                base_color_rgb: [0.72, 0.75, 0.78],
                roughness: 0.45,
                metallic: 0.0,
                reflectivity: 0.5,
                transparency: 0.0,
                ior: 1.5,
                cutout_map: None,
                texture_maps: BTreeMap::new(),
            },
            Appearance {
                id: "metal-steel".into(),
                display_name: "Steel - Brushed".into(),
                family: AppearanceFamily::Metal,
                base_color_rgb: [0.68, 0.70, 0.73],
                roughness: 0.28,
                metallic: 0.95,
                reflectivity: 0.85,
                transparency: 0.0,
                ior: 2.5,
                cutout_map: None,
                texture_maps: BTreeMap::new(),
            },
            Appearance {
                id: "metal-aluminum".into(),
                display_name: "Aluminum 6061".into(),
                family: AppearanceFamily::Metal,
                base_color_rgb: [0.80, 0.82, 0.85],
                roughness: 0.22,
                metallic: 0.92,
                reflectivity: 0.88,
                transparency: 0.0,
                ior: 1.4,
                cutout_map: None,
                texture_maps: BTreeMap::new(),
            },
            Appearance {
                id: "ceramic-gloss".into(),
                display_name: "Ceramic White".into(),
                family: AppearanceFamily::Ceramic,
                base_color_rgb: [0.95, 0.95, 0.94],
                roughness: 0.12,
                metallic: 0.0,
                reflectivity: 0.75,
                transparency: 0.0,
                ior: 1.52,
                cutout_map: None,
                texture_maps: BTreeMap::new(),
            },
        ];
        for app in defaults {
            catalog.appearances.insert(app.id.clone(), app);
        }
        let materials = [
            Material {
                id: "steel-mild".into(),
                display_name: "Steel, Mild".into(),
                density_g_cm3: 7.85,
                youngs_modulus_mpa: 210_000.0,
                poissons_ratio: 0.30,
                yield_strength_mpa: 250.0,
                default_appearance_id: "metal-steel".into(),
            },
            Material {
                id: "aluminum-6061".into(),
                display_name: "Aluminum 6061".into(),
                density_g_cm3: 2.70,
                youngs_modulus_mpa: 68_900.0,
                poissons_ratio: 0.33,
                yield_strength_mpa: 276.0,
                default_appearance_id: "metal-aluminum".into(),
            },
        ];
        for mat in materials {
            catalog.materials.insert(mat.id.clone(), mat);
        }
        for scheme in [
            ColorScheme {
                id: "light".into(),
                display_name: "Light".into(),
                background_top_rgb: [0.89, 0.92, 0.96],
                background_bottom_rgb: [0.98, 0.98, 0.99],
                highlight_rgb: [0.12, 0.48, 0.95],
            },
            ColorScheme {
                id: "dark".into(),
                display_name: "Dark".into(),
                background_top_rgb: [0.11, 0.13, 0.16],
                background_bottom_rgb: [0.18, 0.20, 0.24],
                highlight_rgb: [0.28, 0.65, 1.0],
            },
        ] {
            catalog.color_schemes.insert(scheme.id.clone(), scheme);
        }
        catalog
    }

    pub fn material(&self, id: &str) -> Option<&Material> {
        self.materials.get(id)
    }

    pub fn appearance(&self, id: &str) -> Option<&Appearance> {
        self.appearances.get(id)
    }

    pub fn color_scheme(&self, id: &str) -> Option<&ColorScheme> {
        self.color_schemes.get(id)
    }

    pub fn materials(&self) -> impl Iterator<Item = &Material> {
        self.materials.values()
    }

    pub fn appearances(&self) -> impl Iterator<Item = &Appearance> {
        self.appearances.values()
    }

    pub fn color_schemes(&self) -> impl Iterator<Item = &ColorScheme> {
        self.color_schemes.values()
    }
}

/// Encapsulated per-document assets, assignments, hierarchical appearance overrides,
/// and private `.opd` section codec with legacy gamma migration.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DocumentAssets {
    materials: BTreeMap<String, Material>,
    appearances: BTreeMap<String, Appearance>,
    active_material_id: String,
    appearance_overrides: BTreeMap<AssignmentTarget, String>,
    active_color_scheme_id: String,
    #[serde(default)]
    legacy_srgb_migrated: bool,
}

impl Default for DocumentAssets {
    fn default() -> Self {
        Self::from_catalog(&AssetCatalog::with_builtins())
    }
}

impl DocumentAssets {
    pub fn from_catalog(catalog: &AssetCatalog) -> Self {
        Self {
            materials: catalog.materials.clone(),
            appearances: catalog.appearances.clone(),
            active_material_id: "steel-mild".into(),
            appearance_overrides: BTreeMap::new(),
            active_color_scheme_id: "light".into(),
            legacy_srgb_migrated: true,
        }
    }

    pub fn active_material(&self) -> Option<&Material> {
        self.materials.get(&self.active_material_id)
    }

    pub fn active_color_scheme_id(&self) -> &str {
        &self.active_color_scheme_id
    }

    pub fn set_active_color_scheme(&mut self, id: impl Into<String>) {
        self.active_color_scheme_id = id.into();
    }

    pub fn materials(&self) -> impl Iterator<Item = &Material> {
        self.materials.values()
    }

    pub fn appearances(&self) -> impl Iterator<Item = &Appearance> {
        self.appearances.values()
    }

    pub fn assign_material(&mut self, material_id: &str) -> Result<(), DomainError> {
        if !self.materials.contains_key(material_id) {
            return Err(DomainError::NotFound {
                kind: "Material",
                key: material_id.to_owned(),
            });
        }
        self.active_material_id = material_id.to_owned();
        Ok(())
    }

    pub fn create_appearance(
        &mut self,
        base_id: &str,
        new_id: impl Into<String>,
        display_name: impl Into<String>,
        as_generic: bool,
    ) -> Result<Appearance, DomainError> {
        let new_id = new_id.into();
        if self.appearances.contains_key(&new_id) {
            return Err(DomainError::Duplicate {
                kind: "Appearance",
                key: new_id,
            });
        }
        let mut cloned = self
            .appearances
            .get(base_id)
            .ok_or_else(|| DomainError::NotFound {
                kind: "Appearance",
                key: base_id.to_owned(),
            })?
            .clone();
        cloned.id = new_id.clone();
        cloned.display_name = display_name.into();
        if as_generic {
            cloned.family = AppearanceFamily::Generic;
        }
        self.appearances.insert(new_id, cloned.clone());
        Ok(cloned)
    }

    pub fn update_appearance(&mut self, updated: Appearance) -> Result<(), DomainError> {
        if !self.appearances.contains_key(&updated.id) {
            return Err(DomainError::NotFound {
                kind: "Appearance",
                key: updated.id,
            });
        }
        self.appearances.insert(updated.id.clone(), updated);
        Ok(())
    }

    pub fn assign_appearance(
        &mut self,
        target: AssignmentTarget,
        appearance_id: &str,
    ) -> Result<(), DomainError> {
        if !self.appearances.contains_key(appearance_id) {
            return Err(DomainError::NotFound {
                kind: "Appearance",
                key: appearance_id.to_owned(),
            });
        }
        self.appearance_overrides
            .insert(target, appearance_id.to_owned());
        Ok(())
    }

    pub fn clear_appearance(&mut self, target: &AssignmentTarget) -> bool {
        self.appearance_overrides.remove(target).is_some()
    }

    /// Resolve effective appearance using strict precedence:
    /// `Occurrence` -> `Face` -> `Body` -> `Document` -> active material default -> `generic-default`.
    pub fn resolve_appearance(
        &self,
        occurrence: Option<OccurrenceId>,
        body: Option<&BodyKey>,
        face: Option<&FaceKey>,
    ) -> Option<&Appearance> {
        let candidates = [
            occurrence.map(AssignmentTarget::Occurrence),
            face.cloned().map(AssignmentTarget::Face),
            body.cloned().map(AssignmentTarget::Body),
            Some(AssignmentTarget::Document),
        ];
        for target in candidates.into_iter().flatten() {
            if let Some(id) = self.appearance_overrides.get(&target)
                && let Some(app) = self.appearances.get(id)
            {
                return Some(app);
            }
        }
        if let Some(mat) = self.active_material()
            && let Some(app) = self.appearances.get(&mat.default_appearance_id)
        {
            return Some(app);
        }
        self.appearances.get("generic-default")
    }

    /// Private `.opd` section encoder owned by `oblikovati-assets`.
    pub fn encode_section(&self, raw: &mut RawPackageSections) -> Result<(), DomainError> {
        let yaml = serde_yaml_ng::to_string(self)
            .map_err(|e| DomainError::codec("assets", format!("YAML encode failed: {e}")))?;
        raw.sections.insert("assets".into(), yaml);
        Ok(())
    }

    /// Private `.opd` section decoder applying legacy sRGB gamma migration when absent.
    pub fn decode_section(raw: &RawPackageSections) -> Result<Self, DomainError> {
        let Some(yaml) = raw.sections.get("assets") else {
            return Ok(Self::default());
        };
        let mut assets: Self = serde_yaml_ng::from_str(yaml)
            .map_err(|e| DomainError::codec("assets", format!("YAML decode failed: {e}")))?;
        if !assets.legacy_srgb_migrated {
            for app in assets.appearances.values_mut() {
                for ch in &mut app.base_color_rgb {
                    *ch = ch.clamp(0.0, 1.0).powf(2.2);
                }
            }
            assets.legacy_srgb_migrated = true;
        }
        Ok(assets)
    }
}
