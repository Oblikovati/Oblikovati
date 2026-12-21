// SPDX-License-Identifier: GPL-2.0-only
//! UI content preferences are separate from native backing-pixel scale (#3850).

/// Validated user scale factors; document edits and undo do not change them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UiScaleOptions {
    font: Option<f32>,
    icon: f32,
}

impl Default for UiScaleOptions {
    fn default() -> Self {
        Self {
            font: None,
            icon: 1.,
        }
    }
}

impl UiScaleOptions {
    /// Clamp finite edits to Go's bounds (`font` in `0.5..=2.0`, `icon` in `0.5..=2.5`).
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::UiScaleOptions;
    /// let scale = UiScaleOptions::new(1.5, 2.0).unwrap();
    /// assert_eq!(scale.font(), 1.5);
    /// assert_eq!(scale.icon(), 2.0);
    /// ```
    pub fn new(font: f32, icon: f32) -> Result<Self, String> {
        if !font.is_finite() || !icon.is_finite() {
            return Err(format!(
                "UI scale font={font}, icon={icon}: expected finite scale factors"
            ));
        }
        Ok(Self {
            font: Some(font.clamp(0.5, 2.)),
            icon: icon.clamp(0.5, 2.5),
        })
    }

    /// Keep Go's missing/non-positive stored-value default (`font <= 0` uses automatic sizing).
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::UiScaleOptions;
    /// let scale = UiScaleOptions::from_stored(0.0, 1.5).unwrap();
    /// assert_eq!(scale.saved_font(), None);
    /// assert_eq!(scale.icon(), 1.5);
    /// ```
    pub fn from_stored(font: f32, icon: f32) -> Result<Self, String> {
        let icon = if icon.is_finite() && icon <= 0. {
            1.
        } else {
            icon
        };
        if font.is_finite() && font <= 0. {
            Self::new(1., icon).map(Self::with_automatic_font)
        } else {
            Self::new(font, icon)
        }
    }

    /// Read text size independently of framebuffer density.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::UiScaleOptions;
    /// assert_eq!(UiScaleOptions::default().font(), 1.0);
    /// ```
    pub fn font(self) -> f32 {
        self.font.unwrap_or(1.)
    }

    /// Read an explicit text multiplier, or `None` when automatic text sizing is active.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::UiScaleOptions;
    /// assert_eq!(UiScaleOptions::default().saved_font(), None);
    /// ```
    pub fn saved_font(self) -> Option<f32> {
        self.font
    }

    /// Restore automatic text sizing and retain the icon preference.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::UiScaleOptions;
    /// let scale = UiScaleOptions::new(1.5, 2.0).unwrap().with_automatic_font();
    /// assert_eq!(scale.saved_font(), None);
    /// assert_eq!(scale.icon(), 2.0);
    /// ```
    pub fn with_automatic_font(self) -> Self {
        Self { font: None, ..self }
    }

    /// Read vector-icon size independently of text size.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::UiScaleOptions;
    /// assert_eq!(UiScaleOptions::default().icon(), 1.0);
    /// ```
    pub fn icon(self) -> f32 {
        self.icon
    }
}

/// An injected application preference owner publishes values only after successful storage.
pub trait UiScalePreferenceAccess {
    /// Read validated scale factors; example: `preferences.ui_scale().font()`.
    fn ui_scale(&self) -> UiScaleOptions;
    /// Persist an edit independently of document history; example: `preferences.set_ui_scale(options)?`.
    fn set_ui_scale(&mut self, options: UiScaleOptions) -> Result<(), String>;
}
