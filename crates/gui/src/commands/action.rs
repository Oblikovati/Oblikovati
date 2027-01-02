// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use oblikovati_api::wire::MarkingMenuView;
use oblikovati_command_core::MarkingMenuDisplay;
#[derive(Clone, Debug, PartialEq)]
pub enum GuiShellAction {
    /// Invoke a catalog command by its canonical ID (e.g. `"Create.Revolve"`).
    Command(&'static str),
    /// Start the command that the user gave a place in a menu.
    RunCommand(String),
    /// Run the command of a row that an add-in put into a context menu.
    RunAddInRow(String),
    OpenTeamWebInBrowser(&'static str),
    OpenDocumentFolder(u64),
    SetMarkingMenu(oblikovati_api::wire::SetMarkingMenuArgs),
    SetMarkingMenuPreferences(Vec<MarkingMenuView>, MarkingMenuDisplay),
    SetKeymap(oblikovati_command_core::KeymapPreferences),
    OpenInferenceScope,
    /// Open the window that takes exact coordinates for the active sketch tool.
    OpenPreciseInput,
    /// Close this window, for example when the tool panel switches the exact coordinates off.
    ClosePreciseInput,
    /// Give a typed position to the active sketch tool.
    EnterPrecisePoint(crate::GuiPrecisePoint),
    /// The user typed this position and did not accept it. `None` when the fields have no position.
    PreviewPrecisePoint(Option<crate::GuiPrecisePoint>),
    /// Move the triad from which the typed positions start.
    PreciseTriad(crate::GuiTriadStep),
    SetInferenceScope(oblikovati_api::wire::SketchInferenceScopeView),
    DrawingSheet(GuiDrawingSheetAction),
    /// A click on the sheet of the active drawing.
    PickSheet(crate::GuiSheetPick),
    /// The right button at a point of the sheet: open the menu for the item there.
    OpenSheetMenu(crate::GuiSheetPick),
    /// The answer to [`crate::GuiDrawingPrompt`]: continue, or cancel.
    AnswerDrawingPrompt(bool),
    /// A change in the Format Text window, or its answer.
    EditText(crate::GuiTextEdit),
    /// The user closed the file dialog without a model for the base view.
    CancelModelFile,
    /// The pointer moved to this point of the sheet of a drawing, while its command needs it.
    PointAtSheet(u64, [f64; 2]),
    OpenAssemblyBom,
    SetUiScale(oblikovati_command_core::UiScaleOptions),
    SetPromptFrequency {
        prompt: oblikovati_command_core::ApplicationPrompt,
        frequency: oblikovati_command_core::PromptFrequency,
    },
    SetSketchOptions(oblikovati_command_core::SketchApplicationOptions),
    /// Accept the edited constraint settings for a specific document.
    SetDocumentSketchSettings {
        request_id: u64,
        document: u64,
        expected: oblikovati_api::types::SketchSettings,
        settings: oblikovati_api::types::SketchSettings,
    },
    SetOverlayVisibility(crate::GuiOverlayCategory, bool),
    SetPartOptions(oblikovati_command_core::PartApplicationOptions),
    /// Turn new points into center points, or back.
    ToggleCenterPointFormat,
    DismissConstraintDialog,
    /// The answer to the notice before a component is suppressed or comes back.
    AnswerSuppression(bool),
    /// The answer to the instructions of Close Loop: start the selection, or do nothing.
    AnswerCloseLoop(bool),
    /// Use a control of the windows of Sketch Doctor.
    SketchDoctor(crate::GuiDoctorStep),
    /// Hide everything around the open sketch, or show it again.
    ShowOnlySketch(bool),
    /// The user read the message about the sheet.
    CloseSheetNotice,
    /// Make the dimension that the document refused a driven dimension.
    MakeRefusedDimensionDriven,
    /// Use the menu of the active Line command.
    Line(crate::GuiLineChoice),
    /// A choice in the menu of the active sketch pattern command.
    SketchPattern(crate::GuiPatternMenuChoice),
    /// A choice in the menu of the active Offset command.
    Offset(crate::GuiOffsetChoice),
    /// Hide the mark of one relation of the open sketch.
    HideSketchConstraint(u64),
    /// Remove relations of the open 3D sketch by their identity.
    RemoveSpatialRelations(Vec<u64>),
    /// Remove relations of the open 2D sketch by their identity.
    RemoveSketchRelations(Vec<u64>),
    /// Use the cue beside the last click in a sketch.
    SketchPickCue(crate::GuiPickCueChoice),
    /// Use a button of the Measure panel.
    Measure(crate::GuiMeasureChoice),
    /// Use a control of the window of Subdiv Check Model.
    SubdivCheck(crate::PropertyPanelEvent),
    /// Show or hide the marks of all relations of the open sketch.
    SetSketchConstraintMarks(bool),
    /// Show only the marks of these relation types in the 3D sketches.
    SetConstraintFilters(crate::GuiConstraintFilters),
    CloseConstraintFilters,
    /// Open the Curvature Settings window, or use one of its controls.
    CurvatureSettings(crate::GuiCurvatureChange),
    /// Use a control of the Geometry Format window.
    CurveFormat(crate::GuiCurveFormatAction),
    /// Use a control of the Geometry-Text window.
    PathText(crate::GuiPathTextAction),
    /// Insert or change an image of the open sketch.
    SketchImage(crate::GuiSketchImageAction),
    /// Import the points of a workbook or the curves of a drawing into the open sketch.
    SketchImport(crate::GuiSketchImportAction),
    /// Use a control of the Spline Tension window.
    SplineTension(crate::GuiTensionChange),
    EditDimensionValue(crate::GuiDimensionValue),
    SetTheme(String),
    EditThemeColor {
        name: String,
        token: oblikovati_api::types::ThemeToken,
        value: oblikovati_api::types::Rgba,
    },
    DuplicateTheme {
        base: String,
        name: String,
    },
    DeleteTheme {
        name: String,
    },
    SaveTheme {
        name: String,
    },
    SetColorScheme(oblikovati_api::wire::SetColorSchemeArgs),
    ActivateDocument(oblikovati_api::wire::ActivateDocumentArgs),
    CloseDocument(oblikovati_api::wire::CloseDocumentArgs),
    OpenDocument(oblikovati_api::wire::OpenDocumentArgs),
    LoadFullDocument(u64),
    OpenDeferredDrawing(String),
    SaveDocumentAs(oblikovati_api::wire::SaveDocumentAsArgs),
    SelectBrowserFeature {
        document: u64,
        feature: oblikovati_foundation::DatumFeatureId,
    },
    EditFeature {
        document: u64,
        edit: crate::GuiFeatureEdit,
    },
    SetSketchLineStyle {
        document: u64,
        sketch: oblikovati_foundation::DocumentSketchId,
        style: GuiSketchLineStyle,
    },
    /// The properties of a sketch block; an unset part is the default.
    SetBlockStyle {
        document: u64,
        block: crate::GuiBlockTarget,
        style: GuiSketchLineStyle,
    },
    /// Open Geometry Properties for the selected curves of the open 3D sketch, or for the selected
    /// points and curves of the open 2D sketch.
    OpenSpatialCurveStyle(GuiSpatialCurveStyle),
    /// Give the style of Geometry Properties to its items in the open 3D or 2D sketch.
    SetSpatialCurveStyle {
        document: u64,
        change: GuiSpatialCurveStyle,
    },
    BrowserChoice {
        document: u64,
        choice: GuiBrowserChoice,
    },
    UpdateBodyProperties {
        document: u64,
        body: i64,
    },
    AssignPartAsset {
        document: u64,
        kind: GuiPartAssetKind,
        id: String,
    },
    /// A change of the table of the model states, or a check of it.
    ModelStateTable {
        document: u64,
        request: crate::GuiModelStateTableRequest,
    },
    OpenClearBodyAppearance {
        document: u64,
    },
    SetBodyAppearance {
        document: u64,
        key: String,
        appearance: String,
    },
    OrientView {
        command: crate::GuiOrientCommand,
        fit: bool,
        animate: bool,
    },
    SetViewProjection(crate::GuiViewProjection),
    SetOrientationSelectionLock(bool),
    ViewCommand(crate::GuiViewCommand),
    InspectFile(String),
    KeepDocumentPicture {
        document: u64,
        picture: Option<GuiPreviewImage>,
    },
    ClickModel {
        document: u64,
        pixel: [i32; 2],
        toggle: bool,
        extrude_profile: Option<GuiExtrudeProfilePick>,
    },
    /// Select the target of a context menu without clearing selection on empty space.
    ContextClickModel {
        document: u64,
        pixel: [i32; 2],
    },
    SelectBrowserSketch {
        document: u64,
        sketch: oblikovati_foundation::DocumentSketchId,
        toggle: bool,
    },
    SetSketchVisibility {
        document: u64,
        sketch: oblikovati_foundation::DocumentSketchId,
        visible: bool,
    },
    EditSketch {
        document: u64,
        sketch: oblikovati_foundation::DocumentSketchId,
    },
    SetDocumentProperty(oblikovati_api::wire::SetPropertyArgs),
    OpenIProperties,
    NewPart,
    CreateDocument(crate::GuiDocumentTemplate),
    CreateProjectTemplate(crate::GuiProjectTemplate),
    /// Ask for the component that the views of this drawing template show.
    ChooseLayoutComponent(crate::GuiProjectTemplate),
    /// The answer to that question.
    LayoutComponent(crate::GuiLayoutAnswer),
    /// Load this project file and make it the active project.
    OpenProject(std::path::PathBuf),
    /// Write the file of a new project. The active project stays.
    CreateProject(crate::GuiProjectDraft),
    /// Write the changed folders into the file of a project.
    SaveProject(crate::GuiProjectDraft),
    /// The New window opens and shows the template files of this moment.
    ReadProjectTemplates,
    CaptureWindowPreview,
    CaptureIsometricPreview {
        document: u64,
    },
    Exit,
    ShowHome,
    Recent(crate::GuiRecentAction),
    ActivateWindow(u64),
    NewDocumentWindow,
    CloseDocumentWindow(u64),
    /// Arrange, Horizontal Tile, Vertical Tile, and Restore All of the window menus.
    ArrangeWindows(crate::GuiWindowArrangement),
    ChooseSketchPlane,
    ChooseSketchPlaneForExtrude,
    StartSketchOn(crate::GuiOriginPlaneKind),
    /// A work plane such as `plane/4`, or a plane of a coordinate system such as `ucs/7/plane/xy`.
    StartSketchOnDatum(String),
    OpenOffsetPlane,
    /// Choose a solid face under the pointer, with an origin-plane fallback.
    StartSketchAt {
        document: u64,
        pixel: [i32; 2],
        origin_plane: Option<crate::GuiOriginPlaneKind>,
    },
    FinishSketch,
    OpenExtrude,
    OpenFillet,
    OpenMoveBody,
    OpenShellFeature,
    OpenChamfer,
    /// Open the property panel of an existing feature.
    OpenFeatureEdit(oblikovati_foundation::DatumFeatureId),
    /// Orient the view to the selected planar reference.
    LookAtSelection,
    DeleteSketchSelection,
    ToggleSketchFormat(GuiSketchCurveFormat),
    PlaceSketchTool(crate::GuiSketchTool),
    ConstrainSketch(crate::GuiSketchConstraint),
    SectionView(crate::GuiSectionViewAction),
    SketchMove(crate::GuiSketchMoveAction),
    ComponentCreation(crate::GuiComponentCreationAction),
    /// Place Component: the file, the turn, and the end of the command.
    Placement(crate::GuiPlacementAction),
    CloseComponentProperties,
    /// The Style and Standard Editor, and the style list of the ribbon.
    StyleEditor(crate::GuiStyleEditorAction),
    /// The Table Editor, and the file window for the source of a table.
    Table(crate::GuiTableAction),
    /// Place Constraint, Edit Constraint, and the warning of the solver.
    Relationship(crate::GuiRelationshipAction),
    /// The Appearance Browser and the editors that it opens.
    Appearance(crate::GuiAppearanceAction),
    Material(crate::GuiMaterialAction),
    /// Drive and Modify of a relationship.
    Motion(crate::GuiMotionAction),
    /// Relationship Conflict Analysis.
    Analysis(crate::GuiAnalysisAction),
    /// The Bill of Materials window.
    Bill(crate::GuiBillAction),
    /// Pattern Component and Edit Component Pattern.
    Pattern(crate::GuiPatternAction),
    /// An action in the Copy Components or Mirror Components window.
    CopyComponents(crate::GuiCopyAction),
    SimplifyAssembly(crate::GuiSimplifyAction),
    Dimension(crate::GuiDimensionAction),
    Save,
    UpdatePart,
    SetSelectionMode(GuiSelectionMode),
    OpenSelectionFilter,
    OpenHistoryBrowser,
    JumpHistoryTo {
        document: u64,
        position: i64,
    },
    SetSelectionEnabled {
        kind: crate::GuiSelectionKind,
        enabled: bool,
    },
    MoveSelectionKind {
        from: usize,
        to: usize,
    },
    ResetSelectionFilter,
    Undo,
    Redo,
    Home,
}
