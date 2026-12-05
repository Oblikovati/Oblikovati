// SPDX-License-Identifier: GPL-2.0-only
//! Canonical default command descriptors and `CreateCommandArgs` conversion helpers.

use super::CommandDescriptor;
use oblikovati_api::{
    types::{
        ASSEMBLY_RIBBON, BASE_ENVIRONMENT, DRAWING_RIBBON, Environment, LARGE_ICON_BUTTON,
        PART_RIBBON, SKETCH_ENVIRONMENT,
    },
    wire::CreateCommandArgs,
};

const CANONICAL_SEEDS: &[(&str, &str, &str, &str, &str, Environment)] = &[
    (
        "Sketch.Line",
        "Line",
        "Sketch",
        "Create",
        "L",
        SKETCH_ENVIRONMENT,
    ),
    (
        "Create.Extrude",
        "Extrude",
        "3D Model",
        "Create",
        "E",
        BASE_ENVIRONMENT,
    ),
    (
        "Create.Revolve",
        "Revolve",
        "3D Model",
        "Create",
        "R",
        BASE_ENVIRONMENT,
    ),
    (
        "Modify.Fillet",
        "Fillet",
        "3D Model",
        "Modify",
        "F",
        BASE_ENVIRONMENT,
    ),
    (
        "View.Home",
        "Home View",
        "View",
        "Navigate",
        "HOME",
        BASE_ENVIRONMENT,
    ),
    (
        "View.Pan",
        "Pan",
        "View",
        "Navigate",
        "PAN",
        BASE_ENVIRONMENT,
    ),
    (
        "View.Zoom",
        "Zoom",
        "View",
        "Navigate",
        "ZOOM",
        BASE_ENVIRONMENT,
    ),
    (
        "View.Orbit",
        "Orbit",
        "View",
        "Navigate",
        "ORBIT",
        BASE_ENVIRONMENT,
    ),
    (
        "View.Previous",
        "Previous View",
        "View",
        "Navigate",
        "PREV",
        BASE_ENVIRONMENT,
    ),
    (
        "Edit.Undo",
        "Undo",
        "Quick Access",
        "History",
        "U",
        BASE_ENVIRONMENT,
    ),
    (
        "Edit.Redo",
        "Redo",
        "Quick Access",
        "History",
        "REDO",
        BASE_ENVIRONMENT,
    ),
    (
        "File.Save",
        "Save",
        "File",
        "Document",
        "SAVE",
        BASE_ENVIRONMENT,
    ),
];

pub(super) fn canonical_default_descriptors() -> Vec<CommandDescriptor> {
    let mut list: Vec<CommandDescriptor> = CANONICAL_SEEDS
        .iter()
        .map(|&(id, name, tab, category, alias, env)| seed(id, name, tab, category, alias, env))
        .collect();
    for desc in &mut list[4..] {
        desc.ribbons = vec![PART_RIBBON, ASSEMBLY_RIBBON, DRAWING_RIBBON];
    }
    list[0].button_style = LARGE_ICON_BUTTON;
    list[1].button_style = LARGE_ICON_BUTTON;
    list
}

fn seed(
    id: &str,
    name: &str,
    tab: &str,
    category: &str,
    alias: &str,
    env: Environment,
) -> CommandDescriptor {
    let mut d = CommandDescriptor::builtin(id, name);
    d.tab = tab.into();
    d.category = category.into();
    d.alias = alias.into();
    d.environment = env;
    d.ribbon = PART_RIBBON;
    d.tooltip_title = name.into();
    d
}

pub(super) fn descriptor_from_create_args(args: &CreateCommandArgs) -> CommandDescriptor {
    let mut d = CommandDescriptor::builtin(&args.id, &args.display_name);
    d.ribbon = args.ribbon.clone();
    d.ribbons = args.ribbons.clone().unwrap_or_default();
    d.tab = args.tab.clone();
    d.category = args.category.clone();
    d.kind = args.kind;
    d.button_style = args.button_style;
    d.placement = args.placement;
    d.environment = args.environment;
    d.environment_id = args.environment_id.clone();
    d.alias = args.alias.clone();
    d.items = args.items.clone().unwrap_or_default();
    d.is_addin = true;
    apply_visual_metadata(&mut d, args);
    d
}

fn apply_visual_metadata(d: &mut CommandDescriptor, args: &CreateCommandArgs) {
    d.icon = args.icon.clone();
    d.icon_svg = args.icon_svg.clone();
    d.icon_small_svg = args.icon_small_svg.clone();
    d.tooltip = args.tooltip.clone();
    d.tooltip_title = args.tooltip_title.clone();
    d.tooltip_expanded = args.tooltip_expanded.clone();
}
