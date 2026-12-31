// SPDX-License-Identifier: GPL-2.0-only
//! Keep compact groups identifiable by their caption and emblem.
use super::*;

pub(super) fn user_commands_fit(
    context: &PanelDrawContext<'_>,
    tab: RibbonTab,
    panel: RibbonPanel,
    reserved_width: f32,
) -> bool {
    let icons = context.owners.icons;
    if panel != RibbonPanel::UserCommands
        || icons.appearance != crate::ribbon_command_layout::RibbonAppearance::Normal
    {
        return false;
    }
    let width = context
        .owners
        .customization
        .main_panel_width(context.ui, tab, icons);
    width > 0. && width <= reserved_width
}

pub(super) fn row_widths(
    context: &PanelDrawContext<'_>,
    tab: RibbonTab,
    panels: &[RibbonPanel],
    layout: &RibbonPanelLayout,
    available: f32,
    natural: f32,
) -> (Vec<f32>, Vec<bool>) {
    let factor = context.owners.icons.layout_factor();
    let room = compact_room(tab, panels, layout, available, factor);
    let (minimum, count) = compact_row_minimum(context, panels, factor);
    let floor = count * (minimum + context.ui.calc_text_size("M...")[0]);
    if room < floor || normal_widths_fit(context, tab, panels, natural, room) {
        return normal_row_widths(context, tab, panels, layout, available, natural);
    }
    let widths = compressed_group_widths(context, panels, room, minimum, count);
    (widths, vec![false; panels.len()])
}

fn normal_widths_fit(
    context: &PanelDrawContext<'_>,
    tab: RibbonTab,
    panels: &[RibbonPanel],
    natural: f32,
    room: f32,
) -> bool {
    let sum: f32 = button_widths(panels, |p| normal_group_width(context, tab, p, natural)).sum();
    sum <= room
}

fn normal_row_widths(
    context: &PanelDrawContext<'_>,
    tab: RibbonTab,
    panels: &[RibbonPanel],
    layout: &RibbonPanelLayout,
    available: f32,
    natural: f32,
) -> (Vec<f32>, Vec<bool>) {
    let widths: Vec<f32> = panels
        .iter()
        .copied()
        .map(|p| normal_group_width(context, tab, p, natural))
        .collect();
    let count = layout.expanded_count(tab, panels, natural, &widths, available);
    let is_shown = |(index, panel): (usize, &RibbonPanel)| index < count || panel.stays_expanded();
    let mut shown: Vec<bool> = panels.iter().enumerate().map(is_shown).collect();
    let scale = context.owners.icons.layout_factor();
    layout.fill_row((tab, panels), &mut shown, &widths, (available, scale));
    (widths, shown)
}

fn normal_group_width(
    context: &PanelDrawContext<'_>,
    tab: RibbonTab,
    panel: RibbonPanel,
    natural: f32,
) -> f32 {
    // One long caption must not make each button of the row wider (#4430).
    if matches!(
        tab,
        RibbonTab::Manage | RibbonTab::Model | RibbonTab::Sketch3D
    ) {
        caption_width(context, tab, panel)
    } else {
        natural
    }
}

fn compact_row_minimum(
    context: &PanelDrawContext<'_>,
    panels: &[RibbonPanel],
    factor: f32,
) -> (f32, f32) {
    let minimum = if context.owners.icons.appearance.command_height() >= 44. {
        28.
    } else {
        30.
    } * factor;
    let count = panels
        .iter()
        .filter(|panel| !panel.stays_expanded())
        .count() as f32;
    (minimum, count)
}

fn compressed_group_widths(
    context: &PanelDrawContext<'_>,
    panels: &[RibbonPanel],
    room: f32,
    minimum: f32,
    count: f32,
) -> Vec<f32> {
    let tight = |panel: RibbonPanel| {
        (context.ui.calc_text_size(panel.label())[0] + caption_padding(context)).max(minimum)
    };
    let floor = count * minimum;
    let total = button_widths(panels, tight).sum::<f32>();
    let share = ((room - floor) / (total - floor).max(1.)).clamp(0., 1.);
    panels
        .iter()
        .copied()
        .map(|panel| minimum + (tight(panel) - minimum) * share)
        .collect()
}

fn compact_room(
    tab: RibbonTab,
    panels: &[RibbonPanel],
    layout: &RibbonPanelLayout,
    available: f32,
    factor: f32,
) -> f32 {
    // Each panel that keeps its commands needs its full width, not only the exit of a 2D sketch: the
    // last buttons of a 3D sketch would go over the edge of the window (#4430).
    let full = |panel: RibbonPanel| layout.panel_width(tab, panel).unwrap_or(132. * factor);
    let staying = panels
        .iter()
        .copied()
        .filter(|panel| panel.stays_expanded());
    let kept: f32 = staying.map(full).sum();
    available - panels.len().saturating_sub(1) as f32 * 8. - kept - 2.
}

/// The widths of the panels that can become buttons.
fn button_widths(
    panels: &[RibbonPanel],
    width: impl Fn(RibbonPanel) -> f32,
) -> impl Iterator<Item = f32> {
    panels
        .iter()
        .copied()
        .filter(|panel| !panel.stays_expanded())
        .map(width)
}

fn caption_padding(context: &PanelDrawContext<'_>) -> f32 {
    if context.owners.icons.appearance.command_height() >= 44. {
        20.
    } else {
        34.
    }
}

pub(super) fn minimum_width(tab: RibbonTab) -> f32 {
    match tab {
        RibbonTab::Sketch | RibbonTab::Sketch3D => 64.,
        RibbonTab::Model => 76.,
        _ => 108.,
    }
}

pub(super) fn caption_width(
    context: &PanelDrawContext<'_>,
    tab: RibbonTab,
    panel: RibbonPanel,
) -> f32 {
    let caption_room = caption_padding(context);
    (context.ui.calc_text_size(panel.label())[0] + caption_room).max(minimum_width(tab))
}

pub(super) fn collapsed_button(
    context: &PanelDrawContext<'_>,
    tab: RibbonTab,
    panel: RibbonPanel,
    identity: &str,
    width: f32,
    open: bool,
) -> bool {
    let ui = context.ui;
    let _lit = push_open_button_color(ui, open);
    let (caption, stacked, pres) = collapsed_presentation(context, tab, panel, width);
    let clicked = crate::widget_abi::icon_button(ui, &format!("{caption}#{identity}"), pres);
    let role = crate::GuiAccessibleRole::Button;
    crate::accessibility::record_last_item_checked(ui, role, &panel_name(panel), true, Some(open));
    draw_disclosure(ui, &caption, stacked);
    clicked
}

fn collapsed_presentation(
    context: &PanelDrawContext<'_>,
    tab: RibbonTab,
    panel: RibbonPanel,
    width: f32,
) -> (String, bool, crate::widget_abi::IconButtonPresentation) {
    let (ui, icons) = (context.ui, context.owners.icons);
    let cap = if tab == RibbonTab::Sketch { 52. } else { 58. };
    let height = (icons.appearance.command_height() - 2.).clamp(18., cap);
    let stacked = height >= 42.;
    let caption = fit_collapsed_caption(ui, panel, width, stacked);
    let pres = crate::widget_abi::IconButtonPresentation {
        texture: icons.key(compact_group_icon(panel), crate::icons::IconSize::Large),
        size: [width, icons.cell([0., height])[1]],
        icon: icons.cell([if stacked { 24. } else { 14. }; 2]),
        large: stacked,
        show_caption: true,
    };
    (caption, stacked, pres)
}

fn fit_collapsed_caption(ui: &Ui, panel: RibbonPanel, width: f32, stacked: bool) -> String {
    let room = if stacked { 16. } else { 34. };
    crate::application::home_recent_documents::recent_rows::fit_recent_cell(
        panel.label(),
        width - room,
        |text| ui.calc_text_size(text)[0],
    )
    .into_owned()
}

fn draw_disclosure(ui: &Ui, label: &str, stacked: bool) {
    let [x, y] = disclosure_origin(ui, label, stacked);
    let color = ui.style_color(imgui::StyleColor::Text);
    ui.get_window_draw_list()
        .add_triangle([x - 3., y], [x + 3., y], [x, y + 4.], color)
        .filled(true)
        .build();
}

fn disclosure_origin(ui: &Ui, label: &str, stacked: bool) -> [f32; 2] {
    let ([left, top], [right, bottom]) = (ui.item_rect_min(), ui.item_rect_max());
    let [label_width, label_height] = ui.calc_text_size(label);
    if stacked {
        [
            ((left + right + label_width) * 0.5 + 5.).min(right - 4.),
            bottom - label_height * 0.5 - 4.,
        ]
    } else {
        [right - 5., (top + bottom) * 0.5 - 2.]
    }
}

const COMPACT_GROUP_ICONS: &[(RibbonPanel, crate::icons::IconGlyph)] = {
    use crate::icons::IconGlyph as G;
    use RibbonPanel as P;
    &[
        (P::Launch, G::NewPart),
        (P::Create, G::CreateSketch),
        (P::Sketch, G::CreateSketch),
        (P::DrawingSketch, G::CreateSketch),
        (P::Sketch3DDraw, G::CreateSketch),
        (P::Exit, G::FinishSketch),
        (P::FreeformExit, G::FinishSketch),
        (P::RepairExit, G::FinishSketch),
        (P::AnalysisExit, G::FinishSketch),
        (P::InPlaceReturn, G::FinishSketch),
        (P::Sketch3DExit, G::FinishSketch),
        (P::RepairTools, G::RepairBodies),
        (P::RepairModify, G::RepairBodies),
        (P::Constrain, G::Coincident),
        (P::Sketch3DConstrain, G::Coincident),
        (P::Layout, G::CreateBlock),
        (P::Modify, G::Move),
        (P::Sketch3DModify, G::Move),
        (P::PresentationModel, G::Move),
        (P::SketchPattern, G::RectangularPattern),
        (P::PartPattern, G::RectangularPattern),
        (P::Sketch3DPattern, G::RectangularPattern),
        (P::Insert, G::InsertImage),
        (P::Sketch3DInsert, G::Point),
        (P::ManageUpdate, G::Update),
        (P::ManageDocument, G::Preferences),
        (P::ManageStyles, G::AppearanceBrowser),
        (P::ManageInsert, G::InsertModel),
        (P::ManageContentCenter, G::InsertModel),
        (P::ManageCleanUp, G::Measure),
        (P::ManagePointCloud, G::Point),
        (P::ManageLayout, G::NewAssembly),
        (P::ManageAuthor, G::NewPart),
        (P::ManageRules, G::Parameters),
        (P::Format, G::Construction),
        (P::Sketch3DFormat, G::Construction),
        (P::Parameters, G::Parameters),
        (P::ToolOptions, G::Preferences),
        (P::ToolAssets, G::Materials),
        (P::ToolMeasure, G::Measure),
        (P::PartExplore, G::Measure),
        (P::ToolFind, G::Find),
        (P::ToolClipboard, G::Copy),
        (P::ToolTutorials, G::TemplateDocument),
        (P::ToolTeamWeb, G::TeamWeb),
        (P::Navigate, G::Home),
        (P::Appearance, G::AppearanceBrowser),
        (P::Visibility, G::SketchVisibility),
        (P::InspectAnalysis, G::SurfaceAnalysis),
        (P::Windows, G::SwitchWindow),
        (P::Component, G::PlaceComponent),
        (P::AssemblePosition, G::Move),
        (P::AssembleRelationships, G::ConstraintScope),
        (P::AssembleManage, G::BillOfMaterials),
        (P::AssemblyPattern, G::Mirror),
        (P::AssembleFeatures, G::Extrude),
        (P::AssembleWorkFeatures, G::WorkPlane),
        (P::AssembleAppearance, G::Finish),
        (P::AssembleSimplification, G::Simplify),
        (P::SheetMetalTools, G::SheetFlange),
        (P::DrawingViews, G::DrawingBase),
        (P::DrawingModify, G::DrawingBreak),
        (P::DrawingSheets, G::DrawingSheet),
        (P::AnnotateDimension, G::Dimension),
        (P::PartToleranceAnalysis, G::Dimension),
        (P::PartSimulation, G::Dimension),
        (P::AnnotateText, G::Annotation),
        (P::PartNotes, G::Annotation),
        (P::PartGeneralAnnotation, G::Annotation),
        (P::AnnotateSymbols, G::DrawingSurface),
        (P::PartGeometricAnnotation, G::DrawingSurface),
        (P::PartSurface, G::DrawingSurface),
        (P::AnnotateTable, G::DrawingGeneralTable),
        (P::PartCreate, G::Extrude),
        (P::PartPrimitives, G::CreateBlock),
        (P::PartModify, G::Fillet),
        (P::PartWorkFeatures, G::WorkPlane),
        (P::Sketch3DWorkFeatures, G::WorkPlane),
        (P::PartSimplification, G::Simplify),
        (P::PartShapeGenerator, G::ShapeGenerator),
        (P::AnalysisManage, G::ShapeGenerator),
        (P::AnalysisGeometry, G::ShapeGenerator),
        (P::AnalysisConstraints, G::ShapeGenerator),
        (P::AnalysisLoads, G::ShapeGenerator),
        (P::AnalysisMesh, G::ShapeGenerator),
        (P::AnalysisGenerate, G::ShapeGenerator),
        (P::AnalysisResult, G::ShapeGenerator),
        (P::PartFreeform, G::FreeformBox),
        (P::FreeformCreate, G::FreeformBox),
        (P::FreeformEdit, G::FreeformEditForm),
        (P::FreeformModify, G::FreeformCreaseEdges),
        (P::FreeformTools, G::FreeformToggleSmooth),
        (P::PartPlastic, G::Shell),
        (P::PartHarness, G::WorkAxis),
        (P::PartFactory, G::NewAssembly),
        (P::PartConvert, G::Import),
        (P::PartPrint, G::Print),
        (P::UserCommands, G::Customize),
        (P::PartAnnotationManage, G::Customize),
    ]
};

fn compact_group_icon(panel: RibbonPanel) -> crate::icons::IconGlyph {
    if let RibbonPanel::AdvancedSurfacing(surf) = panel {
        return surf.collapsed_icon();
    }
    COMPACT_GROUP_ICONS
        .iter()
        .find_map(|&(kind, glyph)| (kind == panel).then_some(glyph))
        .unwrap_or(crate::icons::IconGlyph::Customize)
}

/// The line between two panels.
pub(super) fn draw_divider(context: &PanelDrawContext<'_>, x: f32) {
    let ui = context.ui;
    let origin = ui.window_pos();
    let x = (origin[0] + x - ui.scroll_x()).floor() + 0.5;
    let bottom = context
        .owners
        .icons
        .cell([0., context.owners.icons.appearance.command_height() + 12.])[1];
    ui.get_window_draw_list()
        .add_line(
            [x, origin[1] + 8.],
            [x, origin[1] + bottom],
            ui.style_color(imgui::StyleColor::Border),
        )
        .build();
}
