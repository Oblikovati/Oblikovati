// SPDX-License-Identifier: GPL-2.0-only
//! Draw built-in quick-access commands using their host actions.
use super::*;
use crate::{ShellPanelKind, accessible_controls::AccessibleControls};

struct StdCtx<'a> {
    ui: &'a Ui,
    icons: &'a crate::icons::GuiRibbonIcons,
    state: &'a GuiCommandState,
}

impl QuickAccessToolbar {
    pub(super) fn standard_button(
        &mut self,
        ui: &Ui,
        command: StandardCommand,
        icons: &crate::icons::GuiRibbonIcons,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if let Some((glyph, action)) = simple_compact_command(command, state) {
            return compact_action(ui, icons, command.label(), glyph, action, state, actions);
        }
        let ctx = StdCtx { ui, icons, state };
        if !self.draw_file_button(&ctx, command, actions) {
            self.draw_tool_button(&ctx, command, actions);
        }
    }

    fn draw_file_button(
        &mut self,
        ctx: &StdCtx<'_>,
        cmd: StandardCommand,
        actions: &mut Vec<GuiShellAction>,
    ) -> bool {
        let label = cmd.label();
        match cmd {
            StandardCommand::New | StandardCommand::Open | StandardCommand::Home => {
                self.draw_nav_button(ctx, cmd, label, actions);
            }
            StandardCommand::Projects => draw_projects_button(ctx, label, actions),
            StandardCommand::Save => self.draw_save_button(ctx, label, actions),
            StandardCommand::Undo => self.draw_undo_button(ctx, label, actions),
            StandardCommand::Print => draw_unavailable_print(ctx.ui, ctx.icons, label),
            _ => return false,
        }
        true
    }

    fn draw_nav_button(
        &mut self,
        ctx: &StdCtx<'_>,
        cmd: StandardCommand,
        label: &str,
        actions: &mut Vec<GuiShellAction>,
    ) {
        use crate::icons::IconGlyph;
        let (ui, icons) = (ctx.ui, ctx.icons);
        match cmd {
            StandardCommand::New => {
                self.requests.new_document |= icons.compact_button(ui, label, IconGlyph::NewPart);
            }
            StandardCommand::Open => {
                self.requests.open_document |= icons.compact_button(ui, label, IconGlyph::Open);
            }
            StandardCommand::Home if icons.compact_button(ui, label, IconGlyph::Home) => {
                actions.push(GuiShellAction::ShowHome);
            }
            _ => {}
        }
    }

    fn draw_tool_button(
        &mut self,
        ctx: &StdCtx<'_>,
        cmd: StandardCommand,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let label = cmd.label();
        match cmd {
            StandardCommand::Select => {
                selection::button(
                    ctx.ui,
                    ctx.icons,
                    ctx.state,
                    actions,
                    &mut self.open_selection,
                );
            }
            StandardCommand::MaterialBrowser => draw_material_browser_button(ctx, label, actions),
            StandardCommand::Materials => {
                materials::button(
                    ctx.ui,
                    ctx.icons,
                    ctx.state,
                    actions,
                    &mut self.open_materials,
                );
            }
            StandardCommand::Parameters => self.draw_parameters_button(ctx, label),
            _ => draw_remaining_tool_button(ctx, cmd, label, actions),
        }
    }

    fn draw_save_button(
        &mut self,
        ctx: &StdCtx<'_>,
        label: &str,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let (ui, icons, state) = (ctx.ui, ctx.icons, ctx.state);
        crate::chrome::command_control(ui, label, GuiShellAction::Save, state, actions, || {
            icons.compact_button(ui, label, crate::icons::IconGlyph::Save)
        });
        #[cfg(test)]
        {
            self.test_save_bounds = Some([ui.item_rect_min(), ui.item_rect_max()]);
        }
    }

    fn draw_undo_button(
        &mut self,
        ctx: &StdCtx<'_>,
        label: &str,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let glyph = crate::icons::IconGlyph::Undo;
        compact_action(
            ctx.ui,
            ctx.icons,
            label,
            glyph,
            GuiShellAction::Undo,
            ctx.state,
            actions,
        );
        self.undo_history(ctx.ui, ctx.state, actions);
    }

    fn draw_parameters_button(&mut self, ctx: &StdCtx<'_>, label: &str) {
        let disabled = ctx.ui.begin_disabled(ctx.state.document.is_none());
        let glyph = crate::icons::IconGlyph::Parameters;
        self.requests.open_parameters |= ctx.icons.compact_button(ctx.ui, label, glyph);
        drop(disabled);
    }
}

fn simple_compact_command(
    command: StandardCommand,
    state: &GuiCommandState,
) -> Option<(crate::icons::IconGlyph, GuiShellAction)> {
    use crate::icons::IconGlyph;
    Some(match command {
        StandardCommand::Update => (IconGlyph::Update, GuiShellAction::UpdatePart),
        StandardCommand::Redo => (IconGlyph::Redo, GuiShellAction::Redo),
        StandardCommand::AppearanceBrowser => (
            IconGlyph::AppearanceBrowser,
            crate::GuiAppearanceAction::OPEN,
        ),
        StandardCommand::Return => (
            IconGlyph::FinishSketch,
            crate::declarative::in_place_return::primary_action(state),
        ),
        _ => return None,
    })
}

fn draw_projects_button(ctx: &StdCtx<'_>, label: &str, actions: &mut Vec<GuiShellAction>) {
    let _disabled = ctx.ui.begin_disabled(ctx.state.transaction_open);
    let action = ShellPanelKind::Projects.open_action();
    let glyph = crate::icons::IconGlyph::Projects;
    compact_action(ctx.ui, ctx.icons, label, glyph, action, ctx.state, actions);
}

fn draw_material_browser_button(ctx: &StdCtx<'_>, label: &str, actions: &mut Vec<GuiShellAction>) {
    let _disabled = ctx
        .ui
        .begin_disabled(ctx.state.authoring != crate::GuiAuthoringContext::Part);
    let action = ShellPanelKind::MaterialAppearanceBrowser.open_action();
    let glyph = crate::icons::IconGlyph::MaterialBrowser;
    compact_action(ctx.ui, ctx.icons, label, glyph, action, ctx.state, actions);
}

fn draw_remaining_tool_button(
    ctx: &StdCtx<'_>,
    cmd: StandardCommand,
    label: &str,
    actions: &mut Vec<GuiShellAction>,
) {
    match cmd {
        StandardCommand::ClearAppearance => clear_appearance::button(ctx.ui, ctx.state, actions),
        StandardCommand::IProperties => {
            let act = GuiShellAction::OpenIProperties;
            crate::chrome::command_button(ctx.ui, label, act, ctx.state, [0.; 2], actions);
        }
        StandardCommand::Measure => {
            let act = GuiShellAction::Command("Inspect.Measure");
            crate::chrome::command_button(ctx.ui, label, act, ctx.state, [0.; 2], actions);
        }
        _ => muted_button(ctx.ui, label),
    }
}

fn draw_unavailable_print(ui: &Ui, icons: &crate::icons::GuiRibbonIcons, label: &str) {
    {
        let _muted = ui.begin_disabled(true);
        icons.compact_button(ui, label, crate::icons::IconGlyph::Print);
    }
    if ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED) {
        ui.tip_text(NOT_AVAILABLE);
    }
}

fn compact_action(
    ui: &Ui,
    icons: &crate::icons::GuiRibbonIcons,
    label: &str,
    glyph: crate::icons::IconGlyph,
    action: GuiShellAction,
    state: &GuiCommandState,
    actions: &mut Vec<GuiShellAction>,
) {
    let disabled = ui.begin_disabled(!action.enabled(state));
    let clicked = icons.compact_button(ui, label, glyph);
    drop(disabled);
    crate::declarative::disabled_reason::explain(ui, &action, state);
    if clicked && action.dispatchable(state) {
        actions.push(action);
    }
}
