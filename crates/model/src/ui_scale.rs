// SPDX-License-Identifier: GPL-2.0-only
//! UI content preferences are separate from native backing-pixel scale (#3850).

pub use oblikovati_foundation::UiScaleOptions;

/// An injected application preference owner publishes values only after successful storage.
pub trait UiScalePreferenceAccess {
    /// Read validated scale factors; example: `preferences.ui_scale().font()`.
    fn ui_scale(&self) -> UiScaleOptions;
    /// Persist an edit independently of document history; example: `preferences.set_ui_scale(options)?`.
    fn set_ui_scale(&mut self, options: UiScaleOptions) -> Result<(), String>;
}

#[cfg(test)]
mod tests;
