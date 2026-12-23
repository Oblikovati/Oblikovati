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
    OpenInferenceScope,
    SetInferenceScope(oblikovati_api::wire::SketchInferenceScopeView),
    ExplodeSketchContext {
        token: u64,
        instance: oblikovati_foundation::SketchLocalEntityId,
    },
    DrawingSheet(GuiDrawingSheetAction),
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
    SetPromptMode {
        id: crate::GuiPromptId,
        mode: crate::GuiPromptMode,
    },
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
    StartSketchOn(crate::GuiOriginPlaneKind),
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
    OpenFilletEdit(oblikovati_foundation::DatumFeatureId),
    OpenChamferEdit(oblikovati_foundation::DatumFeatureId),
    /// Orient the view to the selected planar reference.
    LookAtSelection,
    /// Reopen an existing extrusion's distance draft.
    OpenExtrudeEdit(oblikovati_foundation::DatumFeatureId),
    DeleteSketchSelection,
    ToggleSketchFormat(GuiSketchCurveFormat),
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
