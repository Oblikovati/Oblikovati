// SPDX-License-Identifier: GPL-2.0-only
//! Ribbon panel identities and the panels available in each document context.
use crate::application::ribbon_display::RibbonPlacement;
use crate::ribbon::RibbonTab;
use crate::{GuiCommandState, GuiShellAction};

#[path = "ribbon_panel_catalog/tables.rs"]
mod tables;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum RibbonPanel {
    Launch,
    Sketch,
    Create,
    Exit,
    Constrain,
    Layout,
    UserCommands,
    Modify,
    SketchPattern,
    Insert,
    ManageUpdate,
    ManageDocument,
    ManageStyles,
    ManageInsert,
    ManagePointCloud,
    ManageLayout,
    ManageAuthor,
    ManageRules,
    ManageContentCenter,
    ManageCleanUp,
    Format,
    Parameters,
    ToolOptions,
    ToolAssets,
    ToolMeasure,
    ToolFind,
    ToolClipboard,
    ToolTutorials,
    ToolTeamWeb,
    Navigate,
    Appearance,
    Visibility,
    InspectAnalysis,
    Windows,
    Component,
    AssemblePosition,
    AssembleRelationships,
    AssembleManage,
    AssemblyPattern,
    AssembleFeatures,
    AssembleWorkFeatures,
    AssembleAppearance,
    AssembleSimplification,
    InPlaceReturn,
    SheetMetalTools,
    DrawingViews,
    DrawingModify,
    DrawingSketch,
    DrawingSheets,
    AnnotateDimension,
    AnnotateText,
    AnnotateSymbols,
    AnnotateTable,
    PartPrimitives,
    PartCreate,
    PartModify,
    PartExplore,
    PartWorkFeatures,
    PartPattern,
    PartSimplification,
    PartSimulation,
    PartPrint,
    PartNotes,
    PartShapeGenerator,
    PartFreeform,
    FreeformCreate,
    FreeformEdit,
    FreeformModify,
    FreeformTools,
    FreeformExit,
    AnalysisManage,
    AnalysisGeometry,
    AnalysisConstraints,
    AnalysisLoads,
    AnalysisMesh,
    AnalysisGenerate,
    AnalysisResult,
    AnalysisExit,
    PartSurface,
    PartPlastic,
    PartHarness,
    PartFactory,
    PartConvert,
    PartGeometricAnnotation,
    PartGeneralAnnotation,
    PartAnnotationManage,
    PartToleranceAnalysis,
    PresentationModel,
    RepairTools,
    RepairModify,
    RepairExit,
    Sketch3DDraw,
    Sketch3DModify,
    Sketch3DPattern,
    Sketch3DConstrain,
    Sketch3DInsert,
    Sketch3DFormat,
    Sketch3DWorkFeatures,
    Sketch3DExit,
    AdvancedSurfacing(crate::ribbon_advanced_surfacing::SurfacingRibbonPanel),
}
impl RibbonPanel {
    /// The way out of a sketch or of an edit in place must not hide in a narrow window.
    pub(crate) const fn stays_expanded(self) -> bool {
        matches!(
            self,
            Self::Exit
                | Self::Sketch3DFormat
                | Self::Sketch3DExit
                | Self::FreeformExit
                | Self::AnalysisExit
                | Self::InPlaceReturn
        )
    }

    /// The panel has the Plane group, whose choices the user can also show as single buttons.
    pub(crate) const fn has_plane_group(self) -> bool {
        matches!(self, Self::PartWorkFeatures | Self::Sketch3DWorkFeatures)
    }

    pub(crate) fn label(self) -> &'static str {
        if let Self::AdvancedSurfacing(panel) = self {
            return panel.label();
        }
        tables::PANEL_LABELS
            .iter()
            .find_map(|&(panel, label)| (panel == self).then_some(label))
            .unwrap_or("")
    }

    pub(crate) fn command(self) -> Option<(&'static str, GuiShellAction)> {
        tables::PANEL_COMMANDS
            .iter()
            .find_map(|(panel, label, action)| (*panel == self).then(|| (*label, action.clone())))
    }
}

/// Match a custom panel to its document type, as in `supports_custom_panel(RibbonTab::Assemble, state)`.
pub(crate) fn supports_custom_panel(tab: RibbonTab, state: &GuiCommandState) -> bool {
    use oblikovati_api::types::{DOCUMENT_ASSEMBLY, DOCUMENT_PART};
    if tab == RibbonTab::Assemble {
        state.document_type == Some(DOCUMENT_ASSEMBLY)
    } else {
        state.document_type == Some(DOCUMENT_PART)
    }
}

/// Include the user panel in both the ribbon and its visibility controls.
pub(crate) fn available_panels(
    tab: RibbonTab,
    state: &GuiCommandState,
    customization: &crate::application::ribbon_customization::RibbonCustomization,
) -> Vec<RibbonPanel> {
    let mut panels = panels_for(tab, state);
    if supports_custom_panel(tab, state)
        && customization.has_panel(tab)
        && !panels.contains(&RibbonPanel::UserCommands)
    {
        let before_exit = panels
            .iter()
            .position(|panel| *panel == RibbonPanel::Exit)
            .unwrap_or(panels.len());
        panels.insert(before_exit, RibbonPanel::UserCommands);
    }
    panels
}
/// Match the panel catalog to the ribbon placement, e.g. the side-docked 3D Model groups.
pub(crate) fn panels_for_placement(
    tab: RibbonTab,
    state: &GuiCommandState,
    customization: &crate::application::ribbon_customization::RibbonCustomization,
    placement: RibbonPlacement,
) -> Vec<RibbonPanel> {
    let panels = available_panels(tab, state, customization);
    match placement {
        RibbonPlacement::Left | RibbonPlacement::Right if tab == RibbonTab::Model => {
            panels.into_iter().flat_map(side_model_groups).collect()
        }
        RibbonPlacement::Floating => panels.into_iter().flat_map(floating_groups).collect(),
        _ => panels,
    }
}
fn side_model_groups(panel: RibbonPanel) -> impl Iterator<Item = RibbonPanel> {
    use RibbonPanel::*;
    let extra: &[RibbonPanel] = match panel {
        PartSurface => &[Parameters],
        PartSimplification => &[PartPlastic, ToolMeasure, Insert, PartHarness, PartFactory],
        PartSimulation => &[PartConvert],
        _ => &[],
    };
    // Parameters is placed right after Surface on the side ribbon.
    (panel != Parameters)
        .then_some(panel)
        .into_iter()
        .chain(extra.iter().copied())
}
fn floating_groups(panel: RibbonPanel) -> impl Iterator<Item = RibbonPanel> {
    use RibbonPanel::*;
    let entries = match panel {
        PartModify => [Some(panel), Some(PartShapeGenerator), None, None, None],
        PartNotes => [
            Some(PartGeometricAnnotation),
            Some(PartGeneralAnnotation),
            Some(panel),
            Some(PartAnnotationManage),
            Some(PartToleranceAnalysis),
        ],
        _ => [Some(panel), None, None, None, None],
    };
    entries.into_iter().flatten()
}

fn in_place_editing(state: &GuiCommandState) -> bool {
    state.in_place_returns.parent
}

/// Every panel a tab offers, hidden ones included.
pub(crate) fn panels_for(tab: RibbonTab, state: &GuiCommandState) -> Vec<RibbonPanel> {
    let mut panels = base_panels_for(tab, state);
    let is_part = state.document_type == Some(oblikovati_api::types::DOCUMENT_PART);
    if tab == RibbonTab::Tools && is_part {
        panels.extend([
            RibbonPanel::ToolTeamWeb,
            RibbonPanel::ToolTutorials,
            RibbonPanel::UserCommands,
        ]);
    }
    if state.authoring == crate::GuiAuthoringContext::Sketch && !panels.contains(&RibbonPanel::Exit)
    {
        panels.push(RibbonPanel::Exit);
    }
    panels
}

fn base_panels_for(tab: RibbonTab, state: &GuiCommandState) -> Vec<RibbonPanel> {
    use RibbonPanel::*;
    match tab {
        RibbonTab::GetStarted => vec![Launch],
        RibbonTab::Model => with_in_place(tables::MODEL_PANELS, state),
        RibbonTab::SheetMetal => with_in_place(&[Sketch, SheetMetalTools], state),
        RibbonTab::Assemble => with_in_place(tables::ASSEMBLE_PANELS, state),
        RibbonTab::PlaceViews => vec![DrawingViews, DrawingModify, DrawingSketch, DrawingSheets],
        RibbonTab::Presentation => vec![PresentationModel],
        RibbonTab::Freeform => tables::FREEFORM_PANELS.to_vec(),
        RibbonTab::AdvancedSurfaces => crate::ribbon_advanced_surfacing::all_panels(),
        RibbonTab::Analysis => tables::ANALYSIS_PANELS.to_vec(),
        RibbonTab::Repair => vec![RepairTools, RepairModify, RepairExit],
        RibbonTab::Inspect => vec![ToolMeasure, InspectAnalysis],
        other => context_panels_for(other, state),
    }
}

fn context_panels_for(tab: RibbonTab, state: &GuiCommandState) -> Vec<RibbonPanel> {
    use RibbonPanel::*;
    let is_part = state.document_type == Some(oblikovati_api::types::DOCUMENT_PART);
    match tab {
        RibbonTab::Annotate if is_part => vec![PartNotes],
        RibbonTab::Annotate => tables::ANNOTATE_PANELS.to_vec(),
        RibbonTab::Sketch => sketch_panels(state),
        RibbonTab::Sketch3D => tables::SKETCH3D_PANELS.to_vec(),
        RibbonTab::Manage if is_part => tables::MANAGE_PART_PANELS.to_vec(),
        RibbonTab::Manage => vec![Parameters],
        RibbonTab::Tools => tables::TOOLS_PANELS.to_vec(),
        RibbonTab::View => view_panels(state),
        _ => Vec::new(),
    }
}

fn view_panels(state: &GuiCommandState) -> Vec<RibbonPanel> {
    use RibbonPanel::*;
    if state.theme.is_some() || state.color_scheme.is_some() {
        vec![Visibility, Appearance, Windows, Navigate]
    } else {
        vec![Visibility, Windows, Navigate]
    }
}

fn with_in_place(base: &[RibbonPanel], state: &GuiCommandState) -> Vec<RibbonPanel> {
    let mut list = base.to_vec();
    if in_place_editing(state) {
        list.insert(1, RibbonPanel::InPlaceReturn);
    }
    list
}

fn sketch_panels(state: &GuiCommandState) -> Vec<RibbonPanel> {
    use RibbonPanel::*;
    let mut panels = vec![
        Sketch, Create, Constrain, Layout, Modify, Insert, Format, Parameters, Exit,
    ];
    if state.sketch_pattern_available {
        panels.insert(5, SketchPattern);
    }
    panels
}

#[cfg(test)]
#[path = "ribbon_panel_catalog_tests.rs"]
mod tests;
