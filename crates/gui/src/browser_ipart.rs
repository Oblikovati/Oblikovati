// SPDX-License-Identifier: GPL-2.0-only
//! Model Browser Table branch for authored iPart factories (#3918).
use super::active_state_mark;
use crate::{GuiCommandState, GuiModelBrowser, GuiShellAction};
use imgui::{MouseButton, StyleColor, Ui};

pub(crate) fn draw(
    ui: &Ui,
    state: &GuiCommandState,
    browser: &GuiModelBrowser,
    expansion: Option<bool>,
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(factory) = &browser.ipart_factory else {
        return;
    };
    let document = state.document.unwrap_or(0);
    let node = ui.tree_node_config("Table").default_open(false);
    let token = match expansion {
        Some(open) => node.opened(open, imgui::Condition::Always).push(),
        None => node.push(),
    };
    if ui.is_item_hovered() && ui.is_mouse_clicked(MouseButton::Right) {
        ui.open_popup("##ipart-table-menu");
    }
    if let Some(_menu) = ui.begin_popup("##ipart-table-menu") {
        if ui
            .menu_item_config("Edit Table")
            .enabled(!state.transaction_open)
            .build()
        {
            actions.push(GuiShellAction::Ipart(crate::GuiIpartAction::Open));
        }
    }
    let Some(_table_node) = token else {
        return;
    };
    for member in &factory.members {
        let active = member.id == factory.active_member;
        let label = if active {
            format!("{} (Active)", member.member_name)
        } else {
            member.member_name.clone()
        };
        let _id = ui.push_id(format!("ipart-member-{}", member.id));
        let position = ui.cursor_screen_pos();
        crate::widget_abi::selectable(ui, "##ipart-member", active, true);
        if active {
            active_state_mark(ui, position);
        }
        crate::widget_abi::literal_text(
            ui,
            [
                position[0] + 16. * ui.current_font_size() / 13.,
                position[1],
            ],
            ui.style_color(StyleColor::Text),
            &label,
        );
        let activate =
            !active && ui.is_item_hovered() && ui.is_mouse_double_clicked(MouseButton::Left);
        if activate {
            actions.push(GuiShellAction::BrowserChoice {
                document,
                choice: crate::GuiBrowserChoice::ActivateIpartMember(member.id),
            });
        }
        if let Some(_ctx) = ui.begin_popup_context_item() {
            if ui
                .menu_item_config("Activate")
                .enabled(!active && !state.transaction_open)
                .build()
            {
                actions.push(GuiShellAction::BrowserChoice {
                    document,
                    choice: crate::GuiBrowserChoice::ActivateIpartMember(member.id),
                });
            }
        }
    }
}
