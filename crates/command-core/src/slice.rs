// SPDX-License-Identifier: GPL-2.0-only
//! Exhaustive vertical-slice feature & command contracts (`FeatureSlice`, `CommandSlice`, `Surface<T>`).

use crate::{
    catalog::CommandDescriptor, panel::PropertyPanelSpec, router::BindableOperation,
    tool::InteractiveTool,
};

/// Explicit surface presence contract checked by `xtask archguard` (ADR-0048).
/// Every omitted surface must name an inline string literal approved in `architecture/allowed-not-applicable.toml`.
#[derive(Clone, Debug, PartialEq)]
pub enum Surface<T> {
    Provided(T),
    NotApplicable(&'static str),
}

impl<T> Surface<T> {
    /// Borrow the provided surface value, if present.
    pub fn as_option(&self) -> Option<&T> {
        match self {
            Self::Provided(value) => Some(value),
            Self::NotApplicable(_) => None,
        }
    }

    /// Consume into `Option<T>`.
    pub fn into_option(self) -> Option<T> {
        match self {
            Self::Provided(value) => Some(value),
            Self::NotApplicable(_) => None,
        }
    }

    /// Report whether this surface is provided.
    pub const fn is_provided(&self) -> bool {
        matches!(self, Self::Provided(_))
    }

    /// Return the static exemption reason when this surface is marked not applicable.
    pub const fn not_applicable_reason(&self) -> Option<&'static str> {
        match self {
            Self::Provided(_) => None,
            Self::NotApplicable(reason) => Some(reason),
        }
    }
}

/// Declarative Command Bar grammar for a vertical-slice command.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandBarGrammar {
    pub primary_word: String,
    pub aliases: Vec<String>,
    pub syntax: String,
    pub prompt_options: Vec<String>,
}

/// Canonical wire API handler registration bound to an `oblikovati_api::wire::METHOD_*` constant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WireHandlerSpec {
    pub method: &'static str,
    pub description: &'static str,
}

/// Persistence codec contract descriptor for a feature slice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CodecSpec {
    pub section: &'static str,
    pub schema_version: u32,
}

/// Evaluation contract descriptor for a feature slice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EvaluateSpec {
    pub stage: &'static str,
    pub deterministic: bool,
}

/// Compile-time exhaustive contract for every user-facing CAD feature vertical slice.
/// Zero default methods: every surface must be provided or explicitly marked `Surface::NotApplicable("...")`.
pub trait FeatureSlice {
    fn command_descriptor(&self) -> Surface<CommandDescriptor>;
    fn bindable_operations(&self) -> Surface<Vec<BindableOperation>>;
    fn command_bar_grammar(&self) -> Surface<CommandBarGrammar>;
    fn ui_panel_spec(&self) -> Surface<PropertyPanelSpec>;
    fn start_tool(&self) -> Surface<Box<dyn InteractiveTool>>;
    fn wire_handler(&self) -> Surface<WireHandlerSpec>;
    fn codec(&self) -> Surface<CodecSpec>;
    fn evaluate(&self) -> Surface<EvaluateSpec>;
}

/// Compile-time exhaustive contract for non-feature commands (navigation, history, file, UI actions).
/// Zero default methods: every command surface must be provided or explicitly marked `Surface::NotApplicable("...")`.
pub trait CommandSlice {
    fn command_descriptor(&self) -> Surface<CommandDescriptor>;
    fn bindable_operations(&self) -> Surface<Vec<BindableOperation>>;
    fn command_bar_grammar(&self) -> Surface<CommandBarGrammar>;
    fn ui_panel_spec(&self) -> Surface<PropertyPanelSpec>;
    fn start_tool(&self) -> Surface<Box<dyn InteractiveTool>>;
    fn wire_handler(&self) -> Surface<WireHandlerSpec>;
}
