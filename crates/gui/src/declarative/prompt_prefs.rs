// SPDX-License-Identifier: GPL-2.0-only
//! Declarative prompt-frequency preferences owned by `GuiFrameEngine` without importing frozen
//! `oblikovati_model` types (`#4307`).

use serde::{Deserialize, Serialize};

/// Guarded shell prompt categories configurable by the user.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub enum DeclarativePromptKind {
    #[default]
    SaveChanges,
    ExitEnvironment,
}

/// Frequency policy controlling how often a guarded shell prompt appears.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub enum DeclarativePromptFrequency {
    #[default]
    AlwaysShow,
    OncePerOperation,
    SuppressForSession,
    SuppressPermanently,
}

impl DeclarativePromptFrequency {
    /// Return the human-readable UI label for this prompt frequency.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::DeclarativePromptFrequency;
    /// assert_eq!(
    ///     DeclarativePromptFrequency::AlwaysShow.label(),
    ///     "Always show this message",
    /// );
    /// ```
    pub const fn label(self) -> &'static str {
        match self {
            Self::AlwaysShow => "Always show this message",
            Self::OncePerOperation => "Show once per operation",
            Self::SuppressForSession => "Suppress for this session",
            Self::SuppressPermanently => "Suppress permanently",
        }
    }
}

/// Stored declarative prompt frequencies for guarded shell transitions.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct DeclarativePromptPreferences {
    pub save_changes: DeclarativePromptFrequency,
    pub exit_environment: DeclarativePromptFrequency,
}

impl DeclarativePromptPreferences {
    /// Return a copy of these preferences with `prompt` updated to `frequency`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{
    ///     DeclarativePromptFrequency, DeclarativePromptKind, DeclarativePromptPreferences,
    /// };
    /// let prefs = DeclarativePromptPreferences::default().with(
    ///     DeclarativePromptKind::SaveChanges,
    ///     DeclarativePromptFrequency::OncePerOperation,
    /// );
    /// assert_eq!(
    ///     prefs.frequency(DeclarativePromptKind::SaveChanges),
    ///     DeclarativePromptFrequency::OncePerOperation,
    /// );
    /// ```
    pub const fn with(
        mut self,
        prompt: DeclarativePromptKind,
        frequency: DeclarativePromptFrequency,
    ) -> Self {
        match prompt {
            DeclarativePromptKind::SaveChanges => self.save_changes = frequency,
            DeclarativePromptKind::ExitEnvironment => self.exit_environment = frequency,
        }
        self
    }

    /// Return the configured [`DeclarativePromptFrequency`] for `prompt`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{
    ///     DeclarativePromptFrequency, DeclarativePromptKind, DeclarativePromptPreferences,
    /// };
    /// let prefs = DeclarativePromptPreferences::default();
    /// assert_eq!(
    ///     prefs.frequency(DeclarativePromptKind::ExitEnvironment),
    ///     DeclarativePromptFrequency::AlwaysShow,
    /// );
    /// ```
    pub const fn frequency(self, prompt: DeclarativePromptKind) -> DeclarativePromptFrequency {
        match prompt {
            DeclarativePromptKind::SaveChanges => self.save_changes,
            DeclarativePromptKind::ExitEnvironment => self.exit_environment,
        }
    }

    /// Return a copy with session-only suppressions reset to `AlwaysShow` for persistence.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{
    ///     DeclarativePromptFrequency, DeclarativePromptKind, DeclarativePromptPreferences,
    /// };
    /// let prefs = DeclarativePromptPreferences::default()
    ///     .with(DeclarativePromptKind::SaveChanges, DeclarativePromptFrequency::SuppressPermanently)
    ///     .with(DeclarativePromptKind::ExitEnvironment, DeclarativePromptFrequency::SuppressForSession);
    /// let persisted = prefs.for_persistence();
    /// assert_eq!(persisted.save_changes, DeclarativePromptFrequency::SuppressPermanently);
    /// assert_eq!(persisted.exit_environment, DeclarativePromptFrequency::AlwaysShow);
    /// ```
    pub const fn for_persistence(self) -> Self {
        Self {
            save_changes: strip_session_only(self.save_changes),
            exit_environment: strip_session_only(self.exit_environment),
        }
    }
}

const fn strip_session_only(frequency: DeclarativePromptFrequency) -> DeclarativePromptFrequency {
    match frequency {
        DeclarativePromptFrequency::SuppressForSession => DeclarativePromptFrequency::AlwaysShow,
        other => other,
    }
}
