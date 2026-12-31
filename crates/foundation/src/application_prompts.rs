// SPDX-License-Identifier: GPL-2.0-only
//! Application prompt frequency preferences; document edits and undo do not change them.

use serde::{Deserialize, Serialize};

/// The prompts a user can quiet from their own frequency list.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum ApplicationPrompt {
    #[default]
    SaveChanges,
    ExitEnvironment,
    ExistingSectionView,
    DuplicateSketchConstraint,
    OverConstrainedSketch,
    RemoveSketchConstraintsOnMove,
    /// A suppressed component is not in the bill of materials.
    SuppressComponent,
    /// The center of gravity is of an earlier state of the model.
    UpdateCenterOfGravity,
    /// A new drawing shows a component whose changed parameters wait for an update.
    OutdatedComponent,
    /// Close Loop tells how to select the curves of the loop.
    CloseLoop,
    /// Scale or Stretch relaxes the dimensions of the selected geometry.
    RelaxSketchDimensions,
}

impl ApplicationPrompt {
    /// All guarded application prompts in canonical order.
    pub const ALL: [Self; 11] = [
        Self::SaveChanges,
        Self::ExitEnvironment,
        Self::ExistingSectionView,
        Self::DuplicateSketchConstraint,
        Self::OverConstrainedSketch,
        Self::RemoveSketchConstraintsOnMove,
        Self::SuppressComponent,
        Self::UpdateCenterOfGravity,
        Self::OutdatedComponent,
        Self::CloseLoop,
        Self::RelaxSketchDimensions,
    ];
}

/// One prompt's frequency; `SuppressForSession` never reaches a stored preference.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PromptFrequency {
    #[default]
    AlwaysShow,
    OncePerOperation,
    SuppressForSession,
    SuppressPermanently,
}

impl PromptFrequency {
    /// Every choice in list order; example: `PromptFrequency::ALL[0]` is `AlwaysShow`.
    pub const ALL: [Self; 4] = [
        Self::AlwaysShow,
        Self::OncePerOperation,
        Self::SuppressForSession,
        Self::SuppressPermanently,
    ];

    /// Return the human-readable UI label for this prompt frequency.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::PromptFrequency;
    /// assert_eq!(
    ///     PromptFrequency::AlwaysShow.label(),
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

    /// Return whether the prompt stays closed without asking the user.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::PromptFrequency;
    /// assert!(PromptFrequency::SuppressForSession.suppressed());
    /// assert!(!PromptFrequency::AlwaysShow.suppressed());
    /// ```
    pub const fn suppressed(self) -> bool {
        match self {
            Self::SuppressForSession | Self::SuppressPermanently => true,
            Self::AlwaysShow | Self::OncePerOperation => false,
        }
    }

    /// Return whether the choice outlives this session and may be persisted.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::PromptFrequency;
    /// assert!(PromptFrequency::SuppressPermanently.durable());
    /// assert!(!PromptFrequency::SuppressForSession.durable());
    /// ```
    pub const fn durable(self) -> bool {
        match self {
            Self::SuppressForSession => false,
            Self::AlwaysShow | Self::OncePerOperation | Self::SuppressPermanently => true,
        }
    }
}

/// The frequency of each guarded application prompt.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PromptPreferences {
    pub save_changes: PromptFrequency,
    pub exit_environment: PromptFrequency,
    pub existing_section_view: PromptFrequency,
    pub duplicate_sketch_constraint: PromptFrequency,
    pub over_constrained_sketch: PromptFrequency,
    pub remove_sketch_constraints_on_move: PromptFrequency,
    pub suppress_component: PromptFrequency,
    pub update_center_of_gravity: PromptFrequency,
    pub outdated_component: PromptFrequency,
    pub close_loop: PromptFrequency,
    pub relax_sketch_dimensions: PromptFrequency,
}

impl PromptPreferences {
    /// Read the configured frequency for one prompt.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::{ApplicationPrompt, PromptFrequency, PromptPreferences};
    /// let prompts = PromptPreferences::default();
    /// assert_eq!(
    ///     prompts.frequency(ApplicationPrompt::SaveChanges),
    ///     PromptFrequency::AlwaysShow,
    /// );
    /// ```
    pub const fn frequency(self, prompt: ApplicationPrompt) -> PromptFrequency {
        match prompt {
            ApplicationPrompt::SaveChanges => self.save_changes,
            ApplicationPrompt::ExitEnvironment => self.exit_environment,
            ApplicationPrompt::ExistingSectionView => self.existing_section_view,
            ApplicationPrompt::DuplicateSketchConstraint => self.duplicate_sketch_constraint,
            ApplicationPrompt::OverConstrainedSketch => self.over_constrained_sketch,
            ApplicationPrompt::RemoveSketchConstraintsOnMove => {
                self.remove_sketch_constraints_on_move
            }
            ApplicationPrompt::SuppressComponent => self.suppress_component,
            ApplicationPrompt::UpdateCenterOfGravity => self.update_center_of_gravity,
            ApplicationPrompt::OutdatedComponent => self.outdated_component,
            ApplicationPrompt::CloseLoop => self.close_loop,
            ApplicationPrompt::RelaxSketchDimensions => self.relax_sketch_dimensions,
        }
    }

    /// Return a copy with one prompt's frequency changed.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::{ApplicationPrompt, PromptFrequency, PromptPreferences};
    /// let prompts = PromptPreferences::default()
    ///     .with(ApplicationPrompt::SaveChanges, PromptFrequency::OncePerOperation);
    /// assert_eq!(
    ///     prompts.frequency(ApplicationPrompt::SaveChanges),
    ///     PromptFrequency::OncePerOperation,
    /// );
    /// ```
    pub const fn with(mut self, prompt: ApplicationPrompt, frequency: PromptFrequency) -> Self {
        match prompt {
            ApplicationPrompt::SaveChanges => self.save_changes = frequency,
            ApplicationPrompt::ExitEnvironment => self.exit_environment = frequency,
            ApplicationPrompt::ExistingSectionView => self.existing_section_view = frequency,
            ApplicationPrompt::DuplicateSketchConstraint => {
                self.duplicate_sketch_constraint = frequency
            }
            ApplicationPrompt::OverConstrainedSketch => self.over_constrained_sketch = frequency,
            ApplicationPrompt::RemoveSketchConstraintsOnMove => {
                self.remove_sketch_constraints_on_move = frequency
            }
            ApplicationPrompt::SuppressComponent => self.suppress_component = frequency,
            ApplicationPrompt::UpdateCenterOfGravity => self.update_center_of_gravity = frequency,
            ApplicationPrompt::OutdatedComponent => self.outdated_component = frequency,
            ApplicationPrompt::CloseLoop => self.close_loop = frequency,
            ApplicationPrompt::RelaxSketchDimensions => self.relax_sketch_dimensions = frequency,
        }
        self
    }

    /// Refuse a value a persistent file must not hold (`SuppressForSession`).
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::PromptPreferences;
    /// assert!(PromptPreferences::default().validate_stored().is_ok());
    /// ```
    pub fn validate_stored(self) -> Result<(), String> {
        for prompt in ApplicationPrompt::ALL {
            let frequency = self.frequency(prompt);
            if !frequency.durable() {
                return Err(format!(
                    "stored prompt {prompt:?} has value {frequency:?}: expected a durable frequency (always_show, once_per_operation, or suppress_permanently)"
                ));
            }
        }
        Ok(())
    }

    /// Return a copy with session-only suppressions reset to `AlwaysShow` for persistence.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::{ApplicationPrompt, PromptFrequency, PromptPreferences};
    /// let prefs = PromptPreferences::default()
    ///     .with(ApplicationPrompt::SaveChanges, PromptFrequency::SuppressPermanently)
    ///     .with(ApplicationPrompt::ExitEnvironment, PromptFrequency::SuppressForSession);
    /// let persisted = prefs.for_persistence();
    /// assert_eq!(persisted.save_changes, PromptFrequency::SuppressPermanently);
    /// assert_eq!(persisted.exit_environment, PromptFrequency::AlwaysShow);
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
            suppress_component: strip_session_only(self.suppress_component),
            update_center_of_gravity: strip_session_only(self.update_center_of_gravity),
            outdated_component: strip_session_only(self.outdated_component),
            close_loop: strip_session_only(self.close_loop),
            relax_sketch_dimensions: strip_session_only(self.relax_sketch_dimensions),
        }
    }
}

const fn strip_session_only(frequency: PromptFrequency) -> PromptFrequency {
    match frequency {
        PromptFrequency::SuppressForSession => PromptFrequency::AlwaysShow,
        other => other,
    }
}
