// SPDX-License-Identifier: GPL-2.0-only
//! How often the application asks before it closes work; document edits and undo do not change it.

pub use oblikovati_foundation::{ApplicationPrompt, PromptFrequency, PromptPreferences};

/// An injected preference owner publishes values only after successful storage.
pub trait PromptPreferenceAccess {
    /// Read stored frequencies; example: `store.prompt_preferences().save_changes`.
    fn prompt_preferences(&self) -> PromptPreferences;
    /// Save an edit independently of document history; example: `store.set_prompt_preferences(prompts)?`.
    fn set_prompt_preferences(&mut self, prompts: PromptPreferences) -> Result<(), String>;
}

#[cfg(test)]
mod tests;
