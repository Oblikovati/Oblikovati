// SPDX-License-Identifier: GPL-2.0-only
//! Available profiles in the canvas menu editor.
use crate::GuiAuthoringContext;
use crate::accessible_controls::AccessibleControls;
use imgui::{ComboBoxFlags, Ui};
use oblikovati_api::types::{self, Environment};

const CHOICES: [(&str, Option<Environment>); 7] = [
    ("2D Sketch", Some(types::SKETCH_ENVIRONMENT)),
    ("3D Sketch", Some(types::SKETCH3_D_ENVIRONMENT)),
    ("Assembly", None),
    ("Drawing", None),
    ("Part", Some(types::BASE_ENVIRONMENT)),
    ("Presentation", None),
    ("Sheet Metal", None),
];

const SKETCH_SUB_ENVIRONMENTS: &[&str] = &[
    "Arc",
    "Circle",
    "Constraint Glyphs",
    "Ctrl + Right Click Menu",
    "Dimension",
    "Ellipse",
    "Equation Curve",
    "Line",
    "None Selected",
    "Point",
    "Projected Geometry",
    "Sketch Block",
    "Sketch Pattern",
    "Spline",
    "Text",
];

const SKETCH_3D_SUB_ENVIRONMENTS: &[&str] = &[
    "3D Line, 3D Arc",
    "3D Point",
    "Ctrl + Right Click Menu",
    "Equation Curve",
    "Helical Curve",
    "None Selected",
    "Projected Curves",
    "Spline",
];

pub(super) fn for_context(context: GuiAuthoringContext) -> Environment {
    if context == GuiAuthoringContext::Part {
        types::BASE_ENVIRONMENT
    } else {
        types::SKETCH_ENVIRONMENT
    }
}

pub(super) fn selector(ui: &Ui, selected: &mut Environment) -> bool {
    let preview = CHOICES
        .iter()
        .find_map(|(label, choice)| (*choice == Some(*selected)).then_some(*label))
        .unwrap_or("2D Sketch");
    ui.set_next_item_width(190.);
    let Some(_menu) = ui.drop_list("Environment", preview).open() else {
        return false;
    };
    draw_environment_choices(ui, selected);
    true
}

fn draw_environment_choices(ui: &Ui, selected: &mut Environment) {
    for (label, choice) in CHOICES {
        let row = ui
            .choice_row_config(label)
            .selected(choice == Some(*selected))
            .disabled(choice.is_none());
        if row.build()
            && let Some(choice) = choice
        {
            *selected = choice;
        }
        disabled_tip(
            ui,
            choice.is_none(),
            "This marking menu is unavailable in this build.",
        );
    }
}

pub(super) fn sub_environment_selector(ui: &Ui, environment: Environment) -> bool {
    let choices = match environment {
        types::SKETCH_ENVIRONMENT => SKETCH_SUB_ENVIRONMENTS,
        types::SKETCH3_D_ENVIRONMENT => SKETCH_3D_SUB_ENVIRONMENTS,
        _ => &[],
    };
    let _disabled = ui.begin_disabled(choices.is_empty());
    ui.set_next_item_width(190.);
    let list = ui
        .drop_list("Sub-Environment", "None Selected")
        .flags(ComboBoxFlags::HEIGHT_LARGEST);
    let Some(_menu) = list.open() else {
        return false;
    };
    draw_sub_environment_choices(ui, choices);
    true
}

fn draw_sub_environment_choices(ui: &Ui, choices: &[&str]) {
    for &label in choices {
        let selected = label == "None Selected";
        ui.choice_row_config(label)
            .selected(selected)
            .disabled(!selected)
            .build();
        disabled_tip(
            ui,
            !selected,
            "This sub-environment has no editable marking menu.",
        );
    }
}

fn disabled_tip(ui: &Ui, disabled: bool, text: &str) {
    if disabled && ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED) {
        ui.tip_text(text);
    }
}
