// SPDX-License-Identifier: GPL-2.0-only
//! Document-specific ribbon controls share icon layout without changing their actions.
use super::*;
use crate::icons::IconGlyph as Glyph;
#[path = "drawing_panels.rs"]
mod drawing_panels;

pub(super) type PanelEnv<'a, 'b> = (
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
    match panel {
        RibbonPanel::Component => component((ui, origin, state, owners, actions)),
        RibbonPanel::AssemblePosition => assemble_position((ui, origin, state, owners, actions)),
        RibbonPanel::AssembleRelationships => {
            assemble_relationships((ui, origin, state, owners, actions))
        }
        RibbonPanel::AssembleManage => assemble_manage((ui, origin, state, owners, actions)),
        RibbonPanel::AssemblyPattern => assembly_pattern((ui, origin, state, owners, actions)),
        RibbonPanel::AssembleWorkFeatures => {
            assemble_work_features((ui, origin, state, owners, actions))
        }
        RibbonPanel::AssembleAppearance => single_command_button(
            ui,
            origin,
            owners.icons,
            "Finish",
            GuiShellAction::Finish(crate::GuiFinishAction::Open),
            state,
            actions,
        ),
        RibbonPanel::AssembleSimplification => single_command_button(
            ui,
            origin,
            owners.icons,
            "Simplify",
            GuiShellAction::Simplify(crate::GuiSimplifyAction::Open),
            state,
            actions,
        ),
        RibbonPanel::DrawingViews => drawing_panels::drawing_views(ui, origin, state, owners),
        RibbonPanel::DrawingModify => {
            drawing_panels::drawing_modify((ui, origin, state, owners, actions))
        }
        RibbonPanel::DrawingSketch => drawing_panels::drawing_sketch(ui, state, owners),
        RibbonPanel::DrawingSheets => drawing_panels::drawing_sheets(ui, state, owners, actions),
        RibbonPanel::AnnotateDimension => {
            drawing_panels::annotate_dimension((ui, origin, state, owners, actions))
        }
        RibbonPanel::AnnotateText => drawing_panels::annotate_text(ui, origin, state, owners),
        RibbonPanel::AnnotateTable => drawing_panels::annotate_table(ui, origin, state, owners),
        RibbonPanel::PresentationModel => {
            let size = owners.icons.appearance.single_cell();
            if owners
                .icons
                .button(ui, "Insert Model", Glyph::InsertModel, size)
            {
                owners.workspaces.request_insert();
            }
        }
        RibbonPanel::ManageAuthor => manage_author(ui, origin, state, owners, actions),
        _ => return unavailable(ui, panel, origin, owners.icons),
    }
    true
}
fn component((ui, origin, state, owners, actions): PanelEnv<'_, '_>) {
    let icons = owners.icons;
    if state.active_express() {
        if let Some(id) = state.document {
            crate::chrome::command_control(
                ui,
                "Load Full",
                GuiShellAction::LoadFullDocument(id),
                state,
                actions,
                || {
                    icons.button(
                        ui,
                        "Load Full",
                        Glyph::InsertModel,
                        icons.appearance.single_cell(),
                    )
                },
            );
        }
        return;
    }
    let (position, size) = icons.appearance.cell(0);
    icons.cursor(ui, origin, position);
    let disabled = ui.begin_disabled(owners.home_active || state.transaction_open);
    if icons.button(ui, "Place", Glyph::PlaceComponent, size) {
        owners.workspaces.request_assembly_place();
    }
    drop(disabled);
    let (position, size) = icons.appearance.cell(1);
    icons.cursor(ui, origin, position);
    let create_action = GuiShellAction::AssemblyInPlace(crate::GuiAssemblyInPlaceAction::Open);
    let disabled = ui.begin_disabled(owners.home_active || !create_action.enabled(state));
    if icons.button(ui, "Create", Glyph::CreateInPlaceComponent, size) {
        actions.push(create_action);
    }
    drop(disabled);
}
fn assemble_position((ui, origin, state, owners, actions): PanelEnv<'_, '_>) {
    let icons = owners.icons;
    let (position, size) = icons.appearance.cell(0);
    icons.cursor(ui, origin, position);
    let action = GuiShellAction::AssemblyPlacement(crate::GuiAssemblyPlacementAction::FreeMove(
        crate::GuiAssemblyFreeMoveAction::Start,
    ));
    let active = state.assembly_free_move.is_some();
    let _highlight = active.then(|| {
        ui.push_style_color(
            imgui::StyleColor::Button,
            ui.style_color(imgui::StyleColor::ButtonActive),
        )
    });
    let disabled = ui.begin_disabled(owners.home_active || !action.enabled(state));
    if icons.button(ui, "Free Move", Glyph::FreeMove, size) {
        actions.push(action);
    }
    if ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED) {
        ui.tooltip_text(crate::assembly_free_move::FREE_MOVE_TOOLTIP);
    }
    drop(disabled);

    let (position, size) = icons.appearance.cell(1);
    icons.cursor(ui, origin, position);
    let disabled = ui.begin_disabled(true);
    icons.button(ui, "Free Rotate", Glyph::MoveBodies, size);
    unavailable_tooltip(ui);
    drop(disabled);
}
fn assemble_relationships((ui, origin, state, owners, actions): PanelEnv<'_, '_>) {
    let icons = owners.icons;
    let pair = state
        .document
        .zip(state.browser.as_ref())
        .and_then(|(doc, browser)| {
            let [first, second, ..] = browser.occurrences.as_slice() else {
                return None;
            };
            Some((doc, first.path.clone(), second.path.clone()))
        });
    let (position, size) = icons.appearance.cell(0);
    icons.cursor(ui, origin, position);
    let enabled = !owners.home_active && !state.transaction_open && pair.is_some();
    let disabled = ui.begin_disabled(!enabled);
    if icons.button(ui, "Rigid", Glyph::ConstraintScope, size)
        && let Some((document, first, second)) = pair
    {
        actions.push(GuiShellAction::BrowserChoice {
            document,
            choice: crate::GuiBrowserChoice::AddRigidRelationship { first, second },
        });
    }
    drop(disabled);
    let (position, size) = icons.appearance.cell(1);
    icons.cursor(ui, origin, position);
    let constrain_enabled =
        !owners.home_active && !state.transaction_open && state.document.is_some();
    let disabled = ui.begin_disabled(!constrain_enabled);
    if icons.button(ui, "Constrain", Glyph::Coincident, size) {
        actions.push(GuiShellAction::AssemblyConstraint(
            crate::GuiAssemblyConstraintAction::OpenPlace,
        ));
    }
    drop(disabled);
    let (position, size) = icons.appearance.cell(2);
    icons.cursor(ui, origin, position);
    let disabled = ui.begin_disabled(!constrain_enabled);
    if icons.button(ui, "Joint", Glyph::ConstraintScope, size) {
        actions.push(GuiShellAction::AssemblyJoint(Box::new(
            crate::GuiAssemblyJointAction::OpenPlace,
        )));
    }
    let joint_tooltip_forced = state
        .assembly_joint
        .as_ref()
        .is_some_and(|j| j.tooltip_hovered);
    if ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED)
        || joint_tooltip_forced
    {
        ui.tooltip(|| {
            ui.text(crate::JOINT_TOOLTIP_TITLE);
            ui.separator();
            ui.text(crate::JOINT_TOOLTIP_BODY_1);
            ui.text(crate::JOINT_TOOLTIP_BODY_2);
            ui.text(crate::JOINT_TOOLTIP_BODY_3);
            ui.text(crate::JOINT_TOOLTIP_ILLUSTRATION);
            ui.separator();
            ui.text_disabled(crate::JOINT_TOOLTIP_FOOTER);
        });
    }
    drop(disabled);
}
fn assemble_work_features((ui, origin, state, owners, actions): PanelEnv<'_, '_>) {
    let icons = owners.icons;
    let can_act = !owners.home_active && !state.transaction_open && state.document.is_some();
    if cell_icon_button(ui, origin, icons, 0, "Plane", Glyph::WorkPlane, !can_act) {
        actions.push(GuiShellAction::AssemblyConstraint(
            crate::GuiAssemblyConstraintAction::AddWorkPlane {
                base_plane: "YZ Plane".into(),
                offset_mm: 0.0,
            },
        ));
    }
    for (index, (label, glyph)) in [
        (1, ("Axis", Glyph::WorkAxis)),
        (2, ("Point", Glyph::WorkPoint)),
    ] {
        let (position, size) = icons.appearance.cell(index);
        icons.cursor(ui, origin, position);
        let disabled = ui.begin_disabled(true);
        icons.button(ui, label, glyph, size);
        unavailable_tooltip(ui);
        drop(disabled);
    }
    let ucs_action = GuiShellAction::Ucs(crate::GuiUcsAction::CreateAt {
        origin: [0.0; 3],
        x_dir: [1.0, 0.0, 0.0],
        y_dir: [0.0, 1.0, 0.0],
    });
    if cell_icon_button(
        ui,
        origin,
        icons,
        3,
        "UCS",
        Glyph::WorkCoordinateSystem,
        !ucs_action.enabled(state),
    ) {
        actions.push(ucs_action);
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

fn cell_command_button(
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

fn single_command_button(
    ui: &Ui,
    origin: [f32; 2],
    icons: &crate::icons::GuiRibbonIcons,
    label: &str,
    action: GuiShellAction,
    state: &GuiCommandState,
    actions: &mut Vec<GuiShellAction>,
) {
    let size = icons.appearance.single_cell();
    icons.cursor(ui, origin, [0., 0.]);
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
    cell_command_button(
        ui,
        origin,
        icons,
        (0, "Pattern"),
        GuiShellAction::AssemblyPattern(crate::GuiAssemblyPatternAction::Open),
        state,
        actions,
    );
    cell_command_button(
        ui,
        origin,
        icons,
        (1, "Mirror"),
        GuiShellAction::AssemblyMirror(crate::GuiAssemblyMirrorAction::Open),
        state,
        actions,
    );
    let action = GuiShellAction::CopyComponents(crate::GuiCopyComponentsAction::Open);
    if cell_icon_button(
        ui,
        origin,
        icons,
        2,
        "Copy",
        Glyph::Copy,
        owners.home_active || !action.enabled(state),
    ) {
        actions.push(action);
    }
}
fn unavailable(
    ui: &Ui,
    panel: RibbonPanel,
    origin: [f32; 2],
    icons: &crate::icons::GuiRibbonIcons,
) -> bool {
    let entries: &[(&str, Option<Glyph>)] = match panel {
        RibbonPanel::SheetMetalTools => &[
            ("Face", Some(Glyph::SheetFlange)),
            ("Flange", Some(Glyph::SheetFlange)),
            ("Flat Pattern", Some(Glyph::SheetUnfold)),
        ],
        RibbonPanel::DrawingSheets => &[("New Sheet", Some(Glyph::DrawingSheet))],
        RibbonPanel::AnnotateSymbols => &[
            ("Surface", Some(Glyph::DrawingSurface)),
            ("Weld", Some(Glyph::DrawingWeld)),
        ],
        RibbonPanel::PartNotes => &[
            ("General Note", Some(Glyph::Annotation)),
            ("Leader Note", Some(Glyph::Annotation)),
        ],
        RibbonPanel::ManageStyles => &[("Styles Editor", Some(Glyph::AppearanceBrowser))],
        RibbonPanel::ManagePointCloud => &[("Attach", Some(Glyph::Point))],
        RibbonPanel::ManageLayout => &[("Make Components", Some(Glyph::NewAssembly))],
        RibbonPanel::ManageRules => &[("Add Rule", Some(Glyph::Parameters))],
        RibbonPanel::ManageContentCenter => &[("Editor", Some(Glyph::InsertModel))],
        _ => return false,
    };
    if let [(label, glyph)] = entries {
        icons.cursor(ui, origin, [0., 0.]);
        muted::muted_command(
            ui,
            label,
            NOT_PORTED,
            icons,
            *glyph,
            false,
            icons.appearance.single_cell(),
        );
    } else {
        muted_icon_commands(ui, origin, icons, entries, false);
    }
    true
}

fn manage_author(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    owners: &mut crate::ribbon_panels::RibbonPanelOwners<'_>,
    actions: &mut Vec<GuiShellAction>,
) {
    cell_command_button(
        ui,
        origin,
        owners.icons,
        (0, "iMate"),
        GuiShellAction::IMate(crate::GuiIMateAction::Open),
        state,
        actions,
    );
    cell_command_button(
        ui,
        origin,
        owners.icons,
        (1, "Export Objects"),
        GuiShellAction::ExportObjects(crate::GuiExportObjectsAction::Open),
        state,
        actions,
    );
    let (position, size) = owners.icons.appearance.cell(2);
    owners.icons.cursor(ui, origin, position);
    let action = GuiShellAction::Ipart(crate::GuiIpartAction::Open);
    crate::chrome::command_control(ui, "Create iPart", action, state, actions, || {
        owners
            .icons
            .button(ui, "Create iPart", Glyph::NewPart, size)
    });
    cell_command_button(
        ui,
        origin,
        owners.icons,
        (3, "Extract iFeature"),
        GuiShellAction::ExtractIFeature(crate::GuiExtractIFeatureAction::Open),
        state,
        actions,
    );
    super::factory_scope::draw(ui, origin, state, owners.icons, actions);
}

fn unavailable_tooltip(ui: &Ui) {
    if ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED) {
        ui.tooltip_text(NOT_PORTED);
    }
}
