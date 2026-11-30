// SPDX-License-Identifier: GPL-2.0-only
use oblikovati_api::wire::MarkingMenuView;
use oblikovati_model::marking_menu::MarkingMenuDisplay;
#[derive(Clone, Debug, PartialEq)]
pub enum GuiShellAction {
    OpenTeamWebInBrowser(&'static str),
    OpenDocumentFolder(u64),
    SetMarkingMenu(oblikovati_api::wire::SetMarkingMenuArgs),
    SetMarkingMenuPreferences(Vec<MarkingMenuView>, MarkingMenuDisplay),
    SetKeymap(oblikovati_model::keymap::KeymapPreferences),
    PlaceSketchBlock(String),
    SelectBlockGeometry(bool),
    OpenInferenceScope,
    SelectInferenceGeometry(Option<Vec<u64>>),
    SetInferenceScope(oblikovati_api::wire::SketchInferenceScopeView),
    CreateSketchBlock(String),
    ExplodeSketchBlock {
        document: u64,
        sketch: oblikovati_model::document_sketch::DocumentSketchId,
        instance: oblikovati_model::sketch::SketchEntityId,
    },
    ExplodeSketchContext {
        token: u64,
        instance: oblikovati_model::sketch::SketchEntityId,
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
    DrawingSection(GuiDrawingSectionAction),
    DrawingBreak(GuiDrawingBreakAction),
    DrawingBreakOut(GuiDrawingBreakOutAction),
    DrawingSlice(GuiDrawingSliceAction),
    DrawingOverlay(GuiDrawingOverlayAction),
    DrawingCrop(GuiDrawingCropAction),
    DrawingDimension(GuiDrawingDimensionAction),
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
    AssemblyPlacement(crate::GuiAssemblyPlacementAction),
    OpenAssemblyBom,
    PreviewComponent(Option<(u64, u64)>),
    PreviewComponentFile {
        assembly: u64,
        path: String,
    },
    PreviewDrawingBaseView(Option<Box<GuiBaseViewRequest>>),
    PreviewDrawingProjectedViews(Option<Box<GuiProjectedViewsCreateRequest>>),
    PreviewDrawingAuxiliaryView(Option<Box<GuiAuxiliaryViewRequest>>),
    SetUiScale(oblikovati_model::ui_scale::UiScaleOptions),
    SetPromptFrequency {
        prompt: oblikovati_model::application_prompts::ApplicationPrompt,
        frequency: oblikovati_model::application_prompts::PromptFrequency,
    },
    SetSketchOptions(oblikovati_model::application_options::SketchApplicationOptions),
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
    ViewVisibility(crate::GuiViewVisibilityAction),
    SectionView(crate::GuiSectionViewAction),
    SetPartOptions(oblikovati_model::application_options::PartApplicationOptions),
    SketchMove(crate::GuiSketchMoveAction),
    SketchCopy(crate::GuiSketchCopyAction),
    SketchRotate(crate::GuiSketchRotateAction),
    SketchScale(crate::GuiSketchScaleAction),
    SketchStretch(crate::GuiSketchStretchAction),
    SetPromptMode {
        id: crate::GuiPromptId,
        mode: crate::GuiPromptMode,
    },
    SketchChamfer(crate::GuiSketchChamferAction),
    SketchTrim(crate::GuiSketchTrimAction),
    SketchCurvature(crate::GuiCurvatureAction),
    SketchSpline(crate::GuiSplineAction),
    SketchText(crate::GuiSketchTextAction),
    PreviewSketchPattern(Option<oblikovati_model::history::SketchRectangularPatternRequest>),
    CreateSketchPattern(oblikovati_model::history::SketchRectangularPatternRequest),
    OpenSketchPattern {
        sketch: oblikovati_model::document_sketch::DocumentSketchId,
        pattern: oblikovati_model::sketch::SketchEntityId,
    },
    PreviewSketchPatternEdit {
        pattern: oblikovati_model::sketch::SketchEntityId,
        request: oblikovati_model::history::SketchRectangularPatternRequest,
    },
    EditSketchPattern {
        pattern: oblikovati_model::sketch::SketchEntityId,
        request: oblikovati_model::history::SketchRectangularPatternRequest,
    },
    LineCommand(crate::GuiLineCommand),
    PrecisePoint(crate::GuiPrecisePoint),
    PreciseTriad(crate::GuiTriadCommand),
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
        glyph: oblikovati_model::sketch::SketchConstraintId,
    },
    SelectSketchContextCandidate {
        token: u64,
        entity: oblikovati_model::sketch::SketchEntityId,
    },
    SelectSketchContextDimension {
        token: u64,
        dimension: oblikovati_model::sketch::SketchConstraintId,
    },
    SelectContextConstraintGlyph {
        token: u64,
        glyph: oblikovati_model::sketch::SketchConstraintId,
    },
    HideContextConstraintGlyph {
        token: u64,
        glyph: oblikovati_model::sketch::SketchConstraintId,
    },
    SetContextConstraintGlyphs {
        token: u64,
        shown: bool,
    },
    DismissSketchContext {
        token: u64,
    },
    Inspect(crate::GuiInspectAction),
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
        feature: oblikovati_model::feature::FeatureId,
    },
    EditFeature {
        document: u64,
        edit: crate::GuiFeatureEdit,
    },
    SetSketchLineStyle {
        document: u64,
        sketch: oblikovati_model::document_sketch::DocumentSketchId,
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
    EditDocumentAppearance(crate::GuiAppearanceEdit),
    EditDocumentMaterial(Box<crate::GuiMaterialEdit>),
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
        sketch: oblikovati_model::document_sketch::DocumentSketchId,
        toggle: bool,
    },
    SelectBrowserBlock {
        document: u64,
        sketch: oblikovati_model::document_sketch::DocumentSketchId,
        instance: oblikovati_model::sketch::SketchEntityId,
        toggle: bool,
    },
    SetSketchVisibility {
        document: u64,
        sketch: oblikovati_model::document_sketch::DocumentSketchId,
        visible: bool,
    },
    EditSketch {
        document: u64,
        sketch: oblikovati_model::document_sketch::DocumentSketchId,
    },
    Parameter {
        mutation: GuiParameterMutation,
        request: oblikovati_api::wire::ParameterSetArgs,
    },
    SetDocumentProperty(oblikovati_api::wire::SetPropertyArgs),
    OpenIProperties,
    OpenModelStateTable,
    VerifyModelStateTable {
        document: u64,
        request: oblikovati_api::wire::SetModelStateTableArgs,
    },
    SetModelStateTable {
        document: u64,
        request_id: u64,
        request: oblikovati_api::wire::SetModelStateTableArgs,
    },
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
    StartSketchOnWorkPlane(oblikovati_model::feature::FeatureId),
    SpatialSketch(crate::GuiSpatialSketchAction),
    OpenOffsetPlane,
    WorkAxis(crate::GuiWorkAxisAction),
    WorkPlane(crate::GuiWorkPlaneAction),
    FitMeshFace(crate::GuiFitMeshFaceAction),
    CopyComponents(crate::GuiCopyComponentsAction),
    CopyObject(crate::GuiCopyObjectAction),
    BendPart(crate::GuiBendPartAction),
    FreeformBox(crate::GuiFreeformBoxAction),
    FreeformSphere(crate::GuiFreeformSphereAction),
    FreeformCylinder(crate::GuiFreeformCylinderAction),
    FreeformTorus(crate::GuiFreeformTorusAction),
    FreeformQuadball(crate::GuiFreeformQuadballAction),
    FreeformPlane(crate::GuiFreeformPlaneAction),
    FreeformFace(crate::GuiFreeformFaceAction),
    FreeformThicken(crate::GuiFreeformThickenAction),
    FreeformFlatten(crate::GuiFreeformFlattenAction),
    Freeform(crate::GuiFreeformAction),
    Simplify(crate::GuiSimplifyAction),
    Ipart(crate::GuiIpartAction),
    ValidateOffsetPlane {
        document: u64,
        offset: String,
    },
    CreateOffsetPlane {
        document: u64,
        base: GuiOffsetPlaneBase,
        offset: String,
    },
    /// Choose a solid face under the pointer, with an origin-plane fallback.
    StartSketchAt {
        document: u64,
        pixel: [i32; 2],
        origin_plane: Option<crate::GuiOriginPlaneKind>,
    },
    FinishSketch,
    OpenExtrude,
    Revolve(crate::GuiRevolveAction),
    Sweep(crate::GuiSweepAction),
    Loft(crate::GuiLoftAction),
    Coil(crate::GuiCoilAction),
    Emboss(crate::GuiEmbossAction),
    ContentCenterFeature(crate::GuiContentCenterAction),
    Derive(crate::GuiDeriveAction),
    Rib(crate::GuiRibAction),
    Decal(crate::GuiDecalAction),
    Import(crate::GuiImportAction),
    Unwrap(crate::GuiUnwrapAction),
    OpenFillet,
    OpenMoveBody,
    OpenMoveBodyEdit(oblikovati_model::feature::FeatureId),
    SetMoveBodyPickTarget(crate::GuiMoveBodyPickTarget),
    PreviewMoveBody(Option<GuiMoveBodyRequest>),
    CreateMoveBody(GuiMoveBodyRequest),
    /// Open, pick, preview, or commit Part Modify features (Hole, Slot, Combine, Draft, Thread, Delete Face, Thicken/Offset, Direct Edit, Split, Mark).
    Hole(crate::GuiHoleAction),
    Slot(crate::GuiSlotAction),
    Combine(crate::GuiCombineAction),
    Draft(crate::GuiDraftAction),
    Thread(crate::GuiThreadAction),
    DeleteFace(crate::GuiDeleteFaceAction),
    ReplaceFace(crate::GuiReplaceFaceAction),
    ThickenOffset(crate::GuiThickenOffsetAction),
    Stitch(crate::GuiStitchAction),
    DirectEdit(crate::GuiDirectEditAction),
    Split(crate::GuiSplitAction),
    SurfaceTrim(crate::GuiSurfaceTrimAction),
    Sculpt(crate::GuiSculptAction),
    Mark(crate::GuiMarkAction),
    Finish(crate::GuiFinishAction),
    IMate(crate::GuiIMateAction),
    ExportObjects(crate::GuiExportObjectsAction),
    ExtractIFeature(crate::GuiExtractIFeatureAction),
    InsertIFeature(crate::GuiInsertIFeatureAction),
    ShapeGenerator(crate::GuiShapeGeneratorAction),
    RuledSurface(crate::GuiRuledSurfaceAction),
    Ucs(crate::GuiUcsAction),
    WorkPoint(crate::GuiWorkPointAction),
    ExtendSurface(crate::GuiExtendSurfaceAction),
    BoundaryPatch(crate::GuiBoundaryPatchAction),
    CircularPattern(crate::GuiCircularPatternAction),
    Mirror(crate::GuiMirrorAction),
    AssemblyConstraint(crate::GuiAssemblyConstraintAction),
    AssemblyJoint(Box<crate::GuiAssemblyJointAction>),
    AssemblyInPlace(crate::GuiAssemblyInPlaceAction),
    AssemblyMirror(crate::GuiAssemblyMirrorAction),
    AssemblyPattern(crate::GuiAssemblyPatternAction),
    RectangularPattern(crate::GuiRectangularPatternAction),
    SketchDrivenPattern(crate::GuiSketchDrivenPatternAction),
    RepairBodies(crate::GuiRepairBodiesAction),
    /// Selection mode, preview, or commit for Part Modify Fillet v2.
    FilletV2(crate::GuiFilletV2Action),
    ChamferV2(crate::GuiChamferV2Action),
    ShellV2(crate::GuiShellV2Action),
    OpenShellFeature,
    OpenShellEdit(oblikovati_model::feature::FeatureId),
    PreviewShellFeature(Option<GuiShellFeatureRequest>),
    CreateShellFeature(GuiShellFeatureRequest),
    OpenChamfer,
    OpenFilletEdit(oblikovati_model::feature::FeatureId),
    OpenChamferEdit(oblikovati_model::feature::FeatureId),
    PreviewFilletEdit(GuiFilletEditRequest),
    EditFilletRadius(GuiFilletEditRequest),
    PreviewChamferEdit(GuiFilletEditRequest),
    EditChamferDistance(GuiFilletEditRequest),
    /// Orient the view to the selected planar reference.
    LookAtSelection,
    /// Show or clear a private fillet candidate.
    PreviewFillet(Option<GuiFilletRequest>),
    /// Show or clear a private chamfer candidate.
    PreviewChamfer(Option<GuiFilletRequest>),
    /// Commit a fillet after validating its selected edges and radius.
    CreateFillet(GuiFilletRequest),
    /// Commit a chamfer after validating its selected edges and distance.
    CreateChamfer(GuiFilletRequest),
    /// Reopen an existing extrusion's distance draft.
    OpenExtrudeEdit(oblikovati_model::feature::FeatureId),
    /// Commit an existing extrusion's distance through the typed lifecycle operation.
    EditExtrudeDistance(GuiExtrudeEditRequest),
    /// Preview an existing extrusion on a private candidate.
    PreviewExtrudeEdit(GuiExtrudeEditRequest),
    /// Commit the chosen sketch profile through the document owner.
    Extrude {
        document: u64,
        sketch: oblikovati_model::document_sketch::DocumentSketchId,
        profile: i64,
        distance: String,
        second_distance: Option<String>,
        direction: crate::GuiExtrudeDirection,
    },
    /// Show or clear a transient extrusion preview.
    PreviewExtrude(Option<GuiExtrudePreview>),
    /// Accept a certified extrusion draft and its optional new body name.
    CommitExtrudeDraft(Box<GuiExtrudePreview>, Option<String>, bool),
    ValidateExtrudeDistance {
        document: u64,
        distance: String,
        second_distance: Option<String>,
    },
    DeleteSketchSelection,
    ToggleSketchFormat(oblikovati_model::sketch::SketchCurveFormat),
    PlaceSketchTool(crate::GuiSketchTool),
    ConstrainSketch(crate::GuiSketchConstraint),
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
mod asset_kind;
mod browser_choice;
mod drawing_section;
#[path = "commands_enabled.rs"]
mod enabled;
mod feature_requests;
mod line_style;
mod misc;
mod parameter_mutation;
mod presentation;
mod reexports;
mod state;
pub use reexports::*;
#[cfg(test)]
#[path = "../tests/commands/unit.rs"]
mod tests;
