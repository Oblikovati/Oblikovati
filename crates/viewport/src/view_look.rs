// SPDX-License-Identifier: GPL-2.0-only
//! How the view shows the solid scene: its faces, its edges, and its lights (#4423).

/// The paint of the solid faces.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ViewportFaces {
    /// Lit faces in the color of the part.
    #[default]
    Lit,
    /// Lit faces in the gray of the same brightness.
    Gray,
    /// Faces that have the color of the background, thus they only hide what is behind them.
    Masked,
    /// No faces.
    Hidden,
}

/// The edges of the solid faces.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ViewportEdges {
    /// No edges.
    #[default]
    Hidden,
    /// The edges that no face hides.
    Visible,
    /// All edges; the ones behind a face are dashed.
    VisibleAndDashed,
}

/// Where the light comes from. Positions and directions are in the space of the model, or in the
/// space of the camera when the light follows it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ViewportLightKind {
    /// Parallel light along `direction`.
    Directional { direction: [f64; 3] },
    /// Light from a point; `attenuation` is its constant and its linear part.
    Point {
        position: [f64; 3],
        attenuation: [f64; 2],
    },
    /// A cone of light; `half_angles` are the full and the last light, in radians.
    Spot {
        position: [f64; 3],
        direction: [f64; 3],
        half_angles: [f64; 2],
        attenuation: [f64; 2],
    },
}

/// One light of the view.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ViewportLight {
    pub kind: ViewportLightKind,
    /// Linear channels from 0 to 1.
    pub color: [f64; 3],
    pub intensity: f64,
    pub follows_camera: bool,
    /// The part of the light that a face keeps away from the faces behind it: 0 is no shadow.
    pub shadow: f64,
}

/// All lights of the view.
#[derive(Clone, Debug, PartialEq)]
pub struct ViewportLightRig {
    /// The light that comes from all sides.
    pub ambient: f64,
    pub lights: Vec<ViewportLight>,
}

impl Default for ViewportLightRig {
    /// The headlight of a new view; its direction is the one of the Go application.
    fn default() -> Self {
        let kind = ViewportLightKind::Directional {
            direction: [-0.4, -0.6, -0.8],
        };
        let head = ViewportLight {
            kind,
            color: [1.; 3],
            intensity: 1.,
            follows_camera: true,
            shadow: 0.,
        };
        Self {
            ambient: 0.18,
            lights: vec![head],
        }
    }
}

/// The look of the solid scene.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ViewportLook {
    pub faces: ViewportFaces,
    pub edges: ViewportEdges,
    pub lights: ViewportLightRig,
    /// Samples for each pixel, which smooth the edges of the faces and the lines; 0 is no anti-alias.
    pub samples: i32,
}
