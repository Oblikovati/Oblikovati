// SPDX-License-Identifier: GPL-2.0-only
//! Examples of each `GuiShellAction`. `states` opens the documents and the rows with the number 1.

use crate::*;
use oblikovati_api::{types, wire};
use oblikovati_foundation::{DatumFeatureId, DocumentSketchId};

/// The rows of the browser that `states` shows.
pub(super) const FEATURE: DatumFeatureId = DatumFeatureId(4);
pub(super) const SKETCH: DocumentSketchId = DocumentSketchId(5);

pub(super) fn all() -> Vec<GuiShellAction> {
    [
        commands(),
        settings(),
        themes(),
        documents(),
        files(),
        windows(),
        views(),
        selection(),
        browser(),
        bodies(),
        part_features(),
        sketch_start(),
        sketch_edit(),
        sketch_marks(),
        dimensions(),
        assembly(),
        assembly_windows(),
        drawing(),
    ]
    .concat()
}

fn commands() -> Vec<GuiShellAction> {
    let ids = [
        "Create.Revolve",
        "Sketch.CreateBlock",
        "Assembly.Return",
        "Assembly.ReturnToTop",
        "Drawing.BaseView",
        "Drawing.NewSheet",
    ];
    let mut all: Vec<_> = ids.map(GuiShellAction::Command).into();
    all.extend([
        GuiShellAction::RunCommand("Create.Revolve".into()),
        GuiShellAction::RunAddInRow("row".into()),
        GuiShellAction::Undo,
        GuiShellAction::Redo,
        GuiShellAction::Home,
        GuiShellAction::OpenHistoryBrowser,
        history(1, 0),
        history(1, -1),
        history(2, 0),
    ]);
    all
}

fn history(document: u64, position: i64) -> GuiShellAction {
    GuiShellAction::JumpHistoryTo { document, position }
}

fn settings() -> Vec<GuiShellAction> {
    let mut all: Vec<_> = [1, 2].map(sketch_settings).into();
    all.extend([
        GuiShellAction::SetMarkingMenu(Default::default()),
        GuiShellAction::SetMarkingMenuPreferences(Vec::new(), Default::default()),
        GuiShellAction::SetKeymap(Default::default()),
        GuiShellAction::SetUiScale(Default::default()),
        GuiShellAction::SetPromptFrequency {
            prompt: oblikovati_command_core::ApplicationPrompt::ALL[0],
            frequency: Default::default(),
        },
        GuiShellAction::SetSketchOptions(Default::default()),
        GuiShellAction::SetPartOptions(Default::default()),
    ]);
    all
}

fn sketch_settings(document: u64) -> GuiShellAction {
    GuiShellAction::SetDocumentSketchSettings {
        request_id: 1,
        document,
        expected: Default::default(),
        settings: Default::default(),
    }
}

fn themes() -> Vec<GuiShellAction> {
    let color = |name: &str| GuiShellAction::EditThemeColor {
        name: name.into(),
        token: types::TOKEN_CHROME_ACCENT,
        value: Default::default(),
    };
    let copy = |base: &str| GuiShellAction::DuplicateTheme {
        base: base.into(),
        name: "Copy".into(),
    };
    let scheme =
        |name: &str| GuiShellAction::SetColorScheme(wire::SetColorSchemeArgs { name: name.into() });
    let mut all = Vec::new();
    for name in ["Workshop", "missing"] {
        let theme = name.to_owned();
        all.extend([
            GuiShellAction::SetTheme(theme.clone()),
            color(name),
            copy(name),
            GuiShellAction::DeleteTheme {
                name: theme.clone(),
            },
            GuiShellAction::SaveTheme { name: theme },
        ]);
    }
    all.extend(["Default", "missing"].map(scheme));
    all
}

fn documents() -> Vec<GuiShellAction> {
    let mut all = Vec::new();
    for id in [1, 2, 9] {
        all.extend([
            GuiShellAction::ActivateDocument(wire::ActivateDocumentArgs { id }),
            GuiShellAction::CloseDocument(wire::CloseDocumentArgs { id, force: false }),
            GuiShellAction::LoadFullDocument(id),
            GuiShellAction::OpenDocumentFolder(id),
            GuiShellAction::SetDocumentProperty(wire::SetPropertyArgs {
                document: id,
                ..Default::default()
            }),
            GuiShellAction::SaveDocumentAs(wire::SaveDocumentAsArgs {
                document: id,
                ..Default::default()
            }),
        ]);
    }
    all.extend([
        GuiShellAction::OpenIProperties,
        GuiShellAction::Save,
        GuiShellAction::UpdatePart,
    ]);
    all
}

fn files() -> Vec<GuiShellAction> {
    vec![
        GuiShellAction::OpenTeamWebInBrowser("https://example.org"),
        GuiShellAction::OpenDocument(Default::default()),
        GuiShellAction::OpenDeferredDrawing("/work/a.odd".into()),
        GuiShellAction::NewPart,
        GuiShellAction::CreateDocument(Default::default()),
        GuiShellAction::CreateProjectTemplate(project_template()),
        GuiShellAction::ChooseLayoutComponent(project_template()),
        GuiShellAction::LayoutComponent(GuiLayoutAnswer::Accept),
        GuiShellAction::OpenProject("/work/shop.opj".into()),
        GuiShellAction::CreateProject(Default::default()),
        GuiShellAction::SaveProject(Default::default()),
        GuiShellAction::ReadProjectTemplates,
        GuiShellAction::InspectFile("/work/a.opd".into()),
        GuiShellAction::KeepDocumentPicture {
            document: 1,
            picture: None,
        },
        GuiShellAction::Recent(GuiRecentAction::ClearUnpinned),
        GuiShellAction::CancelModelFile,
    ]
}

fn project_template() -> GuiProjectTemplate {
    GuiProjectTemplate {
        path: "/work/part.opd".into(),
        title: "Part".into(),
        folder: GuiTemplateFolder::Root,
        kind: GuiTemplateKind::Part,
        length_unit: "mm",
        size: 1,
        material: None,
        sheet_preview: None,
    }
}

fn windows() -> Vec<GuiShellAction> {
    vec![
        GuiShellAction::CaptureWindowPreview,
        GuiShellAction::CaptureIsometricPreview { document: 1 },
        GuiShellAction::CaptureIsometricPreview { document: 2 },
        GuiShellAction::Exit,
        GuiShellAction::ShowHome,
        GuiShellAction::ActivateWindow(1),
        GuiShellAction::NewDocumentWindow,
        GuiShellAction::CloseDocumentWindow(1),
        GuiShellAction::ArrangeWindows(GuiWindowArrangement::Cascade),
    ]
}

fn views() -> Vec<GuiShellAction> {
    vec![
        GuiShellAction::OrientView {
            command: GuiOrientCommand::Step(GuiViewStep::Left),
            fit: false,
            animate: false,
        },
        GuiShellAction::SetViewProjection(Default::default()),
        GuiShellAction::SetOrientationSelectionLock(true),
        GuiShellAction::ViewCommand(GuiViewCommand::MarkView),
        GuiShellAction::LookAtSelection,
        GuiShellAction::SectionView(GuiSectionViewAction::Accept),
        GuiShellAction::SetOverlayVisibility(GuiOverlayCategory::Sketches2D, true),
    ]
}

fn selection() -> Vec<GuiShellAction> {
    let kind = GuiSelectionKind::Face;
    let click = |document| GuiShellAction::ClickModel {
        document,
        pixel: [1, 1],
        toggle: false,
        extrude_profile: None,
    };
    let menu = |document| GuiShellAction::ContextClickModel {
        document,
        pixel: [1, 1],
    };
    vec![
        click(1),
        click(2),
        menu(1),
        menu(2),
        GuiShellAction::SetSelectionMode(Default::default()),
        GuiShellAction::OpenSelectionFilter,
        GuiShellAction::SetSelectionEnabled {
            kind,
            enabled: true,
        },
        GuiShellAction::MoveSelectionKind { from: 0, to: 1 },
        GuiShellAction::ResetSelectionFilter,
    ]
}

fn browser() -> Vec<GuiShellAction> {
    let feature = |document, feature| GuiShellAction::SelectBrowserFeature { document, feature };
    let mut all = vec![
        feature(1, FEATURE),
        feature(1, DatumFeatureId(99)),
        feature(2, FEATURE),
        GuiShellAction::OpenFeatureEdit(FEATURE),
        GuiShellAction::OpenFeatureEdit(DatumFeatureId(99)),
    ];
    for (document, sketch) in [(1, SKETCH), (1, DocumentSketchId(99)), (2, SKETCH)] {
        all.extend([
            GuiShellAction::SelectBrowserSketch {
                document,
                sketch,
                toggle: false,
            },
            GuiShellAction::SetSketchVisibility {
                document,
                sketch,
                visible: true,
            },
            GuiShellAction::EditSketch { document, sketch },
        ]);
    }
    all.extend([1, 2].map(|document| GuiShellAction::BrowserChoice {
        document,
        choice: GuiBrowserChoice::CopyPartView(1),
    }));
    all
}

fn bodies() -> Vec<GuiShellAction> {
    let mut all = Vec::new();
    for document in [1, 2] {
        all.extend([
            GuiShellAction::UpdateBodyProperties { document, body: 0 },
            GuiShellAction::AssignPartAsset {
                document,
                kind: GuiPartAssetKind::Material,
                id: "steel".into(),
            },
            GuiShellAction::ModelStateTable {
                document,
                request: crate::GuiModelStateTableRequest::Open,
            },
            GuiShellAction::OpenClearBodyAppearance { document },
            GuiShellAction::SetBodyAppearance {
                document,
                key: "body".into(),
                appearance: "red".into(),
            },
        ]);
    }
    all.extend([
        GuiShellAction::Appearance(GuiAppearanceAction::OpenBrowser),
        GuiShellAction::Appearance(GuiAppearanceAction::CloseBrowser),
        GuiShellAction::Material(crate::GuiMaterialAction::Open("steel".into())),
        GuiShellAction::Material(crate::GuiMaterialAction::Close),
    ]);
    all
}

fn part_features() -> Vec<GuiShellAction> {
    let edit = |document| GuiShellAction::EditFeature {
        document,
        edit: GuiFeatureEdit {
            feature: FEATURE,
            name: "Extrusion1".into(),
            always_suppressed: false,
            condition: None,
            adaptive: false,
            appearance: None,
        },
    };
    vec![
        edit(1),
        edit(2),
        GuiShellAction::OpenOffsetPlane,
        GuiShellAction::OpenExtrude,
        GuiShellAction::OpenFillet,
        GuiShellAction::OpenMoveBody,
        GuiShellAction::OpenShellFeature,
        GuiShellAction::OpenChamfer,
    ]
}

fn block_style(document: u64) -> GuiShellAction {
    GuiShellAction::SetBlockStyle {
        document,
        block: crate::GuiBlockTarget::Definition("Block1".into()),
        style: Default::default(),
    }
}

fn curves_7() -> crate::GuiSpatialCurveStyle {
    crate::GuiSpatialCurveStyle {
        curves: vec![oblikovati_foundation::SketchLocalEntityId(7)],
        ..Default::default()
    }
}

fn curve_style(document: u64) -> GuiShellAction {
    GuiShellAction::SetSpatialCurveStyle {
        document,
        change: curves_7(),
    }
}

fn sketch_start() -> Vec<GuiShellAction> {
    let style = |document| GuiShellAction::SetSketchLineStyle {
        document,
        sketch: SKETCH,
        style: Default::default(),
    };
    vec![
        style(1),
        style(2),
        block_style(1),
        block_style(2),
        curve_style(1),
        curve_style(2),
        GuiShellAction::OpenSpatialCurveStyle(curves_7()),
        GuiShellAction::OpenSpatialCurveStyle(Default::default()),
        GuiShellAction::ChooseSketchPlane,
        GuiShellAction::ChooseSketchPlaneForExtrude,
        GuiShellAction::StartSketchOn(GuiOriginPlaneKind::Xy),
        GuiShellAction::StartSketchOnDatum("plane/4".into()),
        GuiShellAction::StartSketchAt {
            document: 1,
            pixel: [1, 1],
            origin_plane: None,
        },
        GuiShellAction::FinishSketch,
    ]
}

fn sketch_edit() -> Vec<GuiShellAction> {
    vec![
        GuiShellAction::OpenInferenceScope,
        GuiShellAction::SetInferenceScope(Default::default()),
        GuiShellAction::OpenPreciseInput,
        GuiShellAction::ClosePreciseInput,
        GuiShellAction::EnterPrecisePoint(GuiPrecisePoint {
            at: [0.; 2],
            from_triad: false,
        }),
        GuiShellAction::PreviewPrecisePoint(None),
        GuiShellAction::PreciseTriad(GuiTriadStep::Reset),
        GuiShellAction::Line(GuiLineChoice::Finish),
        GuiShellAction::SketchPattern(crate::GuiPatternMenuChoice::Continue),
        GuiShellAction::Offset(crate::GuiOffsetChoice::Continue),
        GuiShellAction::SketchImage(crate::GuiSketchImageAction::CancelFile),
        GuiShellAction::SketchImport(crate::GuiSketchImportAction::Cancel),
        GuiShellAction::CurveFormat(crate::GuiCurveFormatAction::Close),
        GuiShellAction::PathText(crate::GuiPathTextAction::Update),
        GuiShellAction::ToggleCenterPointFormat,
        GuiShellAction::ToggleSketchFormat(view_models::sketch::GuiSketchCurveFormat::Construction),
        GuiShellAction::PlaceSketchTool(GuiSketchTool::Line),
        GuiShellAction::PlaceSketchTool(GuiSketchTool::Point),
        GuiShellAction::ConstrainSketch(GuiSketchConstraint::Fix),
        GuiShellAction::DeleteSketchSelection,
        GuiShellAction::Measure(GuiMeasureChoice::Done),
        GuiShellAction::SubdivCheck(crate::PropertyPanelEvent::Ok),
        GuiShellAction::SketchMove(GuiSketchMoveAction::Start),
        GuiShellAction::SketchMove(GuiSketchMoveAction::Done),
    ]
}

fn sketch_marks() -> Vec<GuiShellAction> {
    vec![
        GuiShellAction::HideSketchConstraint(1),
        GuiShellAction::RemoveSpatialRelations(vec![1]),
        GuiShellAction::RemoveSketchRelations(vec![1]),
        GuiShellAction::SketchPickCue(GuiPickCueChoice::Choose(0)),
        GuiShellAction::SetSketchConstraintMarks(true),
        GuiShellAction::SetConstraintFilters(Default::default()),
        GuiShellAction::CloseConstraintFilters,
        GuiShellAction::CurvatureSettings(GuiCurvatureChange::Open),
        GuiShellAction::SplineTension(crate::GuiTensionChange::Cancel),
        GuiShellAction::AnswerCloseLoop(true),
        GuiShellAction::SketchDoctor(GuiDoctorStep::Next),
        GuiShellAction::ShowOnlySketch(true),
        GuiShellAction::DismissConstraintDialog,
        GuiShellAction::MakeRefusedDimensionDriven,
    ]
}

fn dimensions() -> Vec<GuiShellAction> {
    let change = GuiDimensionPropertiesChange {
        document: 1,
        parameter: 1,
        settings: None,
        dimension: None,
        close: true,
    };
    let mut all: Vec<_> = [
        GuiDimensionAction::Start,
        GuiDimensionAction::SetMeasure("Radius".into()),
        GuiDimensionAction::ToggleSelectedDriven,
        GuiDimensionAction::OpenProperties,
        GuiDimensionAction::CloseProperties,
        GuiDimensionAction::DismissRefusal,
        GuiDimensionAction::ApplyProperties(change.into()),
        GuiDimensionAction::SetDisplay("value"),
    ]
    .map(GuiShellAction::Dimension)
    .into();
    all.push(GuiShellAction::EditDimensionValue(GuiDimensionValue {
        sketch: 5,
        constraint: 1,
        expression: "1 mm".into(),
    }));
    all
}

fn assembly() -> Vec<GuiShellAction> {
    vec![
        GuiShellAction::OpenAssemblyBom,
        GuiShellAction::AnswerSuppression(true),
        GuiShellAction::Placement(GuiPlacementAction::End),
        GuiShellAction::ComponentCreation(GuiComponentCreationAction::Cancel),
        GuiShellAction::CloseComponentProperties,
    ]
}

fn assembly_windows() -> Vec<GuiShellAction> {
    vec![
        GuiShellAction::Relationship(GuiRelationshipAction::Close),
        GuiShellAction::Motion(GuiMotionAction::Close),
        GuiShellAction::Analysis(GuiAnalysisAction::Close),
        GuiShellAction::Bill(GuiBillAction::Close),
        GuiShellAction::Pattern(GuiPatternAction::Close),
        GuiShellAction::CopyComponents(GuiCopyAction::Close),
        GuiShellAction::SimplifyAssembly(GuiSimplifyAction::Close),
    ]
}

fn drawing() -> Vec<GuiShellAction> {
    let pick = GuiSheetPick {
        drawing: 1,
        sheet_mm: [0.; 2],
        mm_per_pixel: 1.,
        double_click: false,
        from_mm: None,
        text: None,
    };
    vec![
        GuiShellAction::DrawingSheet(GuiDrawingSheetAction::NextSheet { drawing: 1 }),
        GuiShellAction::PickSheet(pick),
        GuiShellAction::OpenSheetMenu(pick),
        GuiShellAction::PointAtSheet(1, [0.; 2]),
        GuiShellAction::AnswerDrawingPrompt(true),
        GuiShellAction::EditText(GuiTextEdit::Accept),
        GuiShellAction::CloseSheetNotice,
        GuiShellAction::StyleEditor(GuiStyleEditorAction::Close),
        GuiShellAction::StyleEditor(GuiStyleEditorAction::Assign(None)),
        GuiShellAction::Table(GuiTableAction::Close),
        GuiShellAction::Table(GuiTableAction::Source(None)),
    ]
}
