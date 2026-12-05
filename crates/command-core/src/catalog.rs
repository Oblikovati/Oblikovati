// SPDX-License-Identifier: GPL-2.0-only
//! Unified `CommandCatalog` serving Ribbon, `ui.search`, `commands.*`, Marking Menus, and QAT.

use crate::{
    keyboard::KeyboardRouter,
    slice::{CommandGrammar, CommandSlice, FeatureSlice, Surface, WireMethodSpec},
};
use oblikovati_api::{
    types::{ButtonStyle, CommandPlacement, ControlKind, Environment, RibbonKey},
    wire::{
        CommandInfo, CreateCommandArgs, ExecuteCommandArgs, ListCommandsResult, SearchCommandsArgs,
        SearchCommandsResult, SetCommandStateArgs,
    },
};
use oblikovati_foundation::DomainError;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Single-source command metadata powering Ribbon, Global Search, Command Bar, Marking Menus, and QAT.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CommandDescriptor {
    pub id: String,
    pub display_name: String,
    pub ribbon: RibbonKey,
    pub tab: String,
    pub extra_tabs: Vec<String>,
    pub panel: String,
    pub category: String,
    pub control_kind: ControlKind,
    pub button_style: ButtonStyle,
    pub placement: CommandPlacement,
    pub icon: String,
    pub icon_svg: String,
    pub icon_small_svg: String,
    pub tooltip_title: String,
    pub tooltip_expanded: String,
    pub environment: Environment,
    pub alias: String,
    pub keywords: Vec<String>,
    pub enabled: bool,
    pub active: bool,
}

impl CommandDescriptor {
    pub fn new(id: impl Into<String>, display_name: impl Into<String>) -> Self {
        let id = id.into();
        let display_name = display_name.into();
        Self {
            tooltip_title: display_name.clone(),
            id,
            display_name,
            ribbon: RibbonKey::default(),
            tab: String::new(),
            extra_tabs: Vec::new(),
            panel: String::new(),
            category: String::new(),
            control_kind: ControlKind::default(),
            button_style: ButtonStyle::default(),
            placement: CommandPlacement::default(),
            icon: String::new(),
            icon_svg: String::new(),
            icon_small_svg: String::new(),
            tooltip_expanded: String::new(),
            environment: Environment::default(),
            alias: String::new(),
            keywords: Vec::new(),
            enabled: true,
            active: false,
        }
    }

    pub fn to_wire_info(&self) -> CommandInfo {
        CommandInfo {
            id: self.id.clone(),
            display_name: self.display_name.clone(),
            ribbon: self.ribbon.clone(),
            tab: self.tab.clone(),
            category: if self.category.is_empty() {
                self.panel.clone()
            } else {
                self.category.clone()
            },
            environment: self.environment,
            alias: self.alias.clone(),
            tooltip: self.tooltip_title.clone(),
            tooltip_title: self.tooltip_title.clone(),
            tooltip_expanded: self.tooltip_expanded.clone(),
            icon: self.icon.clone(),
            icon_svg: self.icon_svg.clone(),
            icon_small_svg: self.icon_small_svg.clone(),
            button_style: self.button_style,
            placement: self.placement,
            ribbons: None,
            environment_id: String::new(),
            enabled: self.enabled,
        }
    }
}

/// Execution record emitted when `commands.execute` invokes an enabled command.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CommandExecution {
    pub command_id: String,
    pub display_name: String,
    pub grammar: Option<CommandGrammar>,
    pub wire: Option<WireMethodSpec>,
}

/// Unified command, grammar, wire-spec, and shortcut registry.
#[derive(Clone, Debug, Default)]
pub struct CommandCatalog {
    descriptors: BTreeMap<String, CommandDescriptor>,
    grammars: BTreeMap<String, CommandGrammar>,
    wire_specs: BTreeMap<String, WireMethodSpec>,
    feature_kinds: BTreeMap<String, &'static str>,
    keyboard: KeyboardRouter,
}

impl CommandCatalog {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn keyboard(&self) -> &KeyboardRouter {
        &self.keyboard
    }

    pub fn keyboard_mut(&mut self) -> &mut KeyboardRouter {
        &mut self.keyboard
    }

    pub fn register_descriptor(
        &mut self,
        descriptor: CommandDescriptor,
    ) -> Result<(), DomainError> {
        validate_command_id(&descriptor.id)?;
        if self.descriptors.contains_key(&descriptor.id) {
            return Err(DomainError::Duplicate {
                kind: "CommandId",
                key: descriptor.id,
            });
        }
        self.descriptors.insert(descriptor.id.clone(), descriptor);
        Ok(())
    }

    /// Register a `CommandSlice` across catalog metadata, keyboard operations, REPL grammar, and wire map.
    pub fn register_slice<S: CommandSlice>(&mut self, slice: &S) -> Result<(), DomainError> {
        let descriptor = slice.command_descriptor();
        let id = descriptor.id.clone();
        self.register_descriptor(descriptor)?;
        if let Surface::Provided(ops) = slice.bindable_operations() {
            for op in ops {
                self.keyboard.register_operation(op)?;
            }
        }
        if let Surface::Provided(grammar) = slice.command_bar_grammar() {
            self.grammars.insert(id.clone(), grammar);
        }
        if let Surface::Provided(wire) = slice.wire_handler() {
            self.wire_specs.insert(id, wire);
        }
        Ok(())
    }

    /// Register a `FeatureSlice`, recording its canonical feature kind name alongside slice surfaces.
    pub fn register_feature_slice<S: FeatureSlice>(
        &mut self,
        slice: &S,
    ) -> Result<(), DomainError> {
        let id = slice.command_descriptor().id.clone();
        self.register_slice(slice)?;
        self.feature_kinds.insert(id, slice.feature_kind_name());
        Ok(())
    }

    pub fn get(&self, id: &str) -> Option<&CommandDescriptor> {
        self.descriptors.get(id)
    }

    pub fn grammar(&self, id: &str) -> Option<&CommandGrammar> {
        self.grammars.get(id)
    }

    pub fn wire_spec(&self, id: &str) -> Option<&WireMethodSpec> {
        self.wire_specs.get(id)
    }

    pub fn all(&self) -> impl Iterator<Item = &CommandDescriptor> {
        self.descriptors.values()
    }

    /// Resolve a command by canonical ID, Command Bar word, or alias (case-insensitive).
    pub fn resolve_word_or_alias(&self, token: &str) -> Option<&CommandDescriptor> {
        let needle = token.trim().to_ascii_lowercase();
        if needle.is_empty() {
            return None;
        }
        if let Some(exact) = self
            .descriptors
            .values()
            .find(|d| d.id.eq_ignore_ascii_case(&needle))
        {
            return Some(exact);
        }
        if let Some((id, _)) = self.grammars.iter().find(|(_, g)| {
            g.command_word.eq_ignore_ascii_case(&needle)
                || g.aliases.iter().any(|a| a.eq_ignore_ascii_case(&needle))
        }) {
            return self.descriptors.get(id);
        }
        self.descriptors
            .values()
            .find(|d| !d.alias.is_empty() && d.alias.eq_ignore_ascii_case(&needle))
    }

    /// Ranked search backing `METHOD_UI_SEARCH` (`ui.search`), Global Search Bar, and Customize dialogs.
    pub fn search(&self, query: &str) -> Vec<&CommandDescriptor> {
        let needle = query.trim().to_ascii_lowercase();
        if needle.is_empty() {
            return self.descriptors.values().collect();
        }
        let mut scored: Vec<(u8, &CommandDescriptor)> = self
            .descriptors
            .values()
            .filter_map(|desc| {
                let rank = match_rank(desc, self.grammars.get(&desc.id), &needle)?;
                Some((rank, desc))
            })
            .collect();
        scored.sort_by(|(ra, a), (rb, b)| ra.cmp(rb).then_with(|| a.id.cmp(&b.id)));
        scored.into_iter().map(|(_, desc)| desc).collect()
    }

    pub fn handle_ui_search(&self, args: &SearchCommandsArgs) -> SearchCommandsResult {
        let commands = self
            .search(&args.query)
            .into_iter()
            .map(CommandDescriptor::to_wire_info)
            .collect();
        SearchCommandsResult {
            commands: Some(commands),
        }
    }

    pub fn handle_commands_list(&self) -> ListCommandsResult {
        let commands = self
            .descriptors
            .values()
            .map(CommandDescriptor::to_wire_info)
            .collect();
        ListCommandsResult {
            commands: Some(commands),
        }
    }

    pub fn handle_commands_execute(
        &self,
        args: &ExecuteCommandArgs,
    ) -> Result<CommandExecution, DomainError> {
        let desc = self
            .descriptors
            .get(&args.id)
            .ok_or_else(|| DomainError::NotFound {
                kind: "CommandId",
                key: args.id.clone(),
            })?;
        if !desc.enabled {
            return Err(DomainError::InvariantViolation {
                subject: "commands.execute",
                detail: format!("command {:?} is currently disabled", desc.id),
            });
        }
        Ok(CommandExecution {
            command_id: desc.id.clone(),
            display_name: desc.display_name.clone(),
            grammar: self.grammars.get(&desc.id).cloned(),
            wire: self.wire_specs.get(&desc.id).cloned(),
        })
    }

    pub fn handle_commands_create(
        &mut self,
        args: &CreateCommandArgs,
    ) -> Result<CommandInfo, DomainError> {
        let mut desc = CommandDescriptor::new(args.id.clone(), args.display_name.clone());
        desc.ribbon = args.ribbon.clone();
        desc.tab = args.tab.clone();
        desc.category = args.category.clone();
        desc.panel = args.category.clone();
        desc.environment = args.environment;
        desc.alias = args.alias.clone();
        desc.tooltip_title = if args.tooltip_title.is_empty() {
            args.tooltip.clone()
        } else {
            args.tooltip_title.clone()
        };
        desc.tooltip_expanded = args.tooltip_expanded.clone();
        desc.icon = args.icon.clone();
        desc.icon_svg = args.icon_svg.clone();
        desc.icon_small_svg = args.icon_small_svg.clone();
        desc.button_style = args.button_style;
        desc.control_kind = args.kind;
        desc.placement = args.placement;
        let info = desc.to_wire_info();
        self.register_descriptor(desc)?;
        Ok(info)
    }

    pub fn handle_commands_set_state(
        &mut self,
        args: &SetCommandStateArgs,
    ) -> Result<(), DomainError> {
        let desc = self
            .descriptors
            .get_mut(&args.id)
            .ok_or_else(|| DomainError::NotFound {
                kind: "CommandId",
                key: args.id.clone(),
            })?;
        desc.active = args.active;
        if let Some(enabled) = &args.enabled {
            desc.enabled = **enabled;
        }
        if !args.display_name.is_empty() {
            desc.display_name = args.display_name.clone();
        }
        Ok(())
    }
}

fn validate_command_id(id: &str) -> Result<(), DomainError> {
    let trimmed = id.trim();
    if trimmed.is_empty() || trimmed.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err(DomainError::invalid_id(
            "CommandId",
            id,
            "a non-empty dotted identifier without whitespace",
        ));
    }
    Ok(())
}

fn match_rank(
    desc: &CommandDescriptor,
    grammar: Option<&CommandGrammar>,
    needle: &str,
) -> Option<u8> {
    if desc.id.eq_ignore_ascii_case(needle) || desc.alias.eq_ignore_ascii_case(needle) {
        return Some(0);
    }
    if let Some(g) = grammar
        && (g.command_word.eq_ignore_ascii_case(needle)
            || g.aliases.iter().any(|a| a.eq_ignore_ascii_case(needle)))
    {
        return Some(0);
    }
    if desc.display_name.to_ascii_lowercase().starts_with(needle)
        || desc.id.to_ascii_lowercase().starts_with(needle)
    {
        return Some(1);
    }
    if desc.display_name.to_ascii_lowercase().contains(needle)
        || desc.id.to_ascii_lowercase().contains(needle)
        || desc
            .keywords
            .iter()
            .any(|k| k.to_ascii_lowercase().contains(needle))
        || desc.panel.to_ascii_lowercase().contains(needle)
        || desc.tab.to_ascii_lowercase().contains(needle)
    {
        return Some(2);
    }
    None
}
