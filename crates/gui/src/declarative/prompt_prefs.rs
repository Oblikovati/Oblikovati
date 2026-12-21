// SPDX-License-Identifier: GPL-2.0-only
//! Declarative prompt-frequency preferences owned by `GuiFrameEngine` without importing frozen
//! `oblikovati_model` types (`#4307`).

use serde::{Deserialize, Serialize};

/// Guarded application prompt categories configurable by the user.
#[derive(Clone, Copy, Debug, Default, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub enum DeclarativePromptKind {
    #[default]
    SaveChanges,
    ExitEnvironment,
    ExistingSectionView,
    DuplicateSketchConstraint,
    OverConstrainedSketch,
    RemoveSketchConstraintsOnMove,
}

impl DeclarativePromptKind {
    /// All six guarded application prompts in canonical order.
    pub const ALL: [Self; 6] = [
        Self::SaveChanges,
        Self::ExitEnvironment,
        Self::ExistingSectionView,
        Self::DuplicateSketchConstraint,
        Self::OverConstrainedSketch,
        Self::RemoveSketchConstraintsOnMove,
    ];
}

/// Frequency policy controlling how often a guarded application prompt appears.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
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

    /// Return whether this frequency outlives the current session and should be persisted.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::DeclarativePromptFrequency;
    /// assert!(DeclarativePromptFrequency::SuppressPermanently.is_durable());
    /// assert!(!DeclarativePromptFrequency::SuppressForSession.is_durable());
    /// ```
    pub const fn is_durable(self) -> bool {
        !matches!(self, Self::SuppressForSession)
    }
}

/// Stored declarative prompt frequencies for guarded application transitions.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DeclarativePromptPreferences {
    pub save_changes: DeclarativePromptFrequency,
    pub exit_environment: DeclarativePromptFrequency,
    pub existing_section_view: DeclarativePromptFrequency,
    pub duplicate_sketch_constraint: DeclarativePromptFrequency,
    pub over_constrained_sketch: DeclarativePromptFrequency,
    pub remove_sketch_constraints_on_move: DeclarativePromptFrequency,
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
            DeclarativePromptKind::ExistingSectionView => self.existing_section_view = frequency,
            DeclarativePromptKind::DuplicateSketchConstraint => {
                self.duplicate_sketch_constraint = frequency
            }
            DeclarativePromptKind::OverConstrainedSketch => {
                self.over_constrained_sketch = frequency
            }
            DeclarativePromptKind::RemoveSketchConstraintsOnMove => {
                self.remove_sketch_constraints_on_move = frequency
            }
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
            DeclarativePromptKind::ExistingSectionView => self.existing_section_view,
            DeclarativePromptKind::DuplicateSketchConstraint => self.duplicate_sketch_constraint,
            DeclarativePromptKind::OverConstrainedSketch => self.over_constrained_sketch,
            DeclarativePromptKind::RemoveSketchConstraintsOnMove => {
                self.remove_sketch_constraints_on_move
            }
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
            existing_section_view: strip_session_only(self.existing_section_view),
            duplicate_sketch_constraint: strip_session_only(self.duplicate_sketch_constraint),
            over_constrained_sketch: strip_session_only(self.over_constrained_sketch),
            remove_sketch_constraints_on_move: strip_session_only(
                self.remove_sketch_constraints_on_move,
            ),
        }
    }
}

const fn strip_session_only(frequency: DeclarativePromptFrequency) -> DeclarativePromptFrequency {
    match frequency {
        DeclarativePromptFrequency::SuppressForSession => DeclarativePromptFrequency::AlwaysShow,
        other => other,
    }
}
