// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `CommandSlice` for `Help.CheckForUpdates` (`#4315`, `ADR-0048`).

use oblikovati_api::{
    types::{BASE_ENVIRONMENT, LARGE_ICON_BUTTON, ZERO_DOC_RIBBON},
    wire::{
        METHOD_APPLICATION_APPLY_UPDATE, METHOD_APPLICATION_CHECK_UPDATES,
        METHOD_APPLICATION_DOWNLOAD_UPDATE, METHOD_APPLICATION_SET_UPDATE_CHANNEL,
        METHOD_APPLICATION_UPDATE_STATUS,
    },
};
use oblikovati_command_core::{
    BindableOperation, BindingScope, CommandAvailability, CommandBarGrammar, CommandDescriptor,
    CommandSlice, CommandToken, InteractiveTool, PanelValue, PropertyPanelSpec, ShortcutChord,
    Surface, ToolLaunchMode, ToolPick, ToolStepOutcome, TriggerMode, WireEndpoint,
};

/// Canonical command ID for checking and managing software updates.
pub const HELP_CHECK_FOR_UPDATES_ID: &str = "Help.CheckForUpdates";

/// Vertical slice exposing `Help.CheckForUpdates` to Ribbon, Command Search, REPL, and Shortcuts.
#[derive(Clone, Copy, Debug, Default)]
pub struct CheckForUpdatesSlice;

impl CommandSlice for CheckForUpdatesSlice {
    fn command_descriptor(&self) -> Surface<CommandDescriptor> {
        let mut desc = CommandDescriptor::builtin(HELP_CHECK_FOR_UPDATES_ID, "Check for Updates");
        desc.ribbon = ZERO_DOC_RIBBON;
        desc.tab = "Help".into();
        desc.category = "Updates".into();
        desc.alias = "UPD".into();
        desc.button_style = LARGE_ICON_BUTTON;
        desc.availability = CommandAvailability::Always;
        desc.tooltip_title = "Software Update".into();
        desc.keywords = vec![
            "update".into(),
            "upgrade".into(),
            "software update".into(),
            "check for updates".into(),
            "version".into(),
            "channel".into(),
        ];
        Surface::Provided(desc)
    }

    fn bindable_operations(&self) -> Surface<Vec<BindableOperation>> {
        Surface::Provided(vec![BindableOperation {
            operation_id: HELP_CHECK_FOR_UPDATES_ID.into(),
            command_id: HELP_CHECK_FOR_UPDATES_ID.into(),
            display_name: "Check for Updates".into(),
            scope: BindingScope::Environment(BASE_ENVIRONMENT),
            trigger: TriggerMode::PressOnce,
            default_chord: Some(ShortcutChord::parse("Ctrl+Shift+U").expect("valid chord")),
        }])
    }

    fn command_bar_grammar(&self) -> Surface<CommandBarGrammar> {
        Surface::Provided(CommandBarGrammar {
            primary_word: "CHECKFORUPDATES".into(),
            aliases: vec!["UPDATE".into(), "UPD".into()],
            syntax: "CHECKFORUPDATES".into(),
            prompt_options: Vec::new(),
        })
    }

    fn ui_panel_spec(&self) -> Surface<PropertyPanelSpec> {
        Surface::Provided(update_panel_spec())
    }

    fn start_tool(&self, _mode: ToolLaunchMode) -> Surface<Box<dyn InteractiveTool>> {
        Surface::Provided(Box::new(CheckForUpdatesTool))
    }

    fn wire_handler(&self) -> Surface<Vec<WireEndpoint>> {
        Surface::Provided(vec![
            WireEndpoint::host_command(METHOD_APPLICATION_UPDATE_STATUS, "Read updater status"),
            WireEndpoint::host_command(METHOD_APPLICATION_CHECK_UPDATES, "Check for updates"),
            WireEndpoint::host_command(METHOD_APPLICATION_DOWNLOAD_UPDATE, "Download update"),
            WireEndpoint::host_command(METHOD_APPLICATION_APPLY_UPDATE, "Apply update"),
            WireEndpoint::host_command(METHOD_APPLICATION_SET_UPDATE_CHANNEL, "Set update channel"),
        ])
    }
}

/// The desktop window shows its own dialog; this panel has no fields of its own.
fn update_panel_spec() -> PropertyPanelSpec {
    PropertyPanelSpec::new(HELP_CHECK_FOR_UPDATES_ID, "Software Update")
}

/// The desktop window owns the updater and opens its dialog before this tool can start. A host
/// without a window gets a refusal, because a report of a check would be false (#4308).
struct CheckForUpdatesTool;

impl InteractiveTool for CheckForUpdatesTool {
    fn command_id(&self) -> &str {
        HELP_CHECK_FOR_UPDATES_ID
    }

    fn prompt(&self) -> &str {
        "Software Update needs the desktop window; press Escape"
    }

    fn options(&self) -> &[&str] {
        &[]
    }

    fn panel_spec(&self) -> PropertyPanelSpec {
        update_panel_spec()
    }

    fn on_viewport_pick(&mut self, _pick: ToolPick) -> ToolStepOutcome {
        no_updater()
    }

    fn on_panel_edit(&mut self, _field_id: &str, _value: PanelValue) -> ToolStepOutcome {
        no_updater()
    }

    fn on_command_token(&mut self, _token: &CommandToken) -> ToolStepOutcome {
        no_updater()
    }

    fn on_enter(&mut self) -> ToolStepOutcome {
        no_updater()
    }

    fn on_escape(&mut self) -> ToolStepOutcome {
        ToolStepOutcome::Cancelled {
            message: "Closed Software Update".into(),
        }
    }
}

fn no_updater() -> ToolStepOutcome {
    ToolStepOutcome::Rejected {
        reason: format!(
            "{HELP_CHECK_FOR_UPDATES_ID}: this host has no updater; expected the desktop window"
        ),
    }
}
