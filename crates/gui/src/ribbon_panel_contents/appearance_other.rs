// SPDX-License-Identifier: GPL-2.0-only
//! Document-specific ribbon controls share icon layout without changing their actions.
use super::*;
use crate::icons::IconGlyph as Glyph;

pub(super) fn draw(
    ui: &Ui,
    panel: RibbonPanel,
    origin: [f32; 2],
    state: &GuiCommandState,
    owners: &mut crate::ribbon_panels::RibbonPanelOwners<'_>,
    actions: &mut Vec<GuiShellAction>,
) -> bool {
    match panel {
        RibbonPanel::Component => component(ui, origin, state, owners, actions),
        RibbonPanel::AssemblePosition => assemble_position(ui, origin, owners),
        RibbonPanel::AssembleRelationships => {
            assemble_relationships(ui, origin, state, owners, actions)
        }
        RibbonPanel::AssembleManage => assemble_manage(ui, origin, state, owners, actions),
        RibbonPanel::AssemblyPattern => assembly_pattern(ui, origin, state, owners, actions),
        RibbonPanel::AssembleWorkFeatures => assemble_work_features(ui, origin, owners),
        RibbonPanel::AssembleAppearance => assemble_appearance(ui, origin, state, owners, actions),
        RibbonPanel::AssembleSimplification => {
            assemble_simplification(ui, origin, state, owners, actions)
        }
        RibbonPanel::DrawingViews => drawing_views(ui, origin, state, owners),
        RibbonPanel::DrawingModify => drawing_modify(ui, origin, state, owners, actions),
        RibbonPanel::DrawingSketch => drawing_sketch(ui, state, owners),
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
fn component(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    owners: &mut crate::ribbon_panels::RibbonPanelOwners<'_>,
    actions: &mut Vec<GuiShellAction>,
) {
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
    let disabled = ui.begin_disabled(true);
    icons.button(ui, "Create", Glyph::NewAssembly, size);
    unavailable_tooltip(ui);
    drop(disabled);
}
fn assemble_position(
    ui: &Ui,
    origin: [f32; 2],
    owners: &crate::ribbon_panels::RibbonPanelOwners<'_>,
) {
    let icons = owners.icons;
    for (index, (label, glyph)) in [
        ("Free Move", Glyph::Move),
        ("Free Rotate", Glyph::MoveBodies),
    ]
    .into_iter()
    .enumerate()
    {
        let (position, size) = icons.appearance.cell(index);
        icons.cursor(ui, origin, position);
        let disabled = ui.begin_disabled(true);
        icons.button(ui, label, glyph, size);
        unavailable_tooltip(ui);
        drop(disabled);
    }
}
fn assemble_relationships(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    owners: &crate::ribbon_panels::RibbonPanelOwners<'_>,
    actions: &mut Vec<GuiShellAction>,
) {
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
    let disabled = ui.begin_disabled(true);
    icons.button(ui, "Constrain", Glyph::Coincident, size);
    unavailable_tooltip(ui);
    drop(disabled);
}
fn assemble_work_features(
    ui: &Ui,
    origin: [f32; 2],
    owners: &crate::ribbon_panels::RibbonPanelOwners<'_>,
) {
    let icons = owners.icons;
    for (index, (label, glyph)) in [
        ("Plane", Glyph::WorkPlane),
        ("Axis", Glyph::WorkAxis),
        ("Point", Glyph::WorkPoint),
    ]
    .into_iter()
    .enumerate()
    {
        let (position, size) = icons.appearance.cell(index);
        icons.cursor(ui, origin, position);
        let disabled = ui.begin_disabled(true);
        icons.button(ui, label, glyph, size);
        unavailable_tooltip(ui);
        drop(disabled);
    }
}
fn assemble_appearance(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    owners: &crate::ribbon_panels::RibbonPanelOwners<'_>,
    actions: &mut Vec<GuiShellAction>,
) {
    let icons = owners.icons;
    let size = icons.appearance.single_cell();
    icons.cursor(ui, origin, [0., 0.]);
    icons.command_button(
        ui,
        "Finish",
        GuiShellAction::Finish(crate::GuiFinishAction::Open),
        state,
        size,
        actions,
    );
}
fn assemble_simplification(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    owners: &crate::ribbon_panels::RibbonPanelOwners<'_>,
    actions: &mut Vec<GuiShellAction>,
) {
    let icons = owners.icons;
    let size = icons.appearance.single_cell();
    icons.cursor(ui, origin, [0., 0.]);
    icons.command_button(
        ui,
        "Simplify",
        GuiShellAction::Simplify(crate::GuiSimplifyAction::Open),
        state,
        size,
        actions,
    );
}
fn assemble_manage(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    owners: &mut crate::ribbon_panels::RibbonPanelOwners<'_>,
    actions: &mut Vec<GuiShellAction>,
) {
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

fn assembly_pattern(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    owners: &mut crate::ribbon_panels::RibbonPanelOwners<'_>,
    actions: &mut Vec<GuiShellAction>,
) {
    let icons = owners.icons;
    let (position, size) = icons.appearance.cell(0);
    icons.cursor(ui, origin, position);
    icons.command_button(
        ui,
        "Pattern",
        GuiShellAction::AssemblyPattern(crate::GuiAssemblyPatternAction::Open),
        state,
        size,
        actions,
    );
    let (position, size) = icons.appearance.cell(1);
    icons.cursor(ui, origin, position);
    icons.command_button(
        ui,
        "Mirror",
        GuiShellAction::AssemblyMirror(crate::GuiAssemblyMirrorAction::Open),
        state,
        size,
        actions,
    );
    let (position, size) = icons.appearance.cell(2);
    icons.cursor(ui, origin, position);
    let action = GuiShellAction::CopyComponents(crate::GuiCopyComponentsAction::Open);
    let disabled = ui.begin_disabled(owners.home_active || !action.enabled(state));
    if icons.button(ui, "Copy", Glyph::Copy, size) {
        actions.push(action);
    }
    drop(disabled);
}
fn drawing_views(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    owners: &mut crate::ribbon_panels::RibbonPanelOwners<'_>,
) {
    let icons = owners.icons;
    let (position, size) = icons.appearance.cell(0);
    icons.cursor(ui, origin, position);
    let disabled = ui.begin_disabled(state.transaction_open || state.drawing_updates_deferred);
    if icons.button(ui, "Base View", Glyph::DrawingBase, size) {
        owners.workspaces.request_base_view();
    }
    drop(disabled);
    let (position, size) = icons.appearance.cell(1);
    icons.cursor(ui, origin, position);
    let disabled = ui.begin_disabled(state.transaction_open || state.drawing_updates_deferred);
    if icons.button(ui, "Projected View", Glyph::DrawingProjected, size) {
        let selected = owners.workspaces.selected_drawing_view().map(str::to_owned);
        owners
            .workspaces
            .request_projected_view(state, selected.as_deref());
    }
    drop(disabled);
    let (position, size) = icons.appearance.cell(2);
    icons.cursor(ui, origin, position);
    let disabled = ui.begin_disabled(state.transaction_open || state.drawing_updates_deferred);
    if icons.button(ui, "Auxiliary", Glyph::DrawingAuxiliary, size) {
        owners.workspaces.request_auxiliary_view(state);
    }
    let (position, size) = icons.appearance.cell(3);
    icons.cursor(ui, origin, position);
    if icons.button(ui, "Detail", Glyph::DrawingDetail, size) {
        owners.workspaces.request_detail_view();
    }
    let (position, size) = icons.appearance.cell(4);
    icons.cursor(ui, origin, position);
    if icons.button(ui, "Section", Glyph::DrawingSection, size) {
        owners.workspaces.request_section_view(state);
    }
    drop(disabled);
}
fn drawing_modify(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    owners: &mut crate::ribbon_panels::RibbonPanelOwners<'_>,
    actions: &mut Vec<GuiShellAction>,
) {
    let icons = owners.icons;
    let (position, size) = icons.appearance.cell(0);
    icons.cursor(ui, origin, position);
    let disabled = ui.begin_disabled(state.transaction_open || state.drawing_updates_deferred);
    if icons.button(ui, "Align", Glyph::DrawingProjected, size) {
        ui.open_popup("##ribbon-drawing-alignment-menu");
    }
    drop(disabled);
    let selected = owners.workspaces.selected_drawing_view().map(str::to_owned);
    let align_state = selected.as_deref().and_then(|name| {
        let doc = state.drawing_documents.get(&state.document?)?;
        doc.sheets()[doc.active_sheet()]
            .views
            .iter()
            .find(|v| v.name == name && v.kind == oblikovati_api::types::DRAWING_VIEW_PROJECTED)
            .map(|v| v.alignment_broken)
    });
    if let Some(_popup) = ui.begin_popup("##ribbon-drawing-alignment-menu") {
        let can_align = align_state == Some(true);
        let can_break = align_state == Some(false);
        for (label, mode, enabled) in [
            (
                "Horizontal",
                crate::GuiDrawingViewAlignmentMode::Horizontal,
                can_align,
            ),
            (
                "Vertical",
                crate::GuiDrawingViewAlignmentMode::Vertical,
                can_align,
            ),
            (
                "In Position",
                crate::GuiDrawingViewAlignmentMode::InPosition,
                can_align,
            ),
            (
                "Break Alignment",
                crate::GuiDrawingViewAlignmentMode::Break,
                can_break,
            ),
        ] {
            if ui.menu_item_config(label).enabled(enabled).build()
                && let Some(name) = selected.as_deref()
            {
                owners
                    .workspaces
                    .request_view_alignment(state, name, mode, actions);
            }
        }
    }
    let (position, size) = icons.appearance.cell(1);
    icons.cursor(ui, origin, position);
    let can_break = state.document.is_some() && !state.drawing_updates_deferred;
    let disabled = ui.begin_disabled(!can_break);
    if icons.button(ui, "Break", Glyph::DrawingBreak, size) {
        owners.workspaces.request_break_view(state);
    }
    drop(disabled);
    let (position, size) = icons.appearance.cell(2);
    icons.cursor(ui, origin, position);
    let disabled = ui.begin_disabled(!can_break);
    if icons.button(ui, "Crop", Glyph::DrawingCrop, size) {
        owners.workspaces.request_crop_view(state, actions);
    }
    drop(disabled);
}
fn drawing_sketch(
    ui: &Ui,
    state: &GuiCommandState,
    owners: &mut crate::ribbon_panels::RibbonPanelOwners<'_>,
) {
    let size = owners.icons.appearance.single_cell();
    let can_sketch = state.document.is_some() && !state.drawing_updates_deferred;
    let disabled = ui.begin_disabled(!can_sketch);
    if owners
        .icons
        .button(ui, "Start Sketch", Glyph::CreateSketch, size)
    {
        owners.workspaces.request_drawing_sketch(state);
    }
    drop(disabled);
}
fn unavailable(
    ui: &Ui,
    panel: RibbonPanel,
    origin: [f32; 2],
    icons: &crate::icons::GuiRibbonIcons,
) -> bool {
    let entries: &[(&str, Option<Glyph>)] = match panel {
        RibbonPanel::SheetMetalTools => &[
            ("Flange", Some(Glyph::SheetFlange)),
            ("Flat Pattern", Some(Glyph::SheetUnfold)),
        ],
        RibbonPanel::DrawingSheets => &[("New Sheet", Some(Glyph::DrawingSheet))],
        RibbonPanel::AnnotateDimension => &[
            ("General", Some(Glyph::Dimension)),
            ("Baseline", Some(Glyph::DrawingBaseline)),
        ],
        RibbonPanel::AnnotateText => &[("Leader", Some(Glyph::Annotation))],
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
    let (position, size) = owners.icons.appearance.cell(0);
    owners.icons.cursor(ui, origin, position);
    owners.icons.command_button(
        ui,
        "iMate",
        GuiShellAction::IMate(crate::GuiIMateAction::Open),
        state,
        size,
        actions,
    );
    let (position, size) = owners.icons.appearance.cell(1);
    owners.icons.cursor(ui, origin, position);
    owners.icons.command_button(
        ui,
        "Export Objects",
        GuiShellAction::ExportObjects(crate::GuiExportObjectsAction::Open),
        state,
        size,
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
    let (position, size) = owners.icons.appearance.cell(3);
    owners.icons.cursor(ui, origin, position);
    owners.icons.command_button(
        ui,
        "Extract iFeature",
        GuiShellAction::ExtractIFeature(crate::GuiExtractIFeatureAction::Open),
        state,
        size,
        actions,
    );
    super::factory_scope::draw(ui, origin, state, owners.icons, actions);
}

fn unavailable_tooltip(ui: &Ui) {
    if ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED) {
        ui.tooltip_text(NOT_PORTED);
    }
}
