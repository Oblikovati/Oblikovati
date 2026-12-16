// SPDX-License-Identifier: GPL-2.0-only
//! Headless session state and wire handlers for remaining `ui.*`,
//! `commands.*`, and `interaction.*` routes (#4217).

use super::parallel_envs::ParallelEnvsState;
use crate::{decode, encode};
use oblikovati_api::{
    Error,
    types::{BASE_ENVIRONMENT, Environment, RibbonKey, SKETCH_ENVIRONMENT},
    wire::*,
};
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};
use std::collections::BTreeMap;

/// Cap an add-in's inline SVG icon payload (matches Go `maxInlineIconSVGBytes`).
const MAX_INLINE_ICON_SVG_BYTES: usize = 16 * 1024;

/// Remaining `ui.*` shell methods wired on `FileHost`.
pub const UI_EXT_METHODS: [&str; 12] = [
    METHOD_UI_SEARCH,
    METHOD_UI_SET_CONTEXT_MENU,
    METHOD_UI_GET_OBJECT_VISIBILITY,
    METHOD_UI_SET_OBJECT_VISIBILITY,
    METHOD_UI_LIST_ENVIRONMENTS,
    METHOD_UI_REGISTER_ENVIRONMENT,
    METHOD_UI_ACTIVATE_ENVIRONMENT,
    METHOD_UI_REGISTER_PARALLEL_ENVIRONMENT,
    METHOD_UI_ACTIVATE_PARALLEL_ENVIRONMENT,
    METHOD_UI_EXIT_PARALLEL_ENVIRONMENT,
    METHOD_UI_SET_WORKSPACE_LAYOUT,
    METHOD_UI_GET_WORKSPACE_LAYOUT,
];

/// Remaining `commands.*` lifecycle methods wired on `FileHost`.
pub const COMMAND_EXT_METHODS: [&str; 3] = [
    METHOD_COMMANDS_CREATE,
    METHOD_COMMANDS_EXECUTE,
    METHOD_COMMANDS_SET_STATE,
];

/// Interaction-state and status-notice methods wired on `FileHost`.
pub const INTERACTION_METHODS: [&str; 2] =
    [METHOD_INTERACTION_STATE, METHOD_INTERACTION_SET_NOTICE];

#[derive(Clone)]
struct RegisteredCommand {
    info: CommandInfo,
    active: bool,
    popup_items: Vec<String>,
}

/// Headless state for UI shell, custom commands, environments, and interaction notices.
pub(crate) struct UiCommandsState {
    object_visibility: ObjectVisibilityView,
    context_menus: BTreeMap<(String, String), Vec<ContextMenuItemSpec>>,
    addin_environments: Vec<(Environment, String)>,
    active_environment: Environment,
    parallel_envs: ParallelEnvsState,
    custom_commands: Vec<RegisteredCommand>,
    builtin_command_states: BTreeMap<String, (bool, Option<bool>, Option<String>)>,
    notice: String,
    active_tool: String,
}

impl Default for UiCommandsState {
    fn default() -> Self {
        Self {
            object_visibility: ObjectVisibilityView {
                work_planes: true,
                work_axes: true,
                work_points: true,
                sketches: true,
            },
            context_menus: BTreeMap::new(),
            addin_environments: Vec::new(),
            active_environment: BASE_ENVIRONMENT,
            parallel_envs: ParallelEnvsState::default(),
            custom_commands: Vec::new(),
            builtin_command_states: BTreeMap::new(),
            notice: String::new(),
            active_tool: String::new(),
        }
    }
}

impl UiCommandsState {
    pub(crate) fn dispatch<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
        &mut self,
        files: &FileWorkspace<O, W, F>,
        method: &str,
        request: &[u8],
    ) -> Option<Result<Vec<u8>, Error>> {
        match method {
            METHOD_UI_SEARCH => Some(self.search_commands(files, request)),
            METHOD_UI_SET_CONTEXT_MENU => Some(self.set_context_menu(request)),
            METHOD_UI_GET_OBJECT_VISIBILITY => Some(encode(&self.object_visibility)),
            METHOD_UI_SET_OBJECT_VISIBILITY => Some(self.set_object_visibility(request)),
            METHOD_UI_LIST_ENVIRONMENTS => Some(self.list_environments()),
            METHOD_UI_REGISTER_ENVIRONMENT => Some(self.register_environment(request)),
            METHOD_UI_ACTIVATE_ENVIRONMENT => Some(self.activate_environment(request)),
            METHOD_UI_REGISTER_PARALLEL_ENVIRONMENT => {
                Some(self.register_parallel_environment(request))
            }
            METHOD_UI_ACTIVATE_PARALLEL_ENVIRONMENT => {
                Some(self.activate_parallel_environment(request))
            }
            METHOD_UI_EXIT_PARALLEL_ENVIRONMENT => Some(self.exit_parallel_environment()),
            METHOD_UI_SET_WORKSPACE_LAYOUT => Some(self.set_workspace_layout(request)),
            METHOD_UI_GET_WORKSPACE_LAYOUT => Some(encode(&self.parallel_envs.workspace_layout())),
            METHOD_COMMANDS_CREATE => Some(self.create_command(files, request)),
            METHOD_COMMANDS_SET_STATE => Some(self.set_command_state(files, request)),
            METHOD_COMMANDS_EXECUTE => Some(self.execute_command(files, request)),
            METHOD_INTERACTION_STATE => Some(self.interaction_state(files)),
            METHOD_INTERACTION_SET_NOTICE => Some(self.set_notice(request)),
            _ => None,
        }
    }

    pub(crate) fn all_commands<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
        &self,
        files: &FileWorkspace<O, W, F>,
    ) -> Result<Vec<CommandInfo>, Error> {
        let active_id = files.workspace().active_document();
        let document = active_id
            .map(|id| files.document_type(id))
            .transpose()
            .map_err(|error| Error(error.to_string()))?;
        let spatial_editing = active_id
            .and_then(|id| files.workspace().session(id).ok())
            .is_some_and(|s| {
                s.snapshot()
                    .sketches
                    .spatial_sketches()
                    .iter()
                    .any(|sk| sk.editing())
            });
        let key = crate::ribbon::key_for_document(document);
        let mut commands = crate::commands_list::list(key).commands.unwrap_or_default();
        for cmd in &mut commands {
            cmd.enabled = !(spatial_editing && cmd.id.starts_with("Sketch."));
            if let Some((_, enabled, label)) = self.builtin_command_states.get(&cmd.id) {
                if let Some(flag) = enabled {
                    cmd.enabled = *flag;
                }
                if let Some(name) = label {
                    cmd.display_name = name.clone();
                }
            }
        }
        for custom in &self.custom_commands {
            let _ = (custom.active, &custom.popup_items);
            commands.push(custom.info.clone());
        }
        Ok(commands)
    }

    fn search_commands<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
        &self,
        files: &FileWorkspace<O, W, F>,
        request: &[u8],
    ) -> Result<Vec<u8>, Error> {
        let args: SearchCommandsArgs = decode(METHOD_UI_SEARCH, request)?;
        let needle = args.query.trim().to_ascii_lowercase();
        let all = self.all_commands(files)?;
        let hits: Vec<CommandInfo> = if needle.is_empty() {
            all
        } else {
            all.into_iter()
                .filter(|cmd| {
                    cmd.id.to_ascii_lowercase().contains(&needle)
                        || cmd.display_name.to_ascii_lowercase().contains(&needle)
                        || cmd.alias.to_ascii_lowercase().contains(&needle)
                        || cmd.category.to_ascii_lowercase().contains(&needle)
                        || cmd.tooltip.to_ascii_lowercase().contains(&needle)
                })
                .collect()
        };
        encode(&SearchCommandsResult {
            commands: Some(hits),
        })
    }

    fn set_context_menu(&mut self, request: &[u8]) -> Result<Vec<u8>, Error> {
        let args: SetContextMenuArgs = decode(METHOD_UI_SET_CONTEXT_MENU, request)?;
        if args.add_in.trim().is_empty() || args.kind.trim().is_empty() {
            return Err(Error(
                "ui.setContextMenu: addin and kind are required".into(),
            ));
        }
        let key = (args.add_in, args.kind);
        let items = args.items.unwrap_or_default();
        if items.is_empty() {
            self.context_menus.remove(&key);
        } else {
            self.context_menus.insert(key, items);
        }
        encode(&OKResult { ok: true })
    }

    fn set_object_visibility(&mut self, request: &[u8]) -> Result<Vec<u8>, Error> {
        let args: SetObjectVisibilityArgs = decode(METHOD_UI_SET_OBJECT_VISIBILITY, request)?;
        self.object_visibility = args.visibility;
        encode(&OKResult { ok: true })
    }

    fn list_environments(&self) -> Result<Vec<u8>, Error> {
        let parallel_active = self.parallel_envs.is_parallel_active();
        let mut envs = vec![
            EnvironmentInfo {
                environment: BASE_ENVIRONMENT,
                name: "Base".into(),
                active: !parallel_active && self.active_environment == BASE_ENVIRONMENT,
                ..Default::default()
            },
            EnvironmentInfo {
                environment: SKETCH_ENVIRONMENT,
                name: "Sketch".into(),
                active: !parallel_active && self.active_environment == SKETCH_ENVIRONMENT,
                ..Default::default()
            },
        ];
        for (env, name) in &self.addin_environments {
            envs.push(EnvironmentInfo {
                environment: *env,
                name: name.clone(),
                active: !parallel_active && self.active_environment == *env,
                ..Default::default()
            });
        }
        envs.extend(self.parallel_envs.environment_infos());
        encode(&ListEnvironmentsResult {
            environments: Some(envs),
        })
    }

    fn register_environment(&mut self, request: &[u8]) -> Result<Vec<u8>, Error> {
        let args: RegisterEnvironmentArgs = decode(METHOD_UI_REGISTER_ENVIRONMENT, request)?;
        if args.name.trim().is_empty() {
            return Err(Error("ui.registerEnvironment: name is required".into()));
        }
        if args.environment == BASE_ENVIRONMENT || args.environment == SKETCH_ENVIRONMENT {
            return Err(Error(format!(
                "ui.registerEnvironment: built-in environment {:?} cannot be re-registered",
                args.environment
            )));
        }
        if let Some((_, existing)) = self
            .addin_environments
            .iter_mut()
            .find(|(env, _)| *env == args.environment)
        {
            *existing = args.name;
        } else {
            self.addin_environments.push((args.environment, args.name));
        }
        encode(&OKResult { ok: true })
    }

    fn activate_environment(&mut self, request: &[u8]) -> Result<Vec<u8>, Error> {
        let args: ActivateEnvironmentArgs = decode(METHOD_UI_ACTIVATE_ENVIRONMENT, request)?;
        let known = args.environment == BASE_ENVIRONMENT
            || args.environment == SKETCH_ENVIRONMENT
            || self
                .addin_environments
                .iter()
                .any(|(env, _)| *env == args.environment);
        if !known {
            return Err(Error(format!(
                "ui.activateEnvironment: unknown environment {:?}",
                args.environment
            )));
        }
        self.parallel_envs.clear_active_parallel();
        self.active_environment = args.environment;
        encode(&OKResult { ok: true })
    }

    fn register_parallel_environment(&mut self, request: &[u8]) -> Result<Vec<u8>, Error> {
        let args: RegisterParallelEnvironmentArgs =
            decode(METHOD_UI_REGISTER_PARALLEL_ENVIRONMENT, request)?;
        self.parallel_envs
            .register(args.environment, is_valid_ribbon_key)?;
        encode(&OKResult { ok: true })
    }

    fn activate_parallel_environment(&mut self, request: &[u8]) -> Result<Vec<u8>, Error> {
        let args: ActivateParallelEnvironmentArgs =
            decode(METHOD_UI_ACTIVATE_PARALLEL_ENVIRONMENT, request)?;
        self.parallel_envs.activate(&args.id)?;
        encode(&OKResult { ok: true })
    }

    fn exit_parallel_environment(&mut self) -> Result<Vec<u8>, Error> {
        self.parallel_envs.exit();
        encode(&OKResult { ok: true })
    }

    fn set_workspace_layout(&mut self, request: &[u8]) -> Result<Vec<u8>, Error> {
        let args: SetWorkspaceLayoutArgs = decode(METHOD_UI_SET_WORKSPACE_LAYOUT, request)?;
        self.parallel_envs.set_workspace_layout(&args.layout);
        encode(&OKResult { ok: true })
    }

    fn create_command<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
        &mut self,
        files: &FileWorkspace<O, W, F>,
        request: &[u8],
    ) -> Result<Vec<u8>, Error> {
        let args: CreateCommandArgs = decode(METHOD_COMMANDS_CREATE, request)?;
        if args.id.trim().is_empty() || args.display_name.trim().is_empty() {
            return Err(Error(format!(
                "commands.create: id and displayName are required, got id={:?} displayName={:?}",
                args.id, args.display_name
            )));
        }
        if !is_valid_ribbon_key(&args.ribbon) {
            return Err(Error(format!(
                "commands.create: unknown ribbon {:?}",
                args.ribbon.0
            )));
        }
        if args.icon_svg.len() > MAX_INLINE_ICON_SVG_BYTES {
            return Err(Error(format!(
                "commands.create: iconSvg is {} bytes, over the {MAX_INLINE_ICON_SVG_BYTES}-byte limit",
                args.icon_svg.len()
            )));
        }
        if args.icon_small_svg.len() > MAX_INLINE_ICON_SVG_BYTES {
            return Err(Error(format!(
                "commands.create: iconSmallSvg is {} bytes, over the {MAX_INLINE_ICON_SVG_BYTES}-byte limit",
                args.icon_small_svg.len()
            )));
        }
        if let Some(ribbons) = &args.ribbons {
            for key in ribbons {
                if !is_valid_ribbon_key(key) {
                    return Err(Error(format!(
                        "commands.create: unknown ribbon {:?}",
                        key.0
                    )));
                }
            }
        }
        if self
            .all_commands(files)?
            .iter()
            .any(|cmd| cmd.id == args.id)
        {
            return Err(Error(format!(
                "commands.create: duplicate command {:?}",
                args.id
            )));
        }
        self.custom_commands.push(RegisteredCommand {
            info: CommandInfo {
                id: args.id,
                display_name: args.display_name,
                ribbon: args.ribbon,
                tab: args.tab,
                category: args.category,
                environment: args.environment,
                alias: args.alias,
                tooltip: args.tooltip,
                tooltip_title: args.tooltip_title,
                tooltip_expanded: args.tooltip_expanded,
                icon: args.icon,
                icon_svg: args.icon_svg,
                icon_small_svg: args.icon_small_svg,
                button_style: args.button_style,
                placement: args.placement,
                ribbons: args.ribbons,
                environment_id: args.environment_id,
                enabled: true,
            },
            active: false,
            popup_items: args.items.unwrap_or_default(),
        });
        encode(&OKResult { ok: true })
    }

    fn set_command_state<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
        &mut self,
        files: &FileWorkspace<O, W, F>,
        request: &[u8],
    ) -> Result<Vec<u8>, Error> {
        let args: SetCommandStateArgs = decode(METHOD_COMMANDS_SET_STATE, request)?;
        if args.id.trim().is_empty() {
            return Err(Error("commands.setState: id is required".into()));
        }
        if let Some(custom) = self
            .custom_commands
            .iter_mut()
            .find(|cmd| cmd.info.id == args.id)
        {
            custom.active = args.active;
            if let Some(enabled) = args.enabled.as_deref() {
                custom.info.enabled = *enabled;
            }
            if !args.display_name.is_empty() {
                custom.info.display_name = args.display_name;
            }
            return encode(&OKResult { ok: true });
        }
        let exists = self
            .all_commands(files)?
            .iter()
            .any(|cmd| cmd.id == args.id);
        if !exists {
            return Err(Error(format!(
                "commands.setState: unknown command {:?}",
                args.id
            )));
        }
        let entry = self
            .builtin_command_states
            .entry(args.id)
            .or_insert((false, None, None));
        entry.0 = args.active;
        if let Some(enabled) = args.enabled.as_deref() {
            entry.1 = Some(*enabled);
        }
        if !args.display_name.is_empty() {
            entry.2 = Some(args.display_name);
        }
        encode(&OKResult { ok: true })
    }

    fn execute_command<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
        &self,
        files: &FileWorkspace<O, W, F>,
        request: &[u8],
    ) -> Result<Vec<u8>, Error> {
        let args: ExecuteCommandArgs = decode(METHOD_COMMANDS_EXECUTE, request)?;
        if args.id.trim().is_empty() {
            return Err(Error("commands.execute: id is required".into()));
        }
        let all = self.all_commands(files)?;
        let Some(cmd) = all.iter().find(|cmd| cmd.id == args.id) else {
            return Err(Error(format!(
                "commands.execute: unknown command {:?}",
                args.id
            )));
        };
        if !cmd.enabled {
            return Err(Error(format!(
                "commands.execute: command {:?} is disabled",
                args.id
            )));
        }
        encode(&OKResult { ok: true })
    }

    fn interaction_state<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
        &self,
        files: &FileWorkspace<O, W, F>,
    ) -> Result<Vec<u8>, Error> {
        let in_transaction = files
            .workspace()
            .active_document()
            .and_then(|id| files.workspace().session(id).ok())
            .is_some_and(|session| session.in_transaction());
        let active_tool = self.active_tool.clone();
        encode(&InteractionState {
            busy: !active_tool.is_empty() || in_transaction,
            active_command: String::new(),
            active_tool,
            in_transaction,
        })
    }

    fn set_notice(&mut self, request: &[u8]) -> Result<Vec<u8>, Error> {
        let args: SetNoticeArgs = decode(METHOD_INTERACTION_SET_NOTICE, request)?;
        self.notice = args.message;
        encode(&OKResult { ok: true })
    }
}

fn is_valid_ribbon_key(key: &RibbonKey) -> bool {
    matches!(
        &*key.0,
        "" | "ZeroDoc"
            | "Part"
            | "Assembly"
            | "Drawing"
            | "Presentation"
            | "iFeatures"
            | "UnknownDocument"
    )
}
