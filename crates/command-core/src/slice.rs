// SPDX-License-Identifier: GPL-2.0-only
//! Exhaustive vertical-slice contracts (`CommandSlice`, `FeatureSlice: CommandSlice`, `Surface<T>`).

use crate::{
    catalog::CommandDescriptor, panel::PropertyPanelSpec, router::BindableOperation,
    tool::InteractiveTool,
};
use oblikovati_foundation::{DomainError, FeatureId};
use std::fmt;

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

/// Launch mode passed to [`CommandSlice::start_tool`] so Ribbon Create and Browser Edit share one slice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolLaunchMode {
    Create,
    Edit { target_id: FeatureId },
}

/// Declarative Command Bar grammar for a vertical-slice command.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandBarGrammar {
    pub primary_word: String,
    pub aliases: Vec<String>,
    pub syntax: String,
    pub prompt_options: Vec<String>,
}

/// Executable wire-endpoint dispatch callback accepting a serialized request payload.
pub type WireDispatchFn = fn(&str) -> Result<String, DomainError>;

/// Execution mode for a slice-owned [`WireEndpoint`].
#[derive(Clone, Copy)]
pub enum WireHandler {
    /// Pure stateless helper executable without workspace or document state.
    Stateless(WireDispatchFn),
    /// Host-stateful read query routed through the owning BC's wire service.
    HostQuery,
    /// Host-stateful mutation command routed through the owning BC's wire service.
    HostCommand,
}

/// One wire endpoint bound to a canonical `oblikovati_api::wire::METHOD_*` constant.
#[derive(Clone, Copy)]
pub struct WireEndpoint {
    pub method: &'static str,
    pub description: &'static str,
    pub handler: WireHandler,
}

impl WireEndpoint {
    /// Construct a pure stateless wire endpoint executable without active host state.
    pub const fn stateless(
        method: &'static str,
        description: &'static str,
        handler: WireDispatchFn,
    ) -> Self {
        Self {
            method,
            description,
            handler: WireHandler::Stateless(handler),
        }
    }

    /// Construct a host-stateful read-only query route backed by the BC's wire service.
    pub const fn host_query(method: &'static str, description: &'static str) -> Self {
        Self {
            method,
            description,
            handler: WireHandler::HostQuery,
        }
    }

    /// Construct a host-stateful mutation route backed by the BC's wire service.
    pub const fn host_command(method: &'static str, description: &'static str) -> Self {
        Self {
            method,
            description,
            handler: WireHandler::HostCommand,
        }
    }

    /// Report whether this endpoint can execute without active host state.
    pub const fn is_stateless(&self) -> bool {
        matches!(self.handler, WireHandler::Stateless(_))
    }

    /// Report whether this endpoint mutates host/document state.
    pub const fn is_mutating(&self) -> bool {
        matches!(self.handler, WireHandler::HostCommand)
    }

    /// Execute a stateless endpoint directly; host-stateful routes explicitly fail without a host.
    pub fn invoke(&self, request: &str) -> Result<String, DomainError> {
        match self.handler {
            WireHandler::Stateless(handler) => handler(request),
            WireHandler::HostQuery | WireHandler::HostCommand => Err(DomainError::Validation {
                subject: self.method.into(),
                expected: "active workspace/document host context".into(),
            }),
        }
    }
}

impl fmt::Debug for WireEndpoint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mode = match self.handler {
            WireHandler::Stateless(_) => "stateless",
            WireHandler::HostQuery => "host_query",
            WireHandler::HostCommand => "host_command",
        };
        f.debug_struct("WireEndpoint")
            .field("method", &self.method)
            .field("description", &self.description)
            .field("mode", &mode)
            .finish()
    }
}

/// Executable typed recipe codec contract owned by a [`FeatureSlice`].
#[derive(Clone, Copy)]
pub struct RecipeCodec<R> {
    pub section: &'static str,
    pub schema_version: u32,
    pub encode: fn(&R) -> Result<Vec<u8>, DomainError>,
    pub decode: fn(&[u8]) -> Result<R, DomainError>,
}

impl<R> RecipeCodec<R> {
    /// Encode one typed recipe into canonical bytes.
    pub fn encode_recipe(&self, recipe: &R) -> Result<Vec<u8>, DomainError> {
        (self.encode)(recipe)
    }

    /// Decode canonical bytes back into a typed recipe.
    pub fn decode_recipe(&self, bytes: &[u8]) -> Result<R, DomainError> {
        (self.decode)(bytes)
    }
}

impl<R> fmt::Debug for RecipeCodec<R> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RecipeCodec")
            .field("section", &self.section)
            .field("schema_version", &self.schema_version)
            .finish()
    }
}

/// Compile-time exhaustive contract for non-feature commands (navigation, history, file, UI actions).
/// Zero default methods: every command surface must be provided or explicitly marked `Surface::NotApplicable("...")`.
pub trait CommandSlice {
    fn command_descriptor(&self) -> Surface<CommandDescriptor>;
    fn bindable_operations(&self) -> Surface<Vec<BindableOperation>>;
    fn command_bar_grammar(&self) -> Surface<CommandBarGrammar>;
    fn ui_panel_spec(&self) -> Surface<PropertyPanelSpec>;
    fn start_tool(&self, mode: ToolLaunchMode) -> Surface<Box<dyn InteractiveTool>>;
    fn wire_handler(&self) -> Surface<Vec<WireEndpoint>>;
}

/// Compile-time exhaustive contract for every user-facing CAD feature vertical slice.
/// Inherits all 6 [`CommandSlice`] surfaces and adds executable recipe codec + evaluation.
pub trait FeatureSlice: CommandSlice {
    type Recipe: Clone;
    type EvalContext<'a>;
    type EvalOutput;

    fn codec(&self) -> Surface<RecipeCodec<Self::Recipe>>;
    fn evaluate(
        &self,
        feature_id: FeatureId,
        recipe: &Self::Recipe,
        ctx: &mut Self::EvalContext<'_>,
    ) -> Surface<Result<Self::EvalOutput, DomainError>>;
}
