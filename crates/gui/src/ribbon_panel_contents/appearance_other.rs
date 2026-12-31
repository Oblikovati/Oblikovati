// SPDX-License-Identifier: GPL-2.0-only
//! Document-specific ribbon controls share icon layout without changing their actions.
use super::*;
use crate::accessible_controls::AccessibleControls;
use crate::declarative::ribbon::assembly_features;
use crate::icons::IconGlyph as Glyph;
#[path = "drawing_panels.rs"]
mod drawing_panels;

pub(crate) type PanelEnv<'a, 'b> = (
    &'a Ui,
    [f32; 2],
    &'a GuiCommandState,
    &'a mut crate::ribbon_panels::RibbonPanelOwners<'b>,
    &'a mut Vec<GuiShellAction>,
);

pub(super) fn draw(
    ui: &Ui,
    panel: RibbonPanel,
    origin: [f32; 2],
    state: &GuiCommandState,
    owners: &mut crate::ribbon_panels::RibbonPanelOwners<'_>,
    actions: &mut Vec<GuiShellAction>,
) -> bool {
    draw_assembly_panel(panel, (ui, origin, state, owners, actions))
        || draw_drawing_panel(panel, (ui, origin, state, owners, actions))
        || draw_misc_panel(panel, (ui, origin, state, owners, actions))
}

fn draw_assembly_panel(panel: RibbonPanel, env: PanelEnv<'_, '_>) -> bool {
    match panel {
        RibbonPanel::Component => component(env),
        RibbonPanel::AssemblePosition => assemble_position(env),
        RibbonPanel::AssembleRelationships => assemble_relationships(env),
        RibbonPanel::AssembleManage => assemble_manage(env),
        RibbonPanel::AssemblyPattern => assembly_pattern(env),
        RibbonPanel::AssembleFeatures => assembly_features::draw(env),
        RibbonPanel::AssembleWorkFeatures => assemble_work_features(env),
        RibbonPanel::AssembleAppearance => single_cmd(env, "Finish", "Modify.Finish"),
        RibbonPanel::AssembleSimplification => single_cmd(env, "Simplify", "Assembly.Simplify"),
        _ => return false,
    }
    true
}

fn draw_drawing_panel(panel: RibbonPanel, env: PanelEnv<'_, '_>) -> bool {
    match panel {
        RibbonPanel::DrawingViews => drawing_panels::drawing_views(env),
        RibbonPanel::DrawingModify => drawing_panels::drawing_modify(env),
        RibbonPanel::DrawingSketch => drawing_panels::drawing_sketch(env),
        RibbonPanel::DrawingSheets => drawing_panels::drawing_sheets(env),
        RibbonPanel::AnnotateDimension => drawing_panels::annotate_dimension(env),
        RibbonPanel::AnnotateText => drawing_panels::annotate_text(env),
        RibbonPanel::AnnotateTable => drawing_panels::annotate_table(env),
        _ => return false,
    }
    true
}

fn draw_misc_panel(panel: RibbonPanel, env: PanelEnv<'_, '_>) -> bool {
    let (ui, origin, state, owners, actions) = env;
    match panel {
        RibbonPanel::PresentationModel => draw_presentation_model(ui, owners.icons, actions),
        RibbonPanel::ManagePointCloud => single_cmd(
            (ui, origin, state, owners, actions),
            "Attach",
            "Shell.AttachPointCloud",
        ),
        RibbonPanel::ManageCleanUp => single_cmd(
            (ui, origin, state, owners, actions),
            "Delete Locators",
            "Inspect.DeleteLocators",
        ),
        RibbonPanel::ManageAuthor => manage_author((ui, origin, state, owners, actions)),
        _ => return unavailable(ui, panel, origin, owners.icons),
    }
    true
}

fn single_cmd(
    (ui, origin, state, owners, actions): PanelEnv<'_, '_>,
    label: &str,
    cmd: &'static str,
) {
    let size = owners.icons.appearance.single_cell();
    owners.icons.cursor(ui, origin, [0., 0.]);
    owners.icons.command_button(
        ui,
        label,
        GuiShellAction::Command(cmd),
        state,
        size,
        actions,
    );
}

fn draw_presentation_model(
    ui: &Ui,
    icons: &crate::icons::GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    let size = icons.appearance.single_cell();
    if icons.button(ui, "Insert Model", Glyph::InsertModel, size) {
        actions.push(GuiShellAction::Command("Presentation.InsertModel"));
    }
}

fn component((ui, origin, state, owners, actions): PanelEnv<'_, '_>) {
    let icons = owners.icons;
    if state.active_express() {
        return draw_load_full_component(ui, state, icons, actions);
    }
    let place_dis = owners.home_active || state.transaction_open;
    let place = (0, "Place", Glyph::PlaceComponent, place_dis);
    if draw_cell_icon(ui, origin, icons, place) {
        actions.push(GuiShellAction::Command("Assembly.Place"));
    }
    let create = GuiShellAction::Command("Assembly.CreateInPlace");
    let create_dis = owners.home_active || !create.enabled(state);
    let item = (1, "Create", Glyph::CreateInPlaceComponent, create_dis);
    if draw_cell_icon(ui, origin, icons, item) {
        actions.push(create);
    }
}

fn draw_cell_icon(
    ui: &Ui,
    origin: [f32; 2],
    icons: &crate::icons::GuiRibbonIcons,
    (index, label, glyph, disabled): (usize, &str, Glyph, bool),
) -> bool {
    cell_icon_button(ui, origin, icons, index, label, glyph, disabled)
}

fn draw_load_full_component(
    ui: &Ui,
    state: &GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(id) = state.document else {
        return;
    };
    let size = icons.appearance.single_cell();
    crate::chrome::command_control(
        ui,
        "Load Full",
        GuiShellAction::LoadFullDocument(id),
        state,
        actions,
        || icons.button(ui, "Load Full", Glyph::InsertModel, size),
    );
}
fn assemble_position((ui, origin, state, owners, actions): PanelEnv<'_, '_>) {
    let icons = owners.icons;
    let (position, size) = icons.appearance.cell(0);
    icons.cursor(ui, origin, position);
    let action = GuiShellAction::Command("Assembly.FreeMove");
    let disabled = ui.begin_disabled(owners.home_active || !action.enabled(state));
    actions.extend(free_move_button::draw(ui, state, icons, size));
    drop(disabled);

    let (position, size) = icons.appearance.cell(1);
    icons.cursor(ui, origin, position);
    let disabled = ui.begin_disabled(true);
    icons.button(ui, "Free Rotate", Glyph::MoveBodies, size);
    unavailable_tooltip(ui);
    drop(disabled);
}
const RELATIONSHIP_CMDS: [(usize, &str, Glyph, &str); 2] = [
    (1, "Constrain", Glyph::Coincident, "Assembly.Constraint"),
    (2, "Joint", Glyph::ConstraintScope, "Assembly.Joint"),
];

fn assemble_relationships((ui, origin, state, owners, actions): PanelEnv<'_, '_>) {
    let icons = owners.icons;
    let pair = rigid_pair(state);
    let r_dis = owners.home_active || state.transaction_open || pair.is_none();
    let item = (0, "Rigid", Glyph::ConstraintScope, r_dis);
    if draw_cell_icon(ui, origin, icons, item)
        && let Some((document, first, second)) = pair
    {
        let choice = crate::GuiBrowserChoice::AddRigidRelationship { first, second };
        actions.push(GuiShellAction::BrowserChoice { document, choice });
    }
    let dis = owners.home_active || state.transaction_open || state.document.is_none();
    for (i, lbl, g, cmd) in RELATIONSHIP_CMDS {
        if draw_cell_icon(ui, origin, icons, (i, lbl, g, dis)) {
            actions.push(GuiShellAction::Command(cmd));
        }
        crate::icons::show_help_of(ui, cmd);
    }
}

type RigidPair = (u64, Vec<(u64, u64, usize)>, Vec<(u64, u64, usize)>);

fn rigid_pair(state: &GuiCommandState) -> Option<RigidPair> {
    let (doc, browser) = state.document.zip(state.browser.as_ref())?;
    let [first, second, ..] = browser.occurrences.as_slice() else {
        return None;
    };
    Some((doc, first.path.clone(), second.path.clone()))
}

fn assemble_work_features((ui, origin, state, owners, actions): PanelEnv<'_, '_>) {
    let icons = owners.icons;
    let can_act = !owners.home_active && !state.transaction_open && state.document.is_some();
    if draw_cell_icon(ui, origin, icons, (0, "Plane", Glyph::WorkPlane, !can_act)) {
        actions.push(GuiShellAction::Command("Work.Plane"));
    }
    for (index, label, glyph) in [(1, "Axis", Glyph::WorkAxis), (2, "Point", Glyph::WorkPoint)] {
        draw_cell_icon(ui, origin, icons, (index, label, glyph, true));
        unavailable_tooltip(ui);
    }
    let ucs = GuiShellAction::Command("Work.UCS");
    let item = (3, "UCS", Glyph::WorkCoordinateSystem, !ucs.enabled(state));
    if draw_cell_icon(ui, origin, icons, item) {
        actions.push(ucs);
    }
}
pub(super) fn cell_icon_button(
    ui: &Ui,
    origin: [f32; 2],
    icons: &crate::icons::GuiRibbonIcons,
    index: usize,
    label: &str,
    glyph: Glyph,
    disabled: bool,
) -> bool {
    let (position, size) = icons.appearance.cell(index);
    icons.cursor(ui, origin, position);
    let _dis = ui.begin_disabled(disabled);
    icons.button(ui, label, glyph, size)
}

pub(crate) fn cell_command_button(
    ui: &Ui,
    origin: [f32; 2],
    icons: &crate::icons::GuiRibbonIcons,
    (index, label): (usize, &str),
    action: GuiShellAction,
    state: &GuiCommandState,
    actions: &mut Vec<GuiShellAction>,
) {
    let (position, size) = icons.appearance.cell(index);
    icons.cursor(ui, origin, position);
    icons.command_button(ui, label, action, state, size, actions);
}

fn assemble_manage((ui, origin, state, owners, actions): PanelEnv<'_, '_>) {
    let icons = owners.icons;
    let size = icons.appearance.single_cell();
    icons.cursor(ui, origin, [0., 0.]);
    crate::chrome::command_control(
        ui,
        "Bill of Materials",
        GuiShellAction::OpenAssemblyBom,
        state,
        actions,
        || icons.button(ui, "Bill of Materials", Glyph::BillOfMaterials, size),
    );
}

fn assembly_pattern((ui, origin, state, owners, actions): PanelEnv<'_, '_>) {
    let icons = owners.icons;
    let cmds = [
        (0, "Pattern", "Assembly.Pattern"),
        (1, "Mirror", "Assembly.Mirror"),
    ];
    for (idx, label, cmd) in cmds {
        let act = GuiShellAction::Command(cmd);
        cell_command_button(ui, origin, icons, (idx, label), act, state, actions);
    }
    let copy = GuiShellAction::Command("Assembly.CopyComponents");
    let dis = owners.home_active || !copy.enabled(state);
    if cell_icon_button(ui, origin, icons, 2, "Copy", Glyph::Copy, dis) {
        actions.push(copy);
    }
}
type UnavailableEntry = (&'static str, Option<Glyph>);

const UNAVAILABLE_PANEL_ENTRIES: &[(RibbonPanel, &[UnavailableEntry])] = &[
    (
        RibbonPanel::SheetMetalTools,
        &[
            ("Face", Some(Glyph::SheetFlange)),
            ("Flange", Some(Glyph::SheetFlange)),
            ("Flat Pattern", Some(Glyph::SheetUnfold)),
        ],
    ),
    (
        RibbonPanel::DrawingSheets,
        &[("New Sheet", Some(Glyph::DrawingSheet))],
    ),
    (
        RibbonPanel::AnnotateSymbols,
        &[
            ("Surface", Some(Glyph::DrawingSurface)),
            ("Weld", Some(Glyph::DrawingWeld)),
        ],
    ),
    (
        RibbonPanel::PartNotes,
        &[
            ("General Note", Some(Glyph::Annotation)),
            ("Leader Note", Some(Glyph::Annotation)),
        ],
    ),
    (
        RibbonPanel::ManageStyles,
        &[("Styles Editor", Some(Glyph::AppearanceBrowser))],
    ),
    (
        RibbonPanel::ManageLayout,
        &[("Make Components", Some(Glyph::NewAssembly))],
    ),
    (
        RibbonPanel::ManageRules,
        &[("Add Rule", Some(Glyph::Parameters))],
    ),
    (
        RibbonPanel::ManageContentCenter,
        &[("Editor", Some(Glyph::InsertModel))],
    ),
];
fn unavailable_entries(panel: RibbonPanel) -> Option<&'static [(&'static str, Option<Glyph>)]> {
    UNAVAILABLE_PANEL_ENTRIES
        .iter()
        .find_map(|&(kind, entries)| (kind == panel).then_some(entries))
}
fn unavailable(
    ui: &Ui,
    panel: RibbonPanel,
    origin: [f32; 2],
    icons: &crate::icons::GuiRibbonIcons,
) -> bool {
    let Some(entries) = unavailable_entries(panel) else {
        return false;
    };
    if let [(label, glyph)] = entries {
        icons.cursor(ui, origin, [0., 0.]);
        let size = icons.appearance.single_cell();
        muted::muted_command(ui, label, NOT_PORTED, icons, *glyph, false, size);
    } else {
        muted_icon_commands(ui, origin, icons, entries, false);
    }
    true
}

fn manage_author((ui, origin, state, owners, actions): PanelEnv<'_, '_>) {
    let icons = owners.icons;
    for (idx, label, cmd) in [
        (0, "iMate", "Manage.IMate"),
        (1, "Export Objects", "Manage.ExportObjects"),
        (3, "Extract iFeature", "Manage.ExtractIFeature"),
    ] {
        let act = GuiShellAction::Command(cmd);
        cell_command_button(ui, origin, icons, (idx, label), act, state, actions);
    }
    let (pos, size) = icons.appearance.cell(2);
    icons.cursor(ui, origin, pos);
    let act = GuiShellAction::Command("Manage.CreateIPart");
    crate::chrome::command_control(ui, "Create iPart", act, state, actions, || {
        icons.button(ui, "Create iPart", Glyph::NewPart, size)
    });
    super::factory_scope::draw(ui, origin, state, icons, actions);
}

fn unavailable_tooltip(ui: &Ui) {
    if ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED) {
        ui.tip_text(NOT_PORTED);
    }
}
