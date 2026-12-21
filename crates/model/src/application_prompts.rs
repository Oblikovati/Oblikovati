// SPDX-License-Identifier: GPL-2.0-only
//! How often the application asks before it closes work; document edits and undo do not change it.

pub use oblikovati_foundation::{
    ApplicationPrompt, PromptFrequency, PromptPreferenceAccess, PromptPreferences,
};

#[cfg(test)]
mod tests;
