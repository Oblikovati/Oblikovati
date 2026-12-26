// SPDX-License-Identifier: GPL-2.0-only
//! The form of the Appearance Editor. The owner of the assets describes its sections and fields,
//! and the window draws any form, thus a new kind of appearance needs no new window (#4429).

/// The value that the user gives to one field.
#[derive(Clone, Debug, PartialEq)]
pub enum SurfaceValue {
    Choice(String),
    Number(f64),
    Color([u8; 3]),
    Flag(bool),
    /// A picture file for an image slot: its plain name and its pixels.
    Picture(String, SurfacePicture),
    /// A computed texture for an image slot, for example `Checker`.
    Texture(String),
    /// Make an image slot empty.
    NoImage,
}

/// One control of the form with its present value.
#[derive(Clone, Debug, PartialEq)]
pub enum SurfaceControl {
    Choice {
        options: Vec<String>,
        selected: String,
    },
    Color([u8; 3]),
    Number(SurfaceNumber),
    /// A number with names for usual values; another number selects `Custom`.
    Preset {
        options: Vec<String>,
        selected: String,
        number: SurfaceNumber,
    },
    Flag(bool),
    /// A picture that only shows the result, for example the ramp of a gradient.
    Strip(SurfacePicture),
    /// `shown` has the name and the picture of the image; `kinds` are the computed textures.
    Image {
        shown: Option<(String, SurfacePicture)>,
        is_file: bool,
        kinds: Vec<String>,
    },
}

/// A number with its limits; the owner of the form keeps a value inside them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SurfaceNumber {
    pub value: f64,
    pub least: f64,
    pub most: f64,
    pub decimals: usize,
    pub unit: &'static str,
}

/// A caption and its control.
#[derive(Clone, Debug, PartialEq)]
pub struct SurfaceField {
    pub id: String,
    pub label: String,
    pub enabled: bool,
    pub control: SurfaceControl,
}

/// Fields below one header. `switch` is the check box of an optional effect.
#[derive(Clone, Debug, PartialEq)]
pub struct SurfaceSection {
    pub id: String,
    pub title: String,
    pub switch: Option<bool>,
    pub is_open: bool,
    pub fields: Vec<SurfaceField>,
}

/// Pixels in rows from the top; example: a sphere with the appearance.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SurfacePicture {
    pub extent: [u32; 2],
    pub rgb: std::sync::Arc<Vec<[u8; 3]>>,
}

/// Name and texts of an appearance.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SurfaceInformation {
    pub name: String,
    pub description: String,
    pub keywords: String,
}

/// One appearance in the Appearance Browser.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AppearanceRow {
    pub id: String,
    pub name: String,
    /// The kind of the appearance, for example `Ceramic`.
    pub kind: String,
    pub category: String,
    /// The document owns the appearance; a user can edit only those.
    pub in_document: bool,
    pub picture: SurfacePicture,
}

/// The body in the preview of the editor.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PreviewScene {
    #[default]
    Sphere,
    Cube,
    Cylinder,
    Plane,
    Walls,
    GlassCurtainWall,
    PoolOfLiquid,
    Torus,
}

impl PreviewScene {
    pub const ALL: [Self; 8] = [
        Self::Sphere,
        Self::Cube,
        Self::Cylinder,
        Self::Plane,
        Self::GlassCurtainWall,
        Self::Walls,
        Self::PoolOfLiquid,
        Self::Torus,
    ];

    /// The name in the Scene menu.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::PreviewScene;
    /// assert_eq!(PreviewScene::PoolOfLiquid.label(), "Pool of Liquid");
    /// ```
    pub const fn label(self) -> &'static str {
        match self {
            Self::Sphere => "Sphere",
            Self::Cube => "Cube",
            Self::Cylinder => "Cylinder",
            Self::Plane => "Plane",
            Self::Walls => "Walls",
            Self::GlassCurtainWall => "Glass Curtain Wall",
            Self::PoolOfLiquid => "Pool of Liquid",
            Self::Torus => "Torus",
        }
    }
}

/// The light in the preview of the editor.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PreviewLight {
    #[default]
    GridLight,
    Plaza,
    Snowfield,
    WarmLight,
}

impl PreviewLight {
    pub const ALL: [Self; 4] = [
        Self::GridLight,
        Self::Plaza,
        Self::Snowfield,
        Self::WarmLight,
    ];

    /// The name in the Environment menu.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::PreviewLight;
    /// assert_eq!(PreviewLight::GridLight.label(), "Grid Light");
    /// ```
    pub const fn label(self) -> &'static str {
        match self {
            Self::GridLight => "Grid Light",
            Self::Plaza => "Plaza",
            Self::Snowfield => "Snowfield",
            Self::WarmLight => "Warm Light",
        }
    }
}

/// The open edit of one appearance. The owner of the assets implements it, and the window and its
/// host know only this contract. A `slot` is the identity of an image field.
pub trait AppearanceEditing {
    /// The kind of the appearance, for example `Ceramic`.
    fn family(&self) -> &str;
    fn information(&self) -> &SurfaceInformation;
    fn set_information(&mut self, information: SurfaceInformation);
    /// The sections of the appearance, or of the texture in `slot`.
    fn form(&self, slot: Option<&str>) -> Vec<SurfaceSection>;
    /// Give `value` to a field, or switch a section with its identity and a flag. The answer is
    /// the image slot that needs a picture file before the change has an effect.
    fn change(
        &mut self,
        slot: Option<&str>,
        field: &str,
        value: SurfaceValue,
    ) -> Result<Option<String>, String>;
    /// The appearance on a body.
    fn preview(&self, scene: PreviewScene, light: PreviewLight, side: u32) -> SurfacePicture;
    /// The texture of `slot` over one sample, with its width and height in millimeters.
    fn texture(&self, slot: &str, side: u32) -> Option<(SurfacePicture, [f64; 2])>;
    /// The kind of a computed texture, or the name of the picture file.
    fn texture_name(&self, slot: &str) -> Option<String>;
    /// The body that shows this kind best.
    fn scene(&self) -> PreviewScene;
    /// The changes that the document does not have yet.
    fn is_changed(&self) -> bool;
}
