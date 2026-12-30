// SPDX-License-Identifier: GPL-2.0-only
/// Copied physical modifiers; no native event or display pointer escapes the platform boundary.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ViewportModifiers {
    pub shift: bool,
    pub control: bool,
    pub alt: bool,
    pub super_key: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewportButton {
    Left,
    Middle,
    Right,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewportKey {
    Pan,
    Zoom,
    Orbit,
    Cancel,
    Home,
    Previous,
    Save,
    Undo,
    Redo,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewportInput {
    Button {
        button: ViewportButton,
        pressed: bool,
        position: [i32; 2],
        modifiers: ViewportModifiers,
    },
    /// Comes before a press: true when it came fast after the last press of the same button.
    /// A platform that does not send it leaves the time between two clicks to the frames.
    RepeatedPress(bool),
    Motion {
        position: [i32; 2],
        modifiers: ViewportModifiers,
    },
    Wheel {
        notches: i32,
        position: [i32; 2],
    },
    Key {
        key: ViewportKey,
        pressed: bool,
    },
    PhysicalKey {
        key: crate::ViewportPhysicalKey,
        layout_key: crate::ViewportPhysicalKey,
        command: Option<ViewportKey>,
        pressed: bool,
        modifiers: ViewportModifiers,
    },
    Text(char),
}
/// Camera-only requests to the kernel adapter; they cannot change document geometry.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ViewportNavigation {
    /// Fit displayed geometry with a fractional border; example: `Fit { margin: 0.1 }`.
    Fit {
        margin: f64,
    },
    /// Restore the Y-up isometric view and fit; example: `Home { margin: 0.1 }`.
    Home {
        margin: f64,
    },
    /// Fit the depth range to what is displayed; a new viewpoint must not clip the model.
    FitDepth,
    Pan([i32; 2]),
    Orbit {
        yaw: f64,
        pitch: f64,
    },
    Zoom {
        factor: f64,
        anchor: Option<[i32; 2]>,
    },
}
#[cfg(any(
    target_os = "linux",
    target_os = "windows",
    target_os = "macos",
    target_arch = "wasm32",
    test
))]
impl ViewportNavigation {
    pub(crate) fn validate(self, extent: [u32; 2]) -> Result<(), String> {
        let valid = match self {
            Self::Fit { margin } | Self::Home { margin } => (0.0..1.0).contains(&margin),
            Self::FitDepth => true,
            Self::Pan([_, y]) => y.checked_neg().is_some(),
            Self::Orbit { yaw, pitch } => yaw.is_finite() && pitch.is_finite(),
            Self::Zoom { factor, anchor } => {
                factor.is_finite()
                    && factor > 0.
                    && factor.recip().is_finite()
                    && valid_zoom_anchor(anchor, extent)
            }
        };
        if !valid {
            return Err(format!(
                "viewport navigation {self:?}, extent {extent:?}: expected finite camera movement and representable pixel coordinates"
            ));
        }
        Ok(())
    }
    pub(crate) fn is_stationary(self) -> bool {
        match self {
            Self::Fit { .. } | Self::Home { .. } | Self::FitDepth => false,
            Self::Pan(delta) => delta == [0; 2],
            Self::Orbit { yaw, pitch } => yaw == 0. && pitch == 0.,
            Self::Zoom { factor, .. } => factor == 1.,
        }
    }
}
#[cfg(any(
    target_os = "linux",
    target_os = "windows",
    target_os = "macos",
    target_arch = "wasm32",
    test
))]
fn valid_zoom_anchor(anchor: Option<[i32; 2]>, extent: [u32; 2]) -> bool {
    anchor.is_none_or(|[_, y]| {
        i32::try_from(extent[1])
            .ok()
            .is_some_and(|height| height.checked_sub(y).is_some())
    })
}
#[cfg(test)]
mod tests;
