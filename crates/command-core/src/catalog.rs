// SPDX-License-Identifier: GPL-2.0-only
//! Unified `CommandDescriptor`, declarative `CommandAvailability` predicates, and `CommandCatalog`
//! serving `METHOD_UI_SEARCH`, `METHOD_COMMANDS_*`, Keyboard Customize, and Marking Menu search.

mod defaults;

use crate::slice::CommandSlice;
use defaults::{canonical_default_descriptors, descriptor_from_create_args};
use oblikovati_api::{
    types::{
        BASE_ENVIRONMENT, BUTTON_CONTROL, ButtonStyle, CommandPlacement, ControlKind, Environment,
        PART_RIBBON, PLACEMENT_RIBBON, RibbonKey, SMALL_ICON_BUTTON,
    },
    wire::{
        CommandInfo, CreateCommandArgs, ExecuteCommandArgs, ListCommandsResult,
        METHOD_COMMANDS_CREATE, METHOD_COMMANDS_EXECUTE, METHOD_COMMANDS_LIST,
        METHOD_COMMANDS_SET_STATE, METHOD_UI_SEARCH, SearchCommandsArgs, SearchCommandsResult,
        SetCommandStateArgs,
    },
};
use oblikovati_foundation::DocumentKind;
use std::{collections::BTreeMap, error::Error, fmt};

/// Maximum accepted size in bytes for add-in inline SVG markup (Oblikovati#671).
pub const MAX_INLINE_SVG_BYTES: usize = 64 * 1024;

/// Canonical wire methods served directly by [`CommandCatalog`].
pub const CATALOG_WIRE_METHODS: &[&str] = &[
    METHOD_UI_SEARCH,
    METHOD_COMMANDS_LIST,
    METHOD_COMMANDS_EXECUTE,
    METHOD_COMMANDS_CREATE,
    METHOD_COMMANDS_SET_STATE,
];

/// Declarative enablement predicate evaluated against live [`CatalogState`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CommandAvailability {
    #[default]
    Always,
    RequiresActiveDocument,
    RequiresPartDocument,
    RequiresEnvironment(Environment),
    RequiresSelection,
}

impl CommandAvailability {
    /// Evaluate whether this availability rule is satisfied by `state`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::{CatalogState, CommandAvailability};
    /// assert!(CommandAvailability::RequiresPartDocument.is_satisfied(&CatalogState::default()));
    /// ```
    pub const fn is_satisfied(self, state: &CatalogState) -> bool {
        match self {
            Self::Always => true,
            Self::RequiresActiveDocument => state.has_active_document,
            Self::RequiresPartDocument => {
                state.has_active_document
                    && matches!(state.active_document_kind, Some(DocumentKind::Part))
            }
            Self::RequiresEnvironment(env) => {
                state.has_active_document && state.active_environment.0 == env.0
            }
            Self::RequiresSelection => state.has_active_document && state.has_selection,
        }
    }
}

/// Lightweight live workspace state evaluated by [`CommandAvailability`] predicates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CatalogState {
    pub has_active_document: bool,
    pub active_document_kind: Option<DocumentKind>,
    pub active_environment: Environment,
    pub has_selection: bool,
}

impl Default for CatalogState {
    fn default() -> Self {
        Self {
            has_active_document: true,
            active_document_kind: Some(DocumentKind::Part),
            active_environment: BASE_ENVIRONMENT,
            has_selection: false,
        }
    }
}

/// Structured error returned by [`CommandCatalog`] mutations and executions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CommandError {
    InvalidId { id: String, expected: &'static str },
    EmptyDisplayName { id: String },
    DuplicateId { id: String },
    UnknownCommand { id: String },
    DisabledCommand { id: String },
    OversizedSvg { id: String, bytes: usize },
}

impl fmt::Display for CommandError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidId { id, expected } => write!(f, "command id {id:?}: expected {expected}"),
            Self::EmptyDisplayName { id } => write!(f, "command {id:?}: expected non-empty name"),
            Self::DuplicateId { id } => write!(f, "command {id:?}: already registered"),
            Self::UnknownCommand { id } => write!(f, "command {id:?}: not found in catalog"),
            Self::DisabledCommand { id } => write!(f, "command {id:?}: currently disabled"),
            Self::OversizedSvg { id, bytes } => write!(
                f,
                "command {id:?} SVG ({bytes} B): exceeds {MAX_INLINE_SVG_BYTES} B"
            ),
        }
    }
}

impl Error for CommandError {}

/// Single-source-of-truth command metadata owned by [`CommandCatalog`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CommandDescriptor {
    pub id: String,
    pub display_name: String,
    pub ribbon: RibbonKey,
    pub ribbons: Vec<RibbonKey>,
    pub tab: String,
    pub extra_tabs: Vec<String>,
    pub category: String,
    pub kind: ControlKind,
    pub button_style: ButtonStyle,
    pub placement: CommandPlacement,
    pub icon: String,
    pub icon_svg: String,
    pub icon_small_svg: String,
    pub tooltip: String,
    pub tooltip_title: String,
    pub tooltip_expanded: String,
    pub environment: Environment,
    pub environment_id: String,
    pub alias: String,
    pub keywords: Vec<String>,
    pub items: Vec<String>,
    pub availability: CommandAvailability,
    pub enabled: bool,
    pub active: bool,
    pub is_addin: bool,
}

impl CommandDescriptor {
    /// Construct a canonical built-in command descriptor with sensible defaults.
    pub fn builtin(id: impl Into<String>, display_name: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            display_name: display_name.into(),
            ribbon: PART_RIBBON,
            kind: BUTTON_CONTROL,
            button_style: SMALL_ICON_BUTTON,
            placement: PLACEMENT_RIBBON,
            environment: BASE_ENVIRONMENT,
            availability: CommandAvailability::Always,
            enabled: true,
            ..Self::default()
        }
    }

    /// Evaluate combined manual `enabled` flag and declarative [`CommandAvailability`] predicate.
    pub const fn is_enabled_for(&self, state: &CatalogState) -> bool {
        self.enabled && self.availability.is_satisfied(state)
    }

    /// Project this descriptor to canonical `oblikovati_api::wire::CommandInfo` using live state.
    pub fn to_wire_info_for(&self, state: &CatalogState) -> CommandInfo {
        let mut info = CommandInfo {
            id: self.id.clone(),
            display_name: self.display_name.clone(),
            ribbon: self.ribbon.clone(),
            tab: self.tab.clone(),
            category: self.category.clone(),
            environment: self.environment,
            alias: self.alias.clone(),
            button_style: self.button_style,
            placement: self.placement,
            ribbons: (!self.ribbons.is_empty()).then(|| self.ribbons.clone()),
            environment_id: self.environment_id.clone(),
            enabled: self.is_enabled_for(state),
            ..CommandInfo::default()
        };
        copy_visual_info(self, &mut info);
        info
    }

    /// Project this descriptor using default catalog state.
    pub fn to_wire_info(&self) -> CommandInfo {
        self.to_wire_info_for(&CatalogState::default())
    }
}

fn copy_visual_info(desc: &CommandDescriptor, info: &mut CommandInfo) {
    info.tooltip = desc.tooltip.clone();
    info.tooltip_title = desc.tooltip_title.clone();
    info.tooltip_expanded = desc.tooltip_expanded.clone();
    info.icon = desc.icon.clone();
    info.icon_svg = desc.icon_svg.clone();
    info.icon_small_svg = desc.icon_small_svg.clone();
}

/// Execution receipt emitted by [`CommandCatalog::execute`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandExecution {
    pub command_id: String,
    pub display_name: String,
    pub is_addin: bool,
}

/// Validate canonical dotted command IDs (`PascalCase.Dotted`, e.g. `"Sketch.Line"`).
pub fn validate_command_id(id: &str) -> Result<(), CommandError> {
    let valid = !id.is_empty() && id.contains('.') && id.split('.').all(valid_id_segment);
    if !valid {
        return Err(CommandError::InvalidId {
            id: id.to_owned(),
            expected: "non-empty dotted segments (e.g. \"Sketch.Line\")",
        });
    }
    Ok(())
}

fn valid_id_segment(segment: &str) -> bool {
    let mut chars = segment.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    first.is_ascii_alphanumeric() && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// Single authoritative index of built-in (`CommandVocabulary`) and add-in commands.
#[derive(Clone, Debug, Default)]
pub struct CommandCatalog {
    order: Vec<String>,
    entries: BTreeMap<String, CommandDescriptor>,
    state: CatalogState,
}

impl CommandCatalog {
    /// Construct an empty command catalog.
    pub fn new() -> Self {
        Self::default()
    }

    /// Construct a catalog seeded directly from [`crate::CommandVocabulary`].
    pub fn with_canonical_defaults() -> Self {
        let mut catalog = Self::new();
        catalog.seed_missing_defaults();
        catalog
    }

    /// Seed any [`crate::CommandVocabulary`] default descriptor whose ID is not yet registered.
    ///
    /// Vertical slices registered beforehand keep their domain-owned descriptors; vocabulary
    /// commands without a dedicated slice become discoverable and executable in the live catalog.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::CommandCatalog;
    /// let mut catalog = CommandCatalog::new();
    /// catalog.seed_missing_defaults();
    /// assert!(catalog.get("View.ZoomAll").is_some());
    /// ```
    pub fn seed_missing_defaults(&mut self) {
        for desc in canonical_default_descriptors() {
            if !self.entries.contains_key(&desc.id) {
                self.register(desc)
                    .expect("CommandVocabulary entries are unique and valid");
            }
        }
    }

    /// Return the current catalog enablement state.
    pub fn catalog_state(&self) -> CatalogState {
        self.state
    }

    /// Update the current catalog enablement state.
    pub fn set_catalog_state(&mut self, state: CatalogState) {
        self.state = state;
    }

    /// Register one command descriptor; rejects malformed or duplicate IDs and oversized SVGs.
    pub fn register(&mut self, descriptor: CommandDescriptor) -> Result<(), CommandError> {
        validate_descriptor(&descriptor)?;
        if self.entries.contains_key(&descriptor.id) {
            return Err(CommandError::DuplicateId { id: descriptor.id });
        }
        self.order.push(descriptor.id.clone());
        self.entries.insert(descriptor.id.clone(), descriptor);
        Ok(())
    }

    /// Register any [`CommandSlice`] (including [`crate::FeatureSlice`]) command descriptor.
    pub fn register_slice(&mut self, slice: &dyn CommandSlice) -> Result<(), CommandError> {
        if let Some(desc) = slice.command_descriptor().into_option() {
            self.register(desc)?;
        }
        Ok(())
    }

    /// Look up one command descriptor by exact ID.
    pub fn get(&self, id: &str) -> Option<&CommandDescriptor> {
        self.entries.get(id)
    }

    /// Return all registered command descriptors in deterministic registration order.
    pub fn descriptors(&self) -> Vec<&CommandDescriptor> {
        self.order
            .iter()
            .filter_map(|id| self.entries.get(id))
            .collect()
    }

    /// Resolve a command by exact ID, alias, display name, or vocabulary keyword (case-insensitive).
    pub fn resolve_id_or_alias(&self, input: &str) -> Option<&CommandDescriptor> {
        let trimmed = input.trim();
        if trimmed.is_empty() {
            return None;
        }
        if let Some(exact) = self.entries.get(trimmed) {
            return Some(exact);
        }
        self.order
            .iter()
            .filter_map(|id| self.entries.get(id))
            .find(|d| matches_command_token(d, trimmed))
    }

    /// Serve `METHOD_COMMANDS_LIST` in deterministic registration order.
    pub fn list(&self) -> ListCommandsResult {
        let commands = self
            .order
            .iter()
            .filter_map(|id| {
                self.entries
                    .get(id)
                    .map(|d| d.to_wire_info_for(&self.state))
            })
            .collect();
        ListCommandsResult {
            commands: Some(commands),
        }
    }

    /// Serve `METHOD_UI_SEARCH` with deterministic relevance ranking across ID, name, alias, and keywords.
    pub fn search(&self, args: &SearchCommandsArgs) -> SearchCommandsResult {
        let query = args.query.trim().to_ascii_lowercase();
        let mut ranked: Vec<(u8, usize, &CommandDescriptor)> = self
            .order
            .iter()
            .enumerate()
            .filter_map(|(idx, id)| {
                let desc = self.entries.get(id)?;
                match_rank(desc, &query).map(|rank| (rank, idx, desc))
            })
            .collect();
        ranked.sort_by_key(|&(rank, idx, _)| (rank, idx));
        let commands = ranked
            .into_iter()
            .map(|(_, _, d)| d.to_wire_info_for(&self.state))
            .collect();
        SearchCommandsResult {
            commands: Some(commands),
        }
    }

    /// Search commands scoped for Marking Menu customization in one [`Environment`].
    pub fn search_for_marking_menu(&self, env: Environment, query: &str) -> Vec<CommandInfo> {
        let q = query.trim().to_ascii_lowercase();
        self.order
            .iter()
            .filter_map(|id| self.entries.get(id))
            .filter(|d| d.environment == env || d.environment == BASE_ENVIRONMENT)
            .filter(|d| match_rank(d, &q).is_some())
            .map(|d| d.to_wire_info_for(&self.state))
            .collect()
    }

    /// Serve `METHOD_COMMANDS_CREATE` for add-in commands.
    pub fn create_addin_command(
        &mut self,
        args: &CreateCommandArgs,
    ) -> Result<CommandInfo, CommandError> {
        let desc = descriptor_from_create_args(args);
        let info = desc.to_wire_info_for(&self.state);
        self.register(desc)?;
        Ok(info)
    }

    /// Serve `METHOD_COMMANDS_SET_STATE` to update live enabled/active/display_name state.
    pub fn set_state(&mut self, args: &SetCommandStateArgs) -> Result<CommandInfo, CommandError> {
        let Some(entry) = self.entries.get_mut(&args.id) else {
            return Err(CommandError::UnknownCommand {
                id: args.id.clone(),
            });
        };
        entry.active = args.active;
        if let Some(enabled) = args.enabled.as_deref() {
            entry.enabled = *enabled;
        }
        if !args.display_name.trim().is_empty() {
            entry.display_name = args.display_name.clone();
        }
        Ok(entry.to_wire_info_for(&self.state))
    }

    /// Serve `METHOD_COMMANDS_EXECUTE` enforcing both manual `enabled` and declarative availability.
    pub fn execute(&self, args: &ExecuteCommandArgs) -> Result<CommandExecution, CommandError> {
        let Some(entry) = self.entries.get(&args.id) else {
            return Err(CommandError::UnknownCommand {
                id: args.id.clone(),
            });
        };
        if !entry.is_enabled_for(&self.state) {
            return Err(CommandError::DisabledCommand {
                id: args.id.clone(),
            });
        }
        Ok(CommandExecution {
            command_id: entry.id.clone(),
            display_name: entry.display_name.clone(),
            is_addin: entry.is_addin,
        })
    }
}

fn matches_command_token(desc: &CommandDescriptor, token: &str) -> bool {
    desc.id.eq_ignore_ascii_case(token)
        || (!desc.alias.is_empty() && desc.alias.eq_ignore_ascii_case(token))
        || desc.display_name.eq_ignore_ascii_case(token)
        || desc
            .keywords
            .iter()
            .any(|kw| kw.eq_ignore_ascii_case(token))
}

fn validate_descriptor(desc: &CommandDescriptor) -> Result<(), CommandError> {
    validate_command_id(&desc.id)?;
    if desc.display_name.trim().is_empty() {
        return Err(CommandError::EmptyDisplayName {
            id: desc.id.clone(),
        });
    }
    for svg in [&desc.icon_svg, &desc.icon_small_svg] {
        if svg.len() > MAX_INLINE_SVG_BYTES {
            return Err(CommandError::OversizedSvg {
                id: desc.id.clone(),
                bytes: svg.len(),
            });
        }
    }
    Ok(())
}

fn match_rank(desc: &CommandDescriptor, query: &str) -> Option<u8> {
    if query.is_empty() {
        return Some(3);
    }
    let id = desc.id.to_ascii_lowercase();
    let name = desc.display_name.to_ascii_lowercase();
    let alias = desc.alias.to_ascii_lowercase();
    if id == query || alias == query || name == query {
        return Some(0);
    }
    if name.starts_with(query) || id.starts_with(query) || alias.starts_with(query) {
        return Some(1);
    }
    (name.contains(query)
        || id.contains(query)
        || alias.contains(query)
        || has_each_word(&name, query)
        || matches_meta(desc, query))
    .then_some(2)
}

/// "X Parallel" also finds "XY Parallel" and "XZ Parallel", but not "Y Parallel".
fn has_each_word(name: &str, query: &str) -> bool {
    query.split_whitespace().all(|word| name.contains(word))
}

fn matches_meta(desc: &CommandDescriptor, query: &str) -> bool {
    desc.category.to_ascii_lowercase().contains(query)
        || desc.tab.to_ascii_lowercase().contains(query)
        || desc
            .keywords
            .iter()
            .any(|kw| kw.to_ascii_lowercase().contains(query))
}
