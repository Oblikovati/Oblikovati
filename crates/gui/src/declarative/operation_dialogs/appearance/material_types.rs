// SPDX-License-Identifier: GPL-2.0-only
//! What the Material Editor shows, and what it asks from the host (#4429).

/// The open edit of one material; the host owns the values.
///
/// # Example
/// ```
/// let editor = oblikovati_gui::GuiMaterialEditor::default();
/// assert!(editor.refusal.is_empty());
/// ```
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GuiMaterialEditor {
    /// The material as the document has it now.
    pub material: GuiMaterial,
    /// Why the host refused the last change; empty without a refusal.
    pub refusal: String,
}

/// The properties of one material.
///
/// # Example
/// ```
/// let steel = oblikovati_gui::GuiMaterial {
///     id: "steel".into(),
///     name: "Steel".into(),
///     ..Default::default()
/// };
/// assert_eq!(steel.appearance.color, "");
/// ```
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GuiMaterial {
    pub id: String,
    pub name: String,
    pub description: String,
    /// Such as "Metal" or "Plastic".
    pub material_type: String,
    pub comments: String,
    pub keywords: String,
    pub manufacturer: String,
    pub model: String,
    pub cost: String,
    pub url: String,
    pub keynote: String,
    pub mark: String,
    pub appearance: GuiMaterialAppearance,
    pub physical: GuiMaterialPhysics,
}

/// How a material looks: the values of the appearance that the material names. The editor only
/// shows them, thus the host does not store them with the material.
///
/// # Example
/// ```
/// assert!(!oblikovati_gui::GuiMaterialAppearance::default().tint_enabled);
/// ```
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GuiMaterialAppearance {
    /// Such as "RGB(128, 128, 128)".
    pub color: String,
    pub image: String,
    /// Percent.
    pub image_fade: f64,
    pub glossiness: f64,
    /// "Non-Metallic" or "Metallic".
    pub highlights: String,
    pub reflectivity_enabled: bool,
    pub transparency_enabled: bool,
    pub cutouts_enabled: bool,
    pub self_illumination_enabled: bool,
    pub bump_enabled: bool,
    pub tint_enabled: bool,
}

/// The physical properties; the first value of a list is the one of an isotropic material.
///
/// # Example
/// ```
/// use oblikovati_gui::{GuiMaterialBehavior, GuiMaterialPhysics};
/// assert_eq!(GuiMaterialPhysics::default().behavior, GuiMaterialBehavior::Isotropic);
/// ```
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GuiMaterialPhysics {
    pub behavior: GuiMaterialBehavior,
    /// W/(m*K) along X, Y and Z. These are also the axes 1, 2 and 3 of the elastic constants.
    pub thermal_conductivity: [f64; 3],
    /// J/(g*C)
    pub specific_heat: f64,
    /// Micrometers for each meter and degree Celsius, along X, Y and Z.
    pub thermal_expansion: [f64; 3],
    /// GPa along X, Y and Z.
    pub youngs_modulus: [f64; 3],
    /// XY, YZ and XZ.
    pub poissons_ratio: [f64; 3],
    /// GPa for XY, YZ and XZ.
    pub shear_modulus: [f64; 3],
    /// g/cm^3
    pub density: f64,
    pub damping_coefficient: f64,
    /// MPa
    pub yield_strength: f64,
    /// MPa
    pub tensile_strength: f64,
    pub thermally_treated: bool,
}

/// How the physical properties depend on the direction.
///
/// # Example
/// ```
/// let behavior = oblikovati_gui::GuiMaterialBehavior::Orthotropic;
/// assert_ne!(behavior, Default::default());
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiMaterialBehavior {
    #[default]
    Isotropic,
    Orthotropic,
    TransverseIsotropic,
}

impl GuiMaterialBehavior {
    pub(super) const ALL: [Self; 3] = [
        Self::Isotropic,
        Self::Orthotropic,
        Self::TransverseIsotropic,
    ];

    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Isotropic => "Isotropic",
            Self::Orthotropic => "Orthotropic",
            Self::TransverseIsotropic => "Transverse Isotropic",
        }
    }
}

/// One request of the Material Editor.
///
/// # Example
/// ```
/// use oblikovati_gui::GuiMaterialAction;
/// assert_ne!(GuiMaterialAction::Open("steel".into()), GuiMaterialAction::Close);
/// ```
#[derive(Clone, Debug, PartialEq)]
pub enum GuiMaterialAction {
    /// Open the editor of the material with this identity.
    Open(String),
    /// Store the values as one change of the document, and keep the editor open.
    Apply(Box<GuiMaterial>),
    /// Store the values as one change of the document, and close the editor.
    Accept(Box<GuiMaterial>),
    Close,
}

pub(super) const MATERIAL_TYPES: [&str; 14] = [
    "Plastic",
    "Metal",
    "Wood",
    "Glass",
    "Ceramic",
    "Stone",
    "Liquid",
    "Gas",
    "Masonry",
    "Textile",
    "Paint/Coating",
    "Earth",
    "Generic",
    "Concrete",
];
