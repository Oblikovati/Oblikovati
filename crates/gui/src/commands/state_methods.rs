// SPDX-License-Identifier: GPL-2.0-only
//! Helper methods and validation for `GuiCommandState`.
use super::GuiCommandState;

/// The current authoring workspace.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiAuthoringContext {
    #[default]
    NoDocument,
    OtherDocument,
    Part,
    Sketch,
    Freeform,
    ShapeGenerator,
}

/// Who owns the application window frame: its minimize, maximize, and close controls and
/// the title-bar drag and double-click gestures.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiWindowChrome {
    /// A desktop window; the application draws and handles its own frame controls.
    #[default]
    Application,
    /// A browser tab; the browser owns the window, so the application draws no frame controls.
    Browser,
}

impl GuiCommandState {
    /// Whether the active Freeform editing display is smooth (true) or faceted (false).
    ///
    /// Example: `assert!(GuiCommandState::default().freeform_smooth_display());`
    pub fn freeform_smooth_display(&self) -> bool {
        !self.freeform_faceted_display
    }

    /// Find an unambiguous sketch for starting a placement from the Part workspace.
    /// For example, `state.placement_sketch_entry()` returns None for an empty Part.
    pub fn placement_sketch_entry(
        &self,
    ) -> Option<(u64, oblikovati_model::document_sketch::DocumentSketchId)> {
        if self.authoring != GuiAuthoringContext::Part
            || self.document_type != Some(oblikovati_api::types::DOCUMENT_PART)
            || self.transaction_open
        {
            return None;
        }
        let [sketch] = self.browser.as_ref()?.sketches.as_slice() else {
            return None;
        };
        sketch.inspection.as_ref().ok()?;
        Some((self.document?, sketch.id))
    }

    pub(crate) fn active_express(&self) -> bool {
        self.documents
            .iter()
            .any(|row| Some(row.id) == self.document && row.express)
    }

    /// Project all six [`crate::DeclarativePromptPreferences`] fields onto `self.prompts`.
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
    /// assert_eq!(commands.prompts.save_changes.durable(), true);
    /// ```
    pub fn apply_declarative_prompts(&mut self, prompts: crate::DeclarativePromptPreferences) {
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

    /// Populate a default drawing-document entry for `doc_id` when not already present.
    pub(crate) fn ensure_drawing_document(&mut self, doc_id: u64) {
        if let std::collections::btree_map::Entry::Vacant(slot) =
            self.drawing_documents.entry(doc_id)
        {
            slot.insert(oblikovati_model::drawing::DrawingDocument::default());
        }
    }

    /// Set the uniform UI font and icon scale factor when valid; ignores out-of-range values.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::GuiCommandState;
    /// let mut commands = GuiCommandState::default();
    /// commands.set_ui_scale_factor(1.25);
    /// assert!(commands.ui_scale.is_some());
    /// ```
    pub fn set_ui_scale_factor(&mut self, factor: f32) {
        if let Ok(options) = oblikovati_model::ui_scale::UiScaleOptions::new(factor, factor) {
            self.ui_scale = Some(options);
        } else {
            self.ui_scale = None;
        }
    }

    pub(crate) fn validate(&self) -> Result<(), String> {
        crate::history_browser::validate_histories(&self.histories)?;
        crate::dimensions::validate_dimension_draft(self)?;
        crate::dimension_labels::validate_dimension_labels(&self.dimension_labels)?;
        crate::document_tabs::validate_documents(&self.documents)?;
        for (id, name) in &self.document_model_states {
            if name.contains('\0') || !self.documents.iter().any(|document| document.id == *id) {
                return Err(format!(
                    "document model state {id}={name:?}: expected an open document and text without NUL"
                ));
            }
        }
        if self.browser.is_some() && self.document.is_none() {
            return Err("GUI browser document None: expected an active document identity".into());
        }
        if let Some(browser) = &self.browser {
            browser.validate()?;
        }
        let named = [&self.undo_label, &self.redo_label].into_iter().flatten();
        for label in named.chain(&self.undo_labels) {
            if label.contains('\0') {
                return Err(format!(
                    "GUI history label {label:?}: expected text without NUL"
                ));
            }
        }
        for parameter in &self.parameters {
            validate_parameter_row(parameter)?;
        }
        Ok(())
    }
}

fn validate_parameter_row(parameter: &oblikovati_api::wire::ParameterInfo) -> Result<(), String> {
    for value in [
        &parameter.name,
        &parameter.kind,
        &parameter.expression,
        &parameter.value,
        &parameter.health,
    ] {
        if value.contains('\0') {
            return Err(format!(
                "GUI parameter value {value:?}: expected text without NUL"
            ));
        }
    }
    Ok(())
}

impl crate::GuiShellAction {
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
    ) -> Option<(
        crate::DeclarativePromptKind,
        crate::DeclarativePromptFrequency,
    )> {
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
        prompt: crate::DeclarativePromptKind,
        frequency: crate::DeclarativePromptFrequency,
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

const fn from_legacy_prompt_kind(
    prompt: oblikovati_model::application_prompts::ApplicationPrompt,
) -> crate::DeclarativePromptKind {
    use crate::DeclarativePromptKind as DK;
    use oblikovati_model::application_prompts::ApplicationPrompt as AP;
    match prompt {
        AP::SaveChanges => DK::SaveChanges,
        AP::ExitEnvironment => DK::ExitEnvironment,
        AP::ExistingSectionView => DK::ExistingSectionView,
        AP::DuplicateSketchConstraint => DK::DuplicateSketchConstraint,
        AP::OverConstrainedSketch => DK::OverConstrainedSketch,
        AP::RemoveSketchConstraintsOnMove => DK::RemoveSketchConstraintsOnMove,
    }
}

const fn to_legacy_prompt_kind(
    prompt: crate::DeclarativePromptKind,
) -> oblikovati_model::application_prompts::ApplicationPrompt {
    use crate::DeclarativePromptKind as DK;
    use oblikovati_model::application_prompts::ApplicationPrompt as AP;
    match prompt {
        DK::SaveChanges => AP::SaveChanges,
        DK::ExitEnvironment => AP::ExitEnvironment,
        DK::ExistingSectionView => AP::ExistingSectionView,
        DK::DuplicateSketchConstraint => AP::DuplicateSketchConstraint,
        DK::OverConstrainedSketch => AP::OverConstrainedSketch,
        DK::RemoveSketchConstraintsOnMove => AP::RemoveSketchConstraintsOnMove,
    }
}

const fn from_legacy_prompt_frequency(
    frequency: oblikovati_model::application_prompts::PromptFrequency,
) -> crate::DeclarativePromptFrequency {
    use crate::DeclarativePromptFrequency as DF;
    use oblikovati_model::application_prompts::PromptFrequency as PF;
    match frequency {
        PF::AlwaysShow => DF::AlwaysShow,
        PF::OncePerOperation => DF::OncePerOperation,
        PF::SuppressForSession => DF::SuppressForSession,
        PF::SuppressPermanently => DF::SuppressPermanently,
    }
}

const fn to_legacy_prompt_frequency(
    frequency: crate::DeclarativePromptFrequency,
) -> oblikovati_model::application_prompts::PromptFrequency {
    use crate::DeclarativePromptFrequency as DF;
    use oblikovati_model::application_prompts::PromptFrequency as PF;
    match frequency {
        DF::AlwaysShow => PF::AlwaysShow,
        DF::OncePerOperation => PF::OncePerOperation,
        DF::SuppressForSession => PF::SuppressForSession,
        DF::SuppressPermanently => PF::SuppressPermanently,
    }
}
