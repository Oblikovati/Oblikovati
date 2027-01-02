// SPDX-License-Identifier: GPL-2.0-only
use crate::accessible_controls::AccessibleControls;
use crate::{GuiCommandState, GuiShellAction, GuiSketchTool, ribbon_split};
use imgui::Ui;

pub(crate) fn sketch_tool_flyout_button(
    ui: &Ui,
    state: &GuiCommandState,
    actions: &mut Vec<GuiShellAction>,
    primary: GuiSketchTool,
    icons: &crate::icons::GuiRibbonIcons,
) {
    let alternate = alternate_sketch_tool(primary);
    let size = flyout_button_size(icons.appearance, alternate.is_some());
    let action = GuiShellAction::PlaceSketchTool(button_tool(state, primary));
    icons.command_button(ui, primary.label(), action, state, size, actions);
    // The arrow is a separate widget. Describe Line while its own button is the current item.
    if primary == GuiSketchTool::Line && ui.is_item_hovered() {
        ui.tip_text("Draw connected line segments. For arcs, choose Center Arc.");
    }
    if let Some(alternate) = alternate {
        circular_tool_menu(ui, state, actions, [primary, alternate], icons, size[1]);
    }
}

/// The tool that the button starts. Circle starts the variant that the user had last.
fn button_tool(state: &GuiCommandState, primary: GuiSketchTool) -> GuiSketchTool {
    match (primary, state.last_circle_tool) {
        (GuiSketchTool::Circle, Some(last)) => last,
        _ => primary,
    }
}

fn alternate_sketch_tool(primary: GuiSketchTool) -> Option<GuiSketchTool> {
    match primary {
        GuiSketchTool::Line => Some(GuiSketchTool::MidpointLine),
        GuiSketchTool::Circle => Some(GuiSketchTool::ThreePointCircle),
        GuiSketchTool::CenterPointArc => Some(GuiSketchTool::ThreePointArc),
        GuiSketchTool::ThreePointRectangle => Some(GuiSketchTool::ThreePointCenterRectangle),
        GuiSketchTool::SlotCenterToCenter => Some(GuiSketchTool::SlotOverall),
        GuiSketchTool::Fillet => Some(GuiSketchTool::Chamfer),
        GuiSketchTool::Text => Some(GuiSketchTool::GeometryText),
        _ => None,
    }
}

fn flyout_button_size(
    appearance: crate::ribbon_command_layout::RibbonAppearance,
    has_alternate: bool,
) -> [f32; 2] {
    match appearance {
        crate::ribbon_command_layout::RibbonAppearance::Normal if has_alternate => {
            ribbon_split::primary_size([108., 20.])
        }
        crate::ribbon_command_layout::RibbonAppearance::Normal => [108., 20.],
        _ => appearance.cell(0).1,
    }
}

fn circular_tool_menu(
    ui: &Ui,
    state: &GuiCommandState,
    actions: &mut Vec<GuiShellAction>,
    [primary, alternate]: [GuiSketchTool; 2],
    icons: &crate::icons::GuiRibbonIcons,
    height: f32,
) {
    let identity = format!("##{:?}-choices", primary);
    let enabled = GuiShellAction::PlaceSketchTool(primary).dispatchable(state);
    let disabled = ui.begin_disabled(!enabled);
    if ribbon_split::trigger(ui, icons, &identity, height) && enabled {
        ui.open_popup(&identity);
    }
    drop(disabled);
    let mut choices = vec![primary, alternate];
    choices.extend_from_slice(extra_flyout_tools(primary));
    circular_tool_choices(ui, state, actions, &identity, &choices);
}

const RECT_EXTRA_TOOLS: &[GuiSketchTool] = &[
    GuiSketchTool::Polygon,
    GuiSketchTool::SlotCenterToCenter,
    GuiSketchTool::SlotOverall,
    GuiSketchTool::SlotCenterPoint,
    GuiSketchTool::SlotArc,
    GuiSketchTool::SlotCenterPointArc,
];

fn extra_flyout_tools(primary: GuiSketchTool) -> &'static [GuiSketchTool] {
    use GuiSketchTool as T;
    match primary {
        T::Line => &[
            T::SplineInterpolation,
            T::SplineControlVertex,
            T::BridgeCurve,
        ],
        T::Circle => &[T::TangentCircle, T::Ellipse],
        T::CenterPointArc => &[T::TangentArc],
        T::SlotCenterToCenter => &[T::SlotCenterPoint, T::SlotArc, T::SlotCenterPointArc],
        T::ThreePointRectangle => RECT_EXTRA_TOOLS,
        _ => &[],
    }
}

fn circular_tool_choices(
    ui: &Ui,
    state: &GuiCommandState,
    actions: &mut Vec<GuiShellAction>,
    identity: &str,
    choices: &[GuiSketchTool],
) {
    let Some(_popup) = ui.popup_menu(identity) else {
        return;
    };
    for &choice in choices {
        let action = GuiShellAction::PlaceSketchTool(choice);
        if !action.dispatchable(state) {
            return ui.close_current_popup();
        }
        if ui.menu_row(choice.menu_label()) {
            actions.push(action);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{GuiCommandState, GuiSketchTool, button_tool};

    #[test]
    fn only_the_circle_button_starts_the_last_circle() {
        let mut state = GuiCommandState::default();
        let circle = GuiSketchTool::Circle;
        assert_eq!(button_tool(&state, circle), circle);
        state.last_circle_tool = Some(GuiSketchTool::TangentCircle);
        assert_eq!(button_tool(&state, circle), GuiSketchTool::TangentCircle);
        assert_eq!(
            button_tool(&state, GuiSketchTool::Line),
            GuiSketchTool::Line
        );
    }
}
