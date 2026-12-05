// SPDX-License-Identifier: GPL-2.0-only
//! Compile-time exhaustive `FeatureSlice` / `CommandSlice` traits and `Surface<T>` (ADR-0048).

use crate::{
    catalog::CommandDescriptor,
    keyboard::BindableOperation,
    panel::{InteractiveTool, PropertyPanelSpec},
};
use serde::{Deserialize, Serialize};

/// Explicit surface declaration with zero silent defaults.
/// Any `NotApplicable(reason)` literal MUST be registered in `architecture/allowed-not-applicable.toml`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Surface<T> {
    Provided(T),
    NotApplicable(&'static str),
}

impl<T> Surface<T> {
    pub fn provided(self) -> Option<T> {
        match self {
            Self::Provided(value) => Some(value),
            Self::NotApplicable(_) => None,
        }
    }

    pub fn is_provided(&self) -> bool {
        matches!(self, Self::Provided(_))
    }
}

/// Command Bar REPL grammar metadata declared by a vertical slice.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CommandGrammar {
    pub command_word: String,
    pub aliases: Vec<String>,
    pub syntax: String,
    pub options: Vec<String>,
    pub prompts: Vec<String>,
}

impl CommandGrammar {
    pub fn new(
        command_word: impl Into<String>,
        aliases: &[&str],
        syntax: impl Into<String>,
        prompts: &[&str],
    ) -> Self {
        Self {
            command_word: command_word.into(),
            aliases: aliases.iter().map(|s| (*s).to_owned()).collect(),
            syntax: syntax.into(),
            options: Vec::new(),
            prompts: prompts.iter().map(|s| (*s).to_owned()).collect(),
        }
    }

    pub fn with_options(mut self, options: &[&str]) -> Self {
        self.options = options.iter().map(|s| (*s).to_owned()).collect();
        self
    }
}

/// Wire method specification declared by a vertical slice for `features.list` and host routing.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct WireMethodSpec {
    pub method: String,
    pub summary: String,
    pub args_schema_json: String,
}

/// Compile-time exhaustive vertical contract for non-feature commands (zero default methods).
pub trait CommandSlice {
    fn command_descriptor(&self) -> CommandDescriptor;
    fn bindable_operations(&self) -> Surface<Vec<BindableOperation>>;
    fn command_bar_grammar(&self) -> Surface<CommandGrammar>;
    fn ui_panel_spec(&self) -> Surface<PropertyPanelSpec>;
    fn start_tool(&self) -> Surface<Box<dyn InteractiveTool>>;
    fn wire_handler(&self) -> Surface<WireMethodSpec>;
}

/// Compile-time exhaustive vertical contract for parametric features and sketch tools
/// (zero default methods).
pub trait FeatureSlice: CommandSlice {
    fn feature_kind_name(&self) -> &'static str;
    fn recipe_section_key(&self) -> &'static str;
    fn supports_browser_edit(&self) -> bool;
}
