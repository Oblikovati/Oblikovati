// SPDX-License-Identifier: GPL-2.0-only
//! Strangler bridge between declarative prompt/UI-scale types and `GuiCommandState` /
//! `GuiShellAction` inside `crates/gui/src/declarative/` (#4307).

use super::{DeclarativePromptFrequency, DeclarativePromptKind, DeclarativePromptPreferences};
use crate::{GuiCommandState, GuiShellAction};
use oblikovati_model::application_prompts::{ApplicationPrompt, PromptFrequency};
use oblikovati_model::ui_scale::UiScaleOptions;

impl GuiCommandState {
    /// Project all six [`DeclarativePromptPreferences`] fields onto `self.prompts`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{
    ///     DeclarativePromptFrequency, DeclarativePromptKind, DeclarativePromptPreferences,
    ///     GuiCommandState,
    /// };
    /// let prefs = DeclarativePromptPreferences::default().with(
    ///     DeclarativePromptKind::SaveChanges,
    ///     DeclarativePromptFrequency::OncePerOperation,
    /// );
    /// let mut commands = GuiCommandState::default();
    /// commands.apply_declarative_prompts(prefs);
    /// assert!(commands.prompts.save_changes.durable());
    /// ```
    pub fn apply_declarative_prompts(&mut self, prompts: DeclarativePromptPreferences) {
        self.prompts.save_changes = to_legacy_prompt_frequency(prompts.save_changes);
        self.prompts.exit_environment = to_legacy_prompt_frequency(prompts.exit_environment);
        self.prompts.existing_section_view =
            to_legacy_prompt_frequency(prompts.existing_section_view);
        self.prompts.duplicate_sketch_constraint =
            to_legacy_prompt_frequency(prompts.duplicate_sketch_constraint);
        self.prompts.over_constrained_sketch =
            to_legacy_prompt_frequency(prompts.over_constrained_sketch);
        self.prompts.remove_sketch_constraints_on_move =
            to_legacy_prompt_frequency(prompts.remove_sketch_constraints_on_move);
    }

    /// Set the uniform UI font and icon scale factor when valid; clears on out-of-range values.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::GuiCommandState;
    /// let mut commands = GuiCommandState::default();
    /// commands.set_ui_scale_factor(1.25);
    /// assert!(commands.ui_scale.is_some());
    /// ```
    pub fn set_ui_scale_factor(&mut self, factor: f32) {
        if let Ok(options) = UiScaleOptions::new(factor, factor) {
            self.ui_scale = Some(options);
        } else {
            self.ui_scale = None;
        }
    }
}

impl GuiShellAction {
    /// Extract declarative prompt kind and frequency from `SetPromptFrequency` actions.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{
    ///     DeclarativePromptFrequency, DeclarativePromptKind, GuiShellAction,
    /// };
    /// let action = GuiShellAction::set_declarative_prompt_frequency(
    ///     DeclarativePromptKind::SaveChanges,
    ///     DeclarativePromptFrequency::OncePerOperation,
    /// );
    /// assert_eq!(
    ///     action.declarative_prompt_frequency(),
    ///     Some((
    ///         DeclarativePromptKind::SaveChanges,
    ///         DeclarativePromptFrequency::OncePerOperation,
    ///     )),
    /// );
    /// ```
    pub fn declarative_prompt_frequency(
        &self,
    ) -> Option<(DeclarativePromptKind, DeclarativePromptFrequency)> {
        let Self::SetPromptFrequency { prompt, frequency } = self else {
            return None;
        };
        let kind = from_legacy_prompt_kind(*prompt);
        let mapped = from_legacy_prompt_frequency(*frequency);
        Some((kind, mapped))
    }

    /// Construct a `SetPromptFrequency` action from declarative prompt types.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{
    ///     DeclarativePromptFrequency, DeclarativePromptKind, GuiShellAction,
    /// };
    /// let action = GuiShellAction::set_declarative_prompt_frequency(
    ///     DeclarativePromptKind::ExitEnvironment,
    ///     DeclarativePromptFrequency::SuppressPermanently,
    /// );
    /// assert!(action.declarative_prompt_frequency().is_some());
    /// ```
    pub fn set_declarative_prompt_frequency(
        prompt: DeclarativePromptKind,
        frequency: DeclarativePromptFrequency,
    ) -> Self {
        Self::SetPromptFrequency {
            prompt: to_legacy_prompt_kind(prompt),
            frequency: to_legacy_prompt_frequency(frequency),
        }
    }

    /// Extract the icon scale factor from a `SetUiScale` action, if applicable.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::GuiShellAction;
    /// assert_eq!(GuiShellAction::Exit.ui_scale_factor(), None);
    /// ```
    pub fn ui_scale_factor(&self) -> Option<f32> {
        let Self::SetUiScale(options) = self else {
            return None;
        };
        let factor = options.icon();
        Some(factor)
    }
}

const fn from_legacy_prompt_kind(prompt: ApplicationPrompt) -> DeclarativePromptKind {
    match prompt {
        ApplicationPrompt::SaveChanges => DeclarativePromptKind::SaveChanges,
        ApplicationPrompt::ExitEnvironment => DeclarativePromptKind::ExitEnvironment,
        ApplicationPrompt::ExistingSectionView => DeclarativePromptKind::ExistingSectionView,
        ApplicationPrompt::DuplicateSketchConstraint => {
            DeclarativePromptKind::DuplicateSketchConstraint
        }
        ApplicationPrompt::OverConstrainedSketch => DeclarativePromptKind::OverConstrainedSketch,
        ApplicationPrompt::RemoveSketchConstraintsOnMove => {
            DeclarativePromptKind::RemoveSketchConstraintsOnMove
        }
    }
}

const fn to_legacy_prompt_kind(prompt: DeclarativePromptKind) -> ApplicationPrompt {
    match prompt {
        DeclarativePromptKind::SaveChanges => ApplicationPrompt::SaveChanges,
        DeclarativePromptKind::ExitEnvironment => ApplicationPrompt::ExitEnvironment,
        DeclarativePromptKind::ExistingSectionView => ApplicationPrompt::ExistingSectionView,
        DeclarativePromptKind::DuplicateSketchConstraint => {
            ApplicationPrompt::DuplicateSketchConstraint
        }
        DeclarativePromptKind::OverConstrainedSketch => ApplicationPrompt::OverConstrainedSketch,
        DeclarativePromptKind::RemoveSketchConstraintsOnMove => {
            ApplicationPrompt::RemoveSketchConstraintsOnMove
        }
    }
}

const fn from_legacy_prompt_frequency(frequency: PromptFrequency) -> DeclarativePromptFrequency {
    match frequency {
        PromptFrequency::AlwaysShow => DeclarativePromptFrequency::AlwaysShow,
        PromptFrequency::OncePerOperation => DeclarativePromptFrequency::OncePerOperation,
        PromptFrequency::SuppressForSession => DeclarativePromptFrequency::SuppressForSession,
        PromptFrequency::SuppressPermanently => DeclarativePromptFrequency::SuppressPermanently,
    }
}

const fn to_legacy_prompt_frequency(frequency: DeclarativePromptFrequency) -> PromptFrequency {
    match frequency {
        DeclarativePromptFrequency::AlwaysShow => PromptFrequency::AlwaysShow,
        DeclarativePromptFrequency::OncePerOperation => PromptFrequency::OncePerOperation,
        DeclarativePromptFrequency::SuppressForSession => PromptFrequency::SuppressForSession,
        DeclarativePromptFrequency::SuppressPermanently => PromptFrequency::SuppressPermanently,
    }
}
