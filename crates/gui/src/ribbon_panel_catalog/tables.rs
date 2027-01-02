// SPDX-License-Identifier: GPL-2.0-only
//! Static label, command, and per-tab panel tables for the ribbon catalog.
use super::RibbonPanel;
use crate::GuiShellAction;

pub(super) const PANEL_LABELS: &[(RibbonPanel, &str)] = {
    use RibbonPanel::*;
    &[
        (Launch, "Launch"),
        (Sketch, "Sketch"),
        (Create, "Create"),
        (Exit, "Exit"),
        (Constrain, "Constrain"),
        (Layout, "Layout"),
        (UserCommands, "User Commands"),
        (Modify, "Modify"),
        (SketchPattern, "Pattern"),
        (Insert, "Insert"),
        (ManageInsert, "Insert"),
        (ManageUpdate, "Update"),
        (ManageDocument, "Manage"),
        (ManageStyles, "Styles and Standards"),
        (ManagePointCloud, "Point Cloud"),
        (ManageLayout, "Layout"),
        (ManageAuthor, "Author"),
        (ManageRules, "iLogic"),
        (ManageContentCenter, "Content Center"),
        (ManageCleanUp, "Clean Up"),
        (Format, "Format"),
        (Parameters, "Parameters"),
        (ToolOptions, "Options"),
        (ToolAssets, "Material and Appearance"),
        (ToolMeasure, "Measure"),
        (ToolFind, "Find"),
        (ToolClipboard, "Clipboard"),
        (ToolTutorials, "Tutorials"),
        (ToolTeamWeb, "Team Web"),
        (Navigate, "Navigate"),
        (Appearance, "Appearance"),
        (AssembleAppearance, "Appearance"),
        (Visibility, "Visibility"),
        (InspectAnalysis, "Analysis"),
        (Windows, "Windows"),
        (Component, "Component"),
        (AssemblePosition, "Position"),
        (AssembleRelationships, "Relationships"),
        (AssembleManage, "Manage"),
        (AssemblyPattern, "Pattern"),
        (AssembleFeatures, "Features"),
        (AssembleWorkFeatures, "Work Features"),
        (AssembleSimplification, "Simplification"),
        (InPlaceReturn, "Return"),
        (SheetMetalTools, "Sheet Metal"),
        (PartPrimitives, "Primitives"),
        (DrawingViews, "Create"),
        (PartCreate, "Create"),
        (DrawingModify, "Modify"),
        (PartModify, "Modify"),
        (PartExplore, "Explore"),
        (PartWorkFeatures, "Work Features"),
        (PartNotes, "Notes"),
        (PartShapeGenerator, "Shape Generator"),
        (PartFreeform, "Create Freeform"),
        (FreeformCreate, "Create"),
        (FreeformEdit, "Edit"),
        (FreeformModify, "Modify"),
        (FreeformTools, "Tools"),
        (FreeformExit, "Return"),
        (AnalysisManage, "Manage"),
        (AnalysisGeometry, "Geometry"),
        (AnalysisConstraints, "Constraints"),
        (AnalysisLoads, "Loads"),
        (AnalysisMesh, "Mesh"),
        (AnalysisGenerate, "Generate"),
        (AnalysisResult, "Export"),
        (AnalysisExit, "Return"),
        (PartSurface, "Surface"),
        (PartPlastic, "Plastic Part"),
        (PartHarness, "Harness"),
        (PartFactory, "iPart/Assembly"),
        (PartConvert, "Convert"),
        (PartGeometricAnnotation, "Geometric Annotation"),
        (PartGeneralAnnotation, "General Annotation"),
        (PartAnnotationManage, "Manage"),
        (PartToleranceAnalysis, "Tolerance Analysis"),
        (PartPattern, "Pattern"),
        (PartSimplification, "Simplification"),
        (PartSimulation, "Simulation"),
        (PartPrint, "3D Print"),
        (DrawingSketch, "Sketch"),
        (DrawingSheets, "Sheets"),
        (AnnotateDimension, "Dimension"),
        (AnnotateText, "Text"),
        (AnnotateSymbols, "Symbols"),
        (AnnotateTable, "Table"),
        (PresentationModel, "Workshop"),
        (RepairTools, "Repair"),
        (RepairModify, "Modify"),
        (RepairExit, "Exit"),
        (Sketch3DDraw, "Draw"),
        (Sketch3DModify, "Modify"),
        (Sketch3DPattern, "Pattern"),
        (Sketch3DConstrain, "Constrain"),
        (Sketch3DInsert, "Insert"),
        (Sketch3DFormat, "Format"),
        (Sketch3DWorkFeatures, "Work Features"),
        (Sketch3DExit, "Exit"),
    ]
};

pub(super) const PANEL_COMMANDS: &[(RibbonPanel, &str, GuiShellAction)] = {
    use RibbonPanel::*;
    &[
        (Launch, "New Part", GuiShellAction::NewPart),
        (Sketch, "Start 2D Sketch", GuiShellAction::ChooseSketchPlane),
        (Exit, "Finish Sketch", GuiShellAction::FinishSketch),
        (
            Sketch3DExit,
            "Finish 3D Sketch",
            GuiShellAction::Command("Sketch3D.Finish"),
        ),
        (
            FreeformExit,
            "Finish Freeform",
            GuiShellAction::Command("Freeform.Finish"),
        ),
        (
            RepairExit,
            "Finish Repair",
            GuiShellAction::Command("Repair.Finish"),
        ),
        (
            AnalysisExit,
            "Finish Analysis",
            GuiShellAction::Command("Part.FinishAnalysis"),
        ),
        (
            InPlaceReturn,
            "Return",
            GuiShellAction::Command("Assembly.Return"),
        ),
        (Modify, "Delete", GuiShellAction::DeleteSketchSelection),
        (Navigate, "Home", GuiShellAction::Home),
        (ManageUpdate, "Update", GuiShellAction::UpdatePart),
        (
            ManageDocument,
            "iProperties",
            GuiShellAction::OpenIProperties,
        ),
        (
            ToolMeasure,
            "Measure",
            GuiShellAction::Command("Inspect.Measure"),
        ),
        (
            PartExplore,
            "Measure",
            GuiShellAction::Command("Inspect.Measure"),
        ),
        (ToolAssets, "Appearance", crate::GuiAppearanceAction::OPEN),
    ]
};

pub(super) const MODEL_PANELS: &[RibbonPanel] = {
    use RibbonPanel::*;
    &[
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
    ]
};

pub(super) const ASSEMBLE_PANELS: &[RibbonPanel] = {
    use RibbonPanel::*;
    &[
        Component,
        AssemblePosition,
        AssembleRelationships,
        AssemblyPattern,
        AssembleManage,
        AssembleFeatures,
        AssembleWorkFeatures,
        AssembleAppearance,
        AssembleSimplification,
    ]
};

pub(super) const ANALYSIS_PANELS: &[RibbonPanel] = {
    use RibbonPanel::*;
    &[
        AnalysisManage,
        AnalysisGeometry,
        AnalysisConstraints,
        AnalysisLoads,
        AnalysisMesh,
        AnalysisGenerate,
        AnalysisResult,
        AnalysisExit,
    ]
};

pub(super) const MANAGE_PART_PANELS: &[RibbonPanel] = {
    use RibbonPanel::*;
    &[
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
        ManageCleanUp,
    ]
};

pub(super) const FREEFORM_PANELS: &[RibbonPanel] = {
    use RibbonPanel::*;
    &[
        FreeformCreate,
        FreeformEdit,
        FreeformModify,
        FreeformTools,
        FreeformExit,
    ]
};

pub(super) const SKETCH3D_PANELS: &[RibbonPanel] = {
    use RibbonPanel::*;
    &[
        Sketch3DDraw,
        Sketch3DModify,
        Sketch3DPattern,
        Sketch3DConstrain,
        Sketch3DFormat,
        Sketch3DInsert,
        Sketch3DWorkFeatures,
        Sketch3DExit,
    ]
};

pub(super) const ANNOTATE_PANELS: &[RibbonPanel] = {
    use RibbonPanel::*;
    &[
        AnnotateDimension,
        AnnotateText,
        AnnotateSymbols,
        AnnotateTable,
    ]
};

pub(super) const TOOLS_PANELS: &[RibbonPanel] = {
    use RibbonPanel::*;
    &[
        ToolMeasure,
        ToolAssets,
        ToolOptions,
        ToolClipboard,
        ToolFind,
    ]
};
