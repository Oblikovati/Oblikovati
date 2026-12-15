// SPDX-License-Identifier: GPL-2.0-only
//! Pure GUI view-model DTOs for appearance and material editors (#4308).

/// Application-owned information and editor settings for one document appearance.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuiAppearanceMetadata {
    pub description: String,
    pub keywords: String,
    pub reflectivity: Option<GuiAppearanceReflectivity>,
    pub transparency: Option<GuiAppearanceTransparency>,
    pub generic_effects: Option<GuiGenericAppearanceEffects>,
    pub checker: Option<GuiAppearanceChecker>,
    pub ceramic: Option<GuiCeramicAppearance>,
    pub concrete: Option<GuiConcreteAppearance>,
    pub metal: Option<GuiMetalAppearance>,
}

/// Generic appearance reflection strengths as percentages.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GuiAppearanceReflectivity {
    pub enabled: bool,
    pub direct: u8,
    pub oblique: u8,
}

impl Default for GuiAppearanceReflectivity {
    fn default() -> Self {
        Self {
            enabled: false,
            direct: 50,
            oblique: 50,
        }
    }
}

/// A Generic appearance's transmission settings, retained when disabled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GuiAppearanceTransparency {
    pub enabled: bool,
    pub amount: u8,
    pub translucency: u8,
    pub refraction: GuiRefractionPreset,
    pub custom_index_milli: u16,
}

impl Default for GuiAppearanceTransparency {
    fn default() -> Self {
        Self {
            enabled: false,
            amount: 30,
            translucency: 0,
            refraction: GuiRefractionPreset::Glass,
            custom_index_milli: 1520,
        }
    }
}

impl GuiAppearanceTransparency {
    /// Read the selected index of refraction, e.g. `effect.index_of_refraction()`.
    pub fn index_of_refraction(self) -> f32 {
        let milli = match self.refraction {
            GuiRefractionPreset::Air => 1000,
            GuiRefractionPreset::Water => 1330,
            GuiRefractionPreset::Alcohol => 1360,
            GuiRefractionPreset::Quartz => 1460,
            GuiRefractionPreset::Glass => 1520,
            GuiRefractionPreset::Diamond => 2300,
            GuiRefractionPreset::Custom => self.custom_index_milli,
        };
        f32::from(milli) / 1000.
    }
}

/// Generic Appearance Editor refraction presets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiRefractionPreset {
    Air,
    Water,
    Alcohol,
    Quartz,
    Glass,
    Diamond,
    Custom,
}

/// Generic appearance settings retained when individual effects are disabled.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuiGenericAppearanceEffects {
    pub cutouts_enabled: bool,
    pub bump: GuiAppearanceBump,
    pub illumination: GuiAppearanceIllumination,
    pub tint: GuiAppearanceTint,
    pub rough_surface: Option<Box<GuiGenericRoughSurface>>,
    pub concrete_surface: Option<Box<GuiConcreteAppearance>>,
    pub metal_surface: Option<Box<GuiMetalAppearance>>,
}

/// Diffuse scattering and height inputs retained when a surface becomes Generic.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuiGenericRoughSurface {
    pub bump_image: Option<GuiAppearanceHeightMap>,
    pub relief: GuiAppearanceBump,
    pub relief_image: Option<GuiAppearanceHeightMap>,
}

/// Image-based bump strength.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GuiAppearanceBump {
    pub enabled: bool,
    pub amount: u8,
}

impl Default for GuiAppearanceBump {
    fn default() -> Self {
        Self {
            enabled: false,
            amount: 25,
        }
    }
}

/// Generic self-illumination color, luminance in cd/m², and temperature in K.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GuiAppearanceIllumination {
    pub enabled: bool,
    pub color: [u8; 3],
    pub luminance: u16,
    pub temperature: u16,
}

impl Default for GuiAppearanceIllumination {
    fn default() -> Self {
        Self {
            enabled: false,
            color: [255; 3],
            luminance: 100,
            temperature: 6500,
        }
    }
}

/// Multiplicative filter on an appearance's base color.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GuiAppearanceTint {
    pub enabled: bool,
    pub color: [u8; 3],
}

impl Default for GuiAppearanceTint {
    fn default() -> Self {
        Self {
            enabled: false,
            color: [255; 3],
        }
    }
}

/// Portable 32×32 grayscale height map preview data.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiAppearanceHeightMap {
    name: String,
    samples: Vec<u8>,
}

impl GuiAppearanceHeightMap {
    pub const SIDE: usize = 32;

    /// Construct a validated 32×32 height map; e.g. `GuiAppearanceHeightMap::new("bump.png".into(), vec![0; 1024])`.
    pub fn new(name: String, samples: Vec<u8>) -> Result<Self, String> {
        if name.is_empty() || name.contains(['/', '\\', '\0']) {
            return Err(format!(
                "height map name {name:?}: expected a plain file name"
            ));
        }
        if samples.len() != Self::SIDE * Self::SIDE {
            return Err(format!(
                "height map {name:?} has {} samples: expected {}",
                samples.len(),
                Self::SIDE * Self::SIDE
            ));
        }
        Ok(Self { name, samples })
    }

    /// Return the source file name, e.g. `map.name()`.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Return the stored row-major height samples, e.g. `map.samples()[0]`.
    pub fn samples(&self) -> &[u8] {
        &self.samples
    }
}

/// Procedural checker attached to the Generic Image slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GuiAppearanceChecker {
    pub colors: [[u8; 3]; 2],
    pub soften: u8,
    pub fade: u8,
    pub offset_mm: [i16; 2],
    pub rotation_degrees: i16,
    pub size_mm: [u16; 2],
    pub link_scale: bool,
    pub repeat: [GuiTextureRepeat; 2],
}

impl Default for GuiAppearanceChecker {
    fn default() -> Self {
        Self {
            colors: [[18; 3], [244; 3]],
            soften: 0,
            fade: 100,
            offset_mm: [0; 2],
            rotation_degrees: 0,
            size_mm: [25; 2],
            link_scale: true,
            repeat: [GuiTextureRepeat::Tile; 2],
        }
    }
}

/// Texture repeat mode per sample axis.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiTextureRepeat {
    Tile,
    Mirror,
    Clamp,
}

/// Ceramic appearance recipe.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuiCeramicAppearance {
    pub kind: GuiCeramicKind,
    pub finish: GuiCeramicFinish,
    pub finish_bumps: GuiAppearanceBump,
    pub relief: GuiAppearanceBump,
    pub custom_bump: Option<GuiAppearanceHeightMap>,
    pub relief_image: Option<GuiAppearanceHeightMap>,
    pub tint: GuiAppearanceTint,
}

/// Type selected in the Ceramic section.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiCeramicKind {
    Ceramic,
    #[default]
    Porcelain,
}

/// Available ceramic surface finishes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiCeramicFinish {
    #[default]
    Glazed,
    Satin,
    Matte,
}

impl GuiCeramicFinish {
    /// Return roughness and highlight strength on the shared 0–255 scale.
    pub fn surface(self) -> [u8; 2] {
        match self {
            Self::Glazed => [32, 235],
            Self::Satin => [113, 170],
            Self::Matte => [210, 65],
        }
    }
}

/// Concrete appearance recipe.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiConcreteAppearance {
    pub sealant: GuiConcreteSealant,
    pub finish: GuiConcreteFinish,
    pub weathering: bool,
    pub tint: GuiAppearanceTint,
    pub stamped_image: Option<GuiAppearanceHeightMap>,
    pub weathering_image: Option<GuiAppearanceHeightMap>,
}

impl Default for GuiConcreteAppearance {
    fn default() -> Self {
        Self {
            sealant: Default::default(),
            finish: Default::default(),
            weathering: true,
            tint: Default::default(),
            stamped_image: None,
            weathering_image: None,
        }
    }
}

impl GuiConcreteAppearance {
    /// Compute roughness and highlight strength on the shared 0–255 scale.
    pub fn surface(&self) -> [u8; 2] {
        let roughness = match self.finish {
            GuiConcreteFinish::BroomStraight | GuiConcreteFinish::BroomCurved => 224,
            GuiConcreteFinish::Smooth => 164,
            GuiConcreteFinish::Polished => 97,
            GuiConcreteFinish::Stamped => 207,
        };
        match self.sealant {
            GuiConcreteSealant::None => [roughness, 64],
            GuiConcreteSealant::Epoxy => [roughness / 3, 204],
            GuiConcreteSealant::Acrylic => [(u16::from(roughness) * 3 / 5) as u8, 147],
        }
    }
}

/// Concrete surface coating.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiConcreteSealant {
    #[default]
    None,
    Epoxy,
    Acrylic,
}

/// Concrete surface tooling.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiConcreteFinish {
    #[default]
    BroomStraight,
    BroomCurved,
    Smooth,
    Polished,
    Stamped,
}

/// Metal appearance recipe.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuiMetalAppearance {
    pub kind: GuiMetalKind,
    pub finish: GuiMetalFinish,
    pub relief: GuiAppearanceBump,
    pub cutouts: bool,
    pub tint: GuiAppearanceTint,
    pub relief_image: Option<GuiAppearanceHeightMap>,
    pub cutout_image: Option<GuiAppearanceHeightMap>,
}

/// Alloy and surface treatment presets in the Metal editor.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiMetalKind {
    #[default]
    Aluminum,
    AnodizedAluminum,
    Chrome,
    Copper,
    Brass,
    Bronze,
    StainlessSteel,
    Zinc,
}

impl GuiMetalKind {
    /// Return the preset base color, e.g. `GuiMetalKind::Brass.color()`.
    pub fn color(self) -> [u8; 3] {
        match self {
            Self::Aluminum => [195, 202, 211],
            Self::AnodizedAluminum => [158, 171, 187],
            Self::Chrome => [222, 226, 231],
            Self::Copper => [215, 121, 77],
            Self::Brass => [215, 172, 78],
            Self::Bronze => [171, 116, 69],
            Self::StainlessSteel => [169, 179, 190],
            Self::Zinc => [163, 171, 179],
        }
    }
}

/// Finish of a metal surface.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiMetalFinish {
    #[default]
    Polished,
    SemiPolished,
    Satin,
    Brushed,
}

impl GuiMetalFinish {
    /// Compute roughness and highlight weight, e.g. `GuiMetalFinish::Satin.surface()`.
    pub fn surface(self) -> [u8; 2] {
        match self {
            Self::Polished => [27, 241],
            Self::SemiPolished => [74, 204],
            Self::Satin => [132, 170],
            Self::Brushed => [109, 195],
        }
    }

    /// Compute roughness anisotropy, e.g. `GuiMetalFinish::Brushed.anisotropy()`.
    pub fn anisotropy(self) -> u8 {
        if self == Self::Brushed { 192 } else { 0 }
    }
}

/// Material classification shown in the Identity tab's Type dropdown.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiMaterialType {
    Plastic,
    Metal,
    Wood,
    Glass,
    Ceramic,
    Stone,
    Liquid,
    Gas,
    Masonry,
    Textile,
    PaintCoating,
    Earth,
    #[default]
    Generic,
    Concrete,
}

impl GuiMaterialType {
    const TABLE: [(Self, &'static str); 14] = [
        (Self::Plastic, "Plastic"),
        (Self::Metal, "Metal"),
        (Self::Wood, "Wood"),
        (Self::Glass, "Glass"),
        (Self::Ceramic, "Ceramic"),
        (Self::Stone, "Stone"),
        (Self::Liquid, "Liquid"),
        (Self::Gas, "Gas"),
        (Self::Masonry, "Masonry"),
        (Self::Textile, "Textile"),
        (Self::PaintCoating, "Paint/Coating"),
        (Self::Earth, "Earth"),
        (Self::Generic, "Generic"),
        (Self::Concrete, "Concrete"),
    ];

    /// All choices offered by the Material Editor Identity Type dropdown.
    pub const ALL: [Self; 14] = [
        Self::TABLE[0].0,
        Self::TABLE[1].0,
        Self::TABLE[2].0,
        Self::TABLE[3].0,
        Self::TABLE[4].0,
        Self::TABLE[5].0,
        Self::TABLE[6].0,
        Self::TABLE[7].0,
        Self::TABLE[8].0,
        Self::TABLE[9].0,
        Self::TABLE[10].0,
        Self::TABLE[11].0,
        Self::TABLE[12].0,
        Self::TABLE[13].0,
    ];

    /// Display label for this material type, e.g. `GuiMaterialType::PaintCoating.label()`.
    pub fn label(self) -> &'static str {
        Self::TABLE
            .iter()
            .find(|(k, _)| *k == self)
            .map_or("Generic", |(_, l)| *l)
    }
}

/// Identity and extended physical fields for one document material.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GuiMaterialMetadata {
    pub description: String,
    pub material_type: GuiMaterialType,
    pub comments: String,
    pub keywords: String,
    pub manufacturer: String,
    pub model: String,
    pub cost: String,
    pub url: String,
    pub keynote: String,
    pub mark: String,
    pub shear_modulus: f64,
    pub damping_coefficient: f64,
    pub thermally_treated: bool,
    pub thermal_conductivity_xyz: [f64; 3],
}
