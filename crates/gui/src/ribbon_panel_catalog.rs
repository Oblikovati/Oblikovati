// SPDX-License-Identifier: GPL-2.0-only
//! Ribbon panel identities and the panels available in each document context.
use crate::application::ribbon_display::RibbonPlacement;
use crate::ribbon::RibbonTab;
use crate::{GuiCommandState, GuiShellAction};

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
    Sketch3DExit,
    AdvancedSurfacing(crate::ribbon_advanced_surfacing::SurfacingRibbonPanel),
}
impl RibbonPanel {
    /// The way out of a sketch or of an edit in place must not hide in a narrow window.
    pub(crate) const fn stays_expanded(self) -> bool {
        matches!(self, Self::Exit | Self::Sketch3DExit | Self::InPlaceReturn)
    }

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Launch => "Launch",
            Self::Sketch => "Sketch",
            Self::Create => "Create",
            Self::Exit => "Exit",
            Self::Constrain => "Constrain",
            Self::Layout => "Layout",
            Self::UserCommands => "User Commands",
            Self::Modify => "Modify",
            Self::SketchPattern => "Pattern",
            Self::Insert | Self::ManageInsert => "Insert",
            Self::ManageUpdate => "Update",
            Self::ManageDocument => "Manage",
            Self::ManageStyles => "Styles and Standards",
            Self::ManagePointCloud => "Point Cloud",
            Self::ManageLayout => "Layout",
            Self::ManageAuthor => "Author",
            Self::ManageRules => "iLogic",
            Self::ManageContentCenter => "Content Center",
            Self::Format => "Format",
            Self::Parameters => "Parameters",
            Self::ToolOptions => "Options",
            Self::ToolAssets => "Material and Appearance",
            Self::ToolMeasure => "Measure",
            Self::ToolFind => "Find",
            Self::ToolClipboard => "Clipboard",
            Self::ToolTutorials => "Tutorials",
            Self::ToolTeamWeb => "Team Web",
            Self::Navigate => "Navigate",
            Self::Appearance | Self::AssembleAppearance => "Appearance",
            Self::Visibility => "Visibility",
            Self::InspectAnalysis => "Analysis",
            Self::Windows => "Windows",
            Self::Component => "Component",
            Self::AssemblePosition => "Position",
            Self::AssembleRelationships => "Relationships",
            Self::AssembleManage => "Manage",
            Self::AssemblyPattern => "Pattern",
            Self::AssembleFeatures => "Features",
            Self::AssembleWorkFeatures => "Work Features",
            Self::AssembleSimplification => "Simplification",
            Self::InPlaceReturn => "Return",
            Self::SheetMetalTools => "Sheet Metal",
            Self::PartPrimitives => "Primitives",
            Self::DrawingViews | Self::PartCreate => "Create",
            Self::DrawingModify | Self::PartModify => "Modify",
            Self::PartExplore => "Explore",
            Self::PartWorkFeatures => "Work Features",
            Self::PartNotes => "Notes",
            Self::PartShapeGenerator => "Shape Generator",
            Self::PartFreeform => "Create Freeform",
            Self::FreeformCreate => "Create",
            Self::FreeformEdit => "Edit",
            Self::FreeformModify => "Modify",
            Self::FreeformTools => "Tools",
            Self::FreeformExit => "Return",
            Self::AnalysisManage => "Manage",
            Self::AnalysisGeometry => "Geometry",
            Self::AnalysisConstraints => "Constraints",
            Self::AnalysisLoads => "Loads",
            Self::AnalysisMesh => "Mesh",
            Self::AnalysisGenerate => "Generate",
            Self::AnalysisResult => "Export",
            Self::AnalysisExit => "Return",
            Self::PartSurface => "Surface",
            Self::PartPlastic => "Plastic Part",
            Self::PartHarness => "Harness",
            Self::PartFactory => "iPart/Assembly",
            Self::PartConvert => "Convert",
            Self::PartGeometricAnnotation => "Geometric Annotation",
            Self::PartGeneralAnnotation => "General Annotation",
            Self::PartAnnotationManage => "Manage",
            Self::PartToleranceAnalysis => "Tolerance Analysis",
            Self::PartPattern => "Pattern",
            Self::PartSimplification => "Simplification",
            Self::PartSimulation => "Simulation",
            Self::PartPrint => "3D Print",
            Self::DrawingSketch => "Sketch",
            Self::DrawingSheets => "Sheets",
            Self::AnnotateDimension => "Dimension",
            Self::AnnotateText => "Text",
            Self::AnnotateSymbols => "Symbols",
            Self::AnnotateTable => "Table",
            Self::PresentationModel => "Workshop",
            Self::RepairTools => "Repair",
            Self::RepairModify => "Modify",
            Self::RepairExit => "Exit",
            Self::Sketch3DDraw => "Draw",
            Self::Sketch3DModify => "Modify",
            Self::Sketch3DPattern => "Pattern",
            Self::Sketch3DConstrain => "Constrain",
            Self::Sketch3DInsert => "Insert",
            Self::Sketch3DFormat => "Format",
            Self::Sketch3DExit => "Exit",
            Self::AdvancedSurfacing(panel) => panel.label(),
        }
    }
    pub(crate) fn command(self) -> Option<(&'static str, GuiShellAction)> {
        Some(match self {
            Self::Launch => ("New Part", GuiShellAction::NewPart),
            Self::Sketch => ("Start 2D Sketch", GuiShellAction::ChooseSketchPlane),
            Self::Exit => ("Finish Sketch", GuiShellAction::FinishSketch),
            Self::Sketch3DExit => (
                "Finish 3D Sketch",
                GuiShellAction::Command("Sketch3D.Finish"),
            ),
            Self::FreeformExit => (
                "Finish Freeform",
                GuiShellAction::Command("Freeform.Finish"),
            ),
            Self::RepairExit => ("Finish Repair", GuiShellAction::Command("Repair.Finish")),
            Self::AnalysisExit => (
                "Finish Analysis",
                GuiShellAction::Command("Part.FinishAnalysis"),
            ),
            Self::InPlaceReturn => ("Return", GuiShellAction::Command("Assembly.Return")),
            Self::Modify => ("Delete", GuiShellAction::DeleteSketchSelection),
            Self::Navigate => ("Home", GuiShellAction::Home),
            Self::ManageUpdate => ("Update", GuiShellAction::UpdatePart),
            Self::ManageDocument => ("iProperties", GuiShellAction::OpenIProperties),
            Self::ToolMeasure | Self::PartExplore => {
                ("Measure", GuiShellAction::Command("Inspect.Measure"))
            }
            Self::ToolAssets => ("Appearance", crate::GuiAppearanceAction::OPEN),
            _ => return None,
        })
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
    if supports_custom_panel(tab, state) && customization.has_panel(tab) {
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
    use RibbonPanel::*;
    let mut panels = match tab {
        RibbonTab::GetStarted => vec![Launch],
        RibbonTab::Model => {
            let mut list = vec![
                Sketch,
                PartPrimitives,
                PartCreate,
                PartModify,
                PartExplore,
                PartWorkFeatures,
                PartPattern,
                PartFreeform,
                PartSurface,
                PartSimplification,
                Parameters,
                PartSimulation,
                PartPrint,
            ];
            if in_place_editing(state) {
                list.insert(1, InPlaceReturn);
            }
            list
        }
        RibbonTab::SheetMetal => {
            let mut list = vec![Sketch, SheetMetalTools];
            if in_place_editing(state) {
                list.insert(1, InPlaceReturn);
            }
            list
        }
        RibbonTab::Assemble => {
            let mut list = vec![
                Component,
                AssemblePosition,
                AssembleRelationships,
                AssemblyPattern,
                AssembleManage,
                AssembleFeatures,
                AssembleWorkFeatures,
                AssembleAppearance,
                AssembleSimplification,
            ];
            if in_place_editing(state) {
                list.insert(1, InPlaceReturn);
            }
            list
        }
        RibbonTab::PlaceViews => vec![DrawingViews, DrawingModify, DrawingSketch, DrawingSheets],
        RibbonTab::Annotate
            if state.document_type == Some(oblikovati_api::types::DOCUMENT_PART) =>
        {
            vec![PartNotes]
        }
        RibbonTab::Annotate => vec![
            AnnotateDimension,
            AnnotateText,
            AnnotateSymbols,
            AnnotateTable,
        ],
        RibbonTab::Presentation => vec![PresentationModel],
        RibbonTab::Freeform => vec![
            FreeformCreate,
            FreeformEdit,
            FreeformModify,
            FreeformTools,
            FreeformExit,
        ],
        RibbonTab::AdvancedSurfaces => crate::ribbon_advanced_surfacing::all_panels(),
        RibbonTab::Analysis => vec![
            AnalysisManage,
            AnalysisGeometry,
            AnalysisConstraints,
            AnalysisLoads,
            AnalysisMesh,
            AnalysisGenerate,
            AnalysisResult,
            AnalysisExit,
        ],
        RibbonTab::Sketch => {
            let mut panels = vec![
                Sketch, Create, Constrain, Layout, Modify, Insert, Format, Parameters, Exit,
            ];
            if state.sketch_pattern_available {
                panels.insert(5, SketchPattern);
            }
            panels
        }
        RibbonTab::Sketch3D => vec![
            Sketch3DDraw,
            Sketch3DModify,
            Sketch3DPattern,
            Sketch3DConstrain,
            Sketch3DFormat,
            Sketch3DInsert,
            Sketch3DExit,
        ],
        RibbonTab::Repair => vec![RepairTools, RepairModify, RepairExit],
        RibbonTab::Inspect => vec![ToolMeasure, InspectAnalysis],
        RibbonTab::Manage if state.document_type == Some(oblikovati_api::types::DOCUMENT_PART) => {
            vec![
                ManageUpdate,
                Parameters,
                ManageDocument,
                ManageStyles,
                ManageInsert,
                ManagePointCloud,
                ManageLayout,
                ManageAuthor,
                ManageRules,
                ManageContentCenter,
            ]
        }
        RibbonTab::Manage => vec![Parameters],
        RibbonTab::Tools => vec![
            ToolMeasure,
            ToolAssets,
            ToolOptions,
            ToolClipboard,
            ToolFind,
        ],
        RibbonTab::View if state.theme.is_some() || state.color_scheme.is_some() => {
            vec![Visibility, Appearance, Windows, Navigate]
        }
        RibbonTab::View => vec![Visibility, Windows, Navigate],
    };
    if tab == RibbonTab::Tools && state.document_type == Some(oblikovati_api::types::DOCUMENT_PART)
    {
        panels.extend([ToolTeamWeb, ToolTutorials]);
    }
    if state.authoring == crate::GuiAuthoringContext::Sketch && !panels.contains(&Exit) {
        panels.push(Exit);
    }
    panels
}

#[cfg(test)]
#[path = "ribbon_panel_catalog_tests.rs"]
mod tests;
