// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use oblikovati_api::wire::MarkingMenuView;
use oblikovati_command_core::MarkingMenuDisplay;
#[derive(Clone, Debug, PartialEq)]
pub enum GuiShellAction {
    /// Invoke a catalog command by its canonical ID (e.g. `"Create.Revolve"`).
    Command(&'static str),
    OpenTeamWebInBrowser(&'static str),
    OpenDocumentFolder(u64),
    SetMarkingMenu(oblikovati_api::wire::SetMarkingMenuArgs),
    SetMarkingMenuPreferences(Vec<MarkingMenuView>, MarkingMenuDisplay),
    SetKeymap(oblikovati_command_core::KeymapPreferences),
    PlaceSketchBlock(String),
    SelectBlockGeometry(bool),
    OpenInferenceScope,
    SelectInferenceGeometry(Option<Vec<u64>>),
    SetInferenceScope(oblikovati_api::wire::SketchInferenceScopeView),
    CreateSketchBlock(String),
    ExplodeSketchBlock {
        document: u64,
        sketch: oblikovati_foundation::DocumentSketchId,
        instance: oblikovati_foundation::SketchLocalEntityId,
    },
    ExplodeSketchContext {
        token: u64,
        instance: oblikovati_foundation::SketchLocalEntityId,
    },
    SetDocumentUnits {
        document: u64,
        request: oblikovati_api::wire::SetDocumentUnitsArgs,
    },
    CreateDrawingBaseView(Box<GuiBaseViewRequest>),
    CreateDrawingProjectedViews(Box<GuiProjectedViewsCreateRequest>),
    CreateDrawingAuxiliaryView(Box<GuiAuxiliaryViewRequest>),
    CreateDrawingDetailView(Box<GuiDetailViewRequest>),
    EditDrawingDetailProperties(GuiDetailPropertiesEditRequest),
    DrawingSheet(GuiDrawingSheetAction),
    SetDrawingViewAlignment(GuiDrawingViewAlignmentRequest),
    PlaceComponent {
        assembly: u64,
        request: oblikovati_api::wire::PlaceOccurrenceArgs,
    },
    PlaceComponentFile {
        assembly: u64,
        path: String,
        name: String,
    },
    OpenAssemblyBom,
    PreviewComponent(Option<(u64, u64)>),
    PreviewComponentFile {
        assembly: u64,
        path: String,
    },
    PreviewDrawingBaseView(Option<Box<GuiBaseViewRequest>>),
    PreviewDrawingProjectedViews(Option<Box<GuiProjectedViewsCreateRequest>>),
    PreviewDrawingAuxiliaryView(Option<Box<GuiAuxiliaryViewRequest>>),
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
    /// Hide or restore surrounding model bodies while a sketch is edited.
    SetSketchIsolation(bool),
    SetOverlayVisibility(crate::GuiOverlayCategory, bool),
    SetPartOptions(oblikovati_command_core::PartApplicationOptions),
    SetPromptMode {
        id: crate::GuiPromptId,
        mode: crate::GuiPromptMode,
    },
    DismissSketchPlacementFailure,
    SelectSketchHudField(usize),
    /// Turn new points into center points, or back.
    ToggleCenterPointFormat,
    SetCenterPoint {
        point: u64,
        center: bool,
    },
    DeleteSketchRelation(u64),
    DismissConstraintDialog,
    DeleteContextConstraintGlyph {
        token: u64,
        glyph: oblikovati_foundation::SketchConstraintId,
    },
    SelectSketchContextCandidate {
        token: u64,
        entity: oblikovati_foundation::SketchLocalEntityId,
    },
    SelectSketchContextDimension {
        token: u64,
        dimension: oblikovati_foundation::SketchConstraintId,
    },
    SelectContextConstraintGlyph {
        token: u64,
        glyph: oblikovati_foundation::SketchConstraintId,
    },
    HideContextConstraintGlyph {
        token: u64,
        glyph: oblikovati_foundation::SketchConstraintId,
    },
    SetContextConstraintGlyphs {
        token: u64,
        shown: bool,
    },
    DismissSketchContext {
        token: u64,
    },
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
    OpenClearBodyAppearance {
        document: u64,
    },
    ClearSelectedFaceAppearance {
        document: u64,
        keys: Vec<String>,
    },
    ClearSelectedMixedAppearance {
        document: u64,
        body_keys: Vec<String>,
        face_keys: Vec<String>,
    },
    ClearSelectedBodyAppearance {
        document: u64,
        keys: Vec<String>,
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
    SelectBrowserBlock {
        document: u64,
        sketch: oblikovati_foundation::DocumentSketchId,
        instance: oblikovati_foundation::SketchLocalEntityId,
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
    Parameter {
        mutation: GuiParameterMutation,
        request: oblikovati_api::wire::ParameterSetArgs,
    },
    SetDocumentProperty(oblikovati_api::wire::SetPropertyArgs),
    OpenIProperties,
    OpenModelStateTable,
    NewPart,
    CreateDocument(crate::GuiDocumentTemplate),
    CreateProjectTemplate(crate::GuiProjectTemplate),
    ProjectFile(GuiProjectAction),
    DrawingLayout(GuiDrawingLayoutAction),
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
    ChooseSketchPlane,
    ChooseSketchPlaneForExtrude,
    MeasureSelectedFace {
        document: u64,
        key: String,
    },
    OpenFaceProperties {
        document: u64,
        key: String,
    },
    CloseFaceProperties,
    StartSketchOnSelectedFace {
        document: u64,
        key: String,
    },
    StartSketchOn(crate::GuiOriginPlaneKind),
    StartSketchOnWorkPlane(oblikovati_foundation::DatumFeatureId),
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
    OpenMoveBodyEdit(oblikovati_foundation::DatumFeatureId),
    OpenShellFeature,
    OpenShellEdit(oblikovati_foundation::DatumFeatureId),
    OpenChamfer,
    OpenFilletEdit(oblikovati_foundation::DatumFeatureId),
    OpenChamferEdit(oblikovati_foundation::DatumFeatureId),
    /// Orient the view to the selected planar reference.
    LookAtSelection,
    CreateFillet(GuiFilletRequest),
    CreateChamfer(GuiFilletRequest),
    /// Reopen an existing extrusion's distance draft.
    OpenExtrudeEdit(oblikovati_foundation::DatumFeatureId),
    /// Commit the chosen sketch profile through the document owner.
    Extrude {
        document: u64,
        sketch: oblikovati_foundation::DocumentSketchId,
        profile: i64,
        distance: String,
        second_distance: Option<String>,
        direction: crate::GuiExtrudeDirection,
    },
    DeleteSketchSelection,
    ToggleSketchFormat(GuiSketchCurveFormat),
    SetSketchEntityFormat(GuiSketchEntityFormatPatch),
    PlaceSketchTool(crate::GuiSketchTool),
    ConstrainSketch(crate::GuiSketchConstraint),
    SectionView(crate::GuiSectionViewAction),
    SketchMove(crate::GuiSketchMoveAction),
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
    CommandBar(crate::GuiCommandBarAction),
}
