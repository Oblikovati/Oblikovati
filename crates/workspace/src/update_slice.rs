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
    CommandSlice, CommandToken, InteractiveTool, PanelControlSpec, PanelSection, PanelValue,
    PropertyPanelSpec, ShortcutChord, Surface, ToolLaunchMode, ToolPick, ToolStepOutcome,
    TriggerMode, WireEndpoint,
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
            syntax: "CHECKFORUPDATES [Check | Stable | Nightly | Done]".into(),
            prompt_options: vec![
                "Check".into(),
                "Stable".into(),
                "Nightly".into(),
                "Done".into(),
            ],
        })
    }

    fn ui_panel_spec(&self) -> Surface<PropertyPanelSpec> {
        Surface::Provided(update_panel_spec("stable"))
    }

    fn start_tool(&self, _mode: ToolLaunchMode) -> Surface<Box<dyn InteractiveTool>> {
        Surface::Provided(Box::new(CheckForUpdatesTool::default()))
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

fn update_panel_spec(channel: &str) -> PropertyPanelSpec {
    let mut spec = PropertyPanelSpec::new(HELP_CHECK_FOR_UPDATES_ID, "Software Update");
    spec.sections.push(PanelSection {
        id: "channel".into(),
        title: "Release Channel".into(),
        collapsed: false,
        controls: vec![PanelControlSpec::EnumChoice {
            id: "channel".into(),
            label: "Channel".into(),
            options: vec!["stable".into(), "nightly".into()],
            selected: channel.into(),
            radio: false,
        }],
    });
    spec
}

struct CheckForUpdatesTool {
    channel: String,
}

impl Default for CheckForUpdatesTool {
    fn default() -> Self {
        Self {
            channel: "stable".into(),
        }
    }
}

impl InteractiveTool for CheckForUpdatesTool {
    fn command_id(&self) -> &str {
        HELP_CHECK_FOR_UPDATES_ID
    }

    fn prompt(&self) -> &str {
        "Software Update [Check/Stable/Nightly/Done]:"
    }

    fn options(&self) -> &[&str] {
        &["Check", "Stable", "Nightly", "Done"]
    }

    fn panel_spec(&self) -> PropertyPanelSpec {
        update_panel_spec(&self.channel)
    }

    fn on_viewport_pick(&mut self, _pick: ToolPick) -> ToolStepOutcome {
        ToolStepOutcome::Rejected {
            reason: "Software Update does not accept viewport picks".into(),
        }
    }

    fn on_panel_edit(&mut self, field_id: &str, value: PanelValue) -> ToolStepOutcome {
        if field_id == "channel"
            && let PanelValue::Choice(choice) = value
        {
            self.channel = if choice.eq_ignore_ascii_case("nightly") {
                "nightly"
            } else {
                "stable"
            }
            .into();
            return ToolStepOutcome::Continue {
                prompt: self.prompt().into(),
                message: Some(format!("Update channel set to {}", self.channel)),
            };
        }
        ToolStepOutcome::Rejected {
            reason: format!("unsupported field {field_id:?}"),
        }
    }

    fn on_command_token(&mut self, token: &CommandToken) -> ToolStepOutcome {
        let CommandToken::Keyword(word) = token else {
            return invalid_update_token();
        };
        if word.eq_ignore_ascii_case("Done") {
            return self.on_enter();
        }
        if word.eq_ignore_ascii_case("Nightly") {
            return self.switch_channel("nightly");
        }
        if word.eq_ignore_ascii_case("Stable") {
            return self.switch_channel("stable");
        }
        if word.eq_ignore_ascii_case("Check") {
            return ToolStepOutcome::Committed {
                message: format!("Checked {} channel for updates", self.channel),
            };
        }
        invalid_update_token()
    }

    fn on_enter(&mut self) -> ToolStepOutcome {
        ToolStepOutcome::Committed {
            message: format!("Software Update channel: {}", self.channel),
        }
    }

    fn on_escape(&mut self) -> ToolStepOutcome {
        ToolStepOutcome::Cancelled {
            message: "Closed Software Update".into(),
        }
    }
}

impl CheckForUpdatesTool {
    fn switch_channel(&mut self, next: &str) -> ToolStepOutcome {
        self.channel = next.into();
        ToolStepOutcome::Continue {
            prompt: self.prompt().into(),
            message: Some(format!("Switched update channel to {next}")),
        }
    }
}

fn invalid_update_token() -> ToolStepOutcome {
    ToolStepOutcome::Rejected {
        reason: "expected Check, Stable, Nightly, or Done".into(),
    }
}
