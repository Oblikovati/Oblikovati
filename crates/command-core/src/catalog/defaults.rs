// SPDX-License-Identifier: GPL-2.0-only
//! Seed `CommandCatalog` directly from `CommandVocabulary` plus `CreateCommandArgs` conversion.

mod primitives;
mod window_tools;

use super::{CommandAvailability, CommandCatalog, CommandDescriptor, search_breadcrumbs};
use crate::cmdline::{CommandContext, CommandSpec, CommandVocabulary};
use oblikovati_api::{
    types::{
        ASSEMBLY_RIBBON, BASE_ENVIRONMENT, DRAWING_RIBBON, Environment, LARGE_ICON_BUTTON,
        PART_RIBBON, RibbonKey, SKETCH_ENVIRONMENT, SKETCH3_D_ENVIRONMENT,
    },
    wire::CreateCommandArgs,
};

const SINGLE_LETTER_ALIASES: &[(&str, &str)] = &[
    ("Sketch.Line", "L"),
    ("Sketch.Circle", "C"),
    ("Sketch3D.Trim", "X"),
    ("Create.Extrude", "E"),
    ("Create.Revolve", "R"),
    ("Modify.Fillet", "F"),
    ("edit.undo", "U"),
];

impl CommandCatalog {
    /// Construct a catalog seeded directly from [`crate::CommandVocabulary`].
    ///
    /// # Examples
    /// ```
    /// use oblikovati_command_core::CommandCatalog;
    /// let catalog = CommandCatalog::with_canonical_defaults();
    /// assert!(catalog.get("View.ZoomAll").is_some());
    /// ```
    pub fn with_canonical_defaults() -> Self {
        let mut catalog = Self::new();
        catalog.seed_missing_defaults();
        catalog
    }

    /// Seed any [`crate::CommandVocabulary`] default descriptor whose ID is not yet registered.
    ///
    /// Vertical slices registered beforehand keep their domain-owned descriptors; vocabulary
    /// commands without a dedicated slice become discoverable and executable in the live catalog.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::CommandCatalog;
    /// let mut catalog = CommandCatalog::new();
    /// catalog.seed_missing_defaults();
    /// assert!(catalog.get("View.ZoomAll").is_some());
    /// ```
    pub fn seed_missing_defaults(&mut self) {
        self.seed_missing_defaults_matching(|_| true);
    }

    /// Seed [`crate::CommandVocabulary`] default descriptors matching `predicate` whose ID is not
    /// yet registered.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::CommandCatalog;
    /// let mut catalog = CommandCatalog::new();
    /// catalog.seed_missing_defaults_matching(|id| id == "View.ZoomAll");
    /// assert!(catalog.get("View.ZoomAll").is_some());
    /// assert!(catalog.get("Create.Decal").is_none());
    /// ```
    pub fn seed_missing_defaults_matching(&mut self, predicate: impl Fn(&str) -> bool) {
        for desc in canonical_default_descriptors() {
            if predicate(&desc.id) && !self.entries.contains_key(&desc.id) {
                self.register(desc)
                    .expect("CommandVocabulary entries are unique and valid");
            }
        }
        search_breadcrumbs::enrich_search_breadcrumbs(self, &predicate);
    }
}

fn canonical_default_descriptors() -> Vec<CommandDescriptor> {
    CommandVocabulary::default_vocabulary()
        .entries()
        .iter()
        .map(descriptor_from_spec)
        .chain(primitives::descriptors())
        .collect()
}

fn descriptor_from_spec(spec: &CommandSpec) -> CommandDescriptor {
    let (ribbon, environment, availability) = context_mapping(spec.context);
    let mut desc = CommandDescriptor::builtin(spec.action_id, display_name_for(spec));
    desc.ribbon = ribbon;
    desc.tab = ribbon_tab_for(spec).into();
    desc.category = ribbon_panel_for(spec).into();
    desc.environment = environment;
    desc.availability = availability;
    desc.alias = single_letter_alias(spec.action_id)
        .unwrap_or(spec.canonical)
        .into();
    desc.tooltip = spec.summary.into();
    desc.tooltip_title = desc.display_name.clone();
    desc.tooltip_expanded = spec.example.into();
    desc.keywords = spec_keywords(spec);
    if matches!(spec.action_id, "Sketch.Line" | "Create.Extrude") {
        desc.button_style = LARGE_ICON_BUTTON;
    }
    desc
}

fn context_mapping(ctx: CommandContext) -> (RibbonKey, Environment, CommandAvailability) {
    let (env, avail) = match ctx {
        CommandContext::Global => (BASE_ENVIRONMENT, CommandAvailability::Always),
        CommandContext::Sketch2D => (
            SKETCH_ENVIRONMENT,
            CommandAvailability::RequiresEnvironment(SKETCH_ENVIRONMENT),
        ),
        CommandContext::Sketch3D => (
            SKETCH3_D_ENVIRONMENT,
            CommandAvailability::RequiresEnvironment(SKETCH3_D_ENVIRONMENT),
        ),
        _ => (
            BASE_ENVIRONMENT,
            CommandAvailability::RequiresActiveDocument,
        ),
    };
    (ribbon_for(ctx), env, avail)
}

fn ribbon_for(ctx: CommandContext) -> RibbonKey {
    match ctx {
        CommandContext::Assembly => ASSEMBLY_RIBBON,
        CommandContext::Drawing => DRAWING_RIBBON,
        _ => PART_RIBBON,
    }
}

const DISPLAY_NAME_OVERRIDES: &[(&str, &str)] = &[
    ("Sketch.Smooth", "Smooth (G2)"),
    ("Sketch3D.Smooth", "Smooth (G2)"),
    ("Sketch3D.Collinear", "Colinear"),
    ("Sketch3D.ParallelX", "X Parallel"),
    ("Sketch3D.ParallelY", "Y Parallel"),
    ("Sketch3D.ParallelZ", "Z Parallel"),
    ("Sketch3D.ParallelXY", "XY Parallel"),
    ("Sketch3D.ParallelYZ", "YZ Parallel"),
    ("Sketch3D.ParallelXZ", "XZ Parallel"),
    ("Sketch3D.OnFace", "On Face"),
    ("Sketch3D.ShowConstraints", "Show Constraints"),
    ("Sketch3D.ShowAllConstraints", "Show All Constraints"),
    ("Sketch3D.HideAllConstraints", "Hide All Constraints"),
    ("Sketch3D.ConstraintVisibility", "Constraint Visibility"),
    ("Sketch3D.Start", "Start 3D Sketch"),
    ("Sketch3D.Edit", "Edit 3D Sketch"),
    ("Sketch3D.EquationCurve", "Equation Curve"),
    ("Freeform.ModifyCrease", "Modify Subdiv Crease"),
    ("View.ConstructionSurfaces", "Construction Surfaces"),
    ("Select.PickObject", "Pick Object"),
    ("Select.PickByLayer", "Pick by Layer"),
    ("Select.PickSet", "Pick Selection Set"),
    ("Select.CreateSet", "Create Selection Set"),
    ("Select.SelectionSets", "Selection Sets"),
    ("Select.PickTemplate", "Pick Template"),
    ("Select.PickLocator", "Pick Locator"),
    ("Select.PickChain", "Pick Chain"),
    ("Select.PickComponent", "Pick Component"),
    ("Select.PickReference", "Pick Reference"),
    ("Select.PickCurveOnSurface", "Pick Curve on Surface"),
    ("Select.PickEditPoint", "Pick Edit Point"),
    ("Select.PickVisible", "Pick Visible"),
    ("Select.PickSubdiv", "Pick Subdiv"),
    ("Select.PickCv", "Pick CV"),
    ("Select.PickEdge", "Pick Edge"),
    ("Select.PickFace", "Pick Face"),
    ("Select.PickHull", "Pick Hull"),
    ("Select.PickFaceLoop", "Pick Face Loop"),
    ("Select.PickSubdivEdgeLoop", "Pick Subdiv Edge Loop"),
    (
        "Select.PickSubdivEdgeLoopFromEdge",
        "Pick Subdiv Edge Loop From Edge",
    ),
    ("Select.PickAllObjects", "Pick All Objects"),
    ("Select.PickNothing", "Pick Nothing"),
    ("Select.Grow", "Grow Current Selection"),
    ("Select.Shrink", "Shrink Current Selection"),
    ("View.BoundingBox", "Bounding Box"),
    ("View.DrawStyle", "Draw Style"),
    ("View.DrawPrecision", "Draw Precision"),
    ("View.Toggles", "Toggles"),
    ("View.Show", "Show"),
    ("View.ShadedAntiAlias", "Shaded Anti-Alias"),
    ("View.WireframeAntiAlias", "Wireframe Anti-Alias"),
    ("View.DisplayControl", "Display Control"),
    ("Inspect.EdgeContinuityBadges", "Edge Continuity Badges"),
    ("Inspect.MeasureDistance", "Measure Distance"),
    ("Inspect.MeasureRadius", "Measure Radius"),
    ("Inspect.MeasureDiameter", "Measure Diameter"),
    ("Inspect.MeasureAngle", "Measure Angle"),
    ("Inspect.ClosestPoint", "Closest Point"),
    ("Inspect.DynamicSection", "Dynamic Section"),
    ("Inspect.VisualClip", "Visual Clip"),
    ("Inspect.CrossSections", "Cross Section Editor"),
    ("Inspect.Deviation", "Deviation"),
    ("Inspect.CurveDeviation", "Curve to Curve"),
    ("Inspect.CurveSurfaceDeviation", "Curve to Surface"),
    ("Inspect.SurfaceDeviation", "Surface to Surface"),
    ("Inspect.PlaneDeviation", "Object to Plane"),
    ("Inspect.GapCheck", "Gap Check"),
    ("Inspect.SurfaceContinuity", "Surface Continuity"),
    ("Inspect.CurveContinuity", "Curve Continuity"),
    ("Inspect.CurveCurvature", "Curve Curvature"),
    ("Inspect.AngularDeviation", "Angular Deviation"),
    ("Inspect.DeviationTable", "Deviation Table"),
    ("Inspect.DeviationPanel", "Deviation Panel"),
    ("Inspect.MeasureArcLength", "Measure Arc Length"),
    ("Inspect.DynamicMeasurement", "Dynamic Measurement"),
    ("Inspect.MinMaxCurvature", "Min/Max Curvature"),
    ("Inspect.MeshDeviation", "Mesh to Surface"),
    ("Surface.PatchPrecision", "Patch Precision"),
    ("Inspect.DeviationMap", "Deviation Map"),
    ("Inspect.ContactAnalysis", "Contact Analysis"),
    ("Inspect.CurvatureEvaluation", "Curvature Evaluation"),
    ("Inspect.Annotate", "Annotate"),
    ("Inspect.MoveLocator", "Move Locator"),
    ("Inspect.DeleteLocators", "Delete Locators"),
    ("Inspect.MassProperties", "Mass Properties"),
    ("View.Flip", "View Flip"),
    ("View.Both", "View Both"),
    ("View.CalibrateTrueScale", "Calibrate 1:1"),
    ("View.ToggleTrueScale", "Toggle 1:1"),
    ("View.GridPreset", "Grid Preset"),
    ("View.YawPitch", "Yaw/Pitch"),
    ("View.AzimuthElevation", "Azimuth/Elevation"),
    ("View.NonProportional", "Set Non Proportional View"),
    ("View.ToggleNonProportional", "Toggle Non Proportional View"),
    ("View.ClippingPlanes", "Adjust Clipping Plane"),
    ("View.HideUnselected", "Hide Unselected"),
    ("View.ToggleVisibility", "Toggle Visibility"),
    ("Edit.DeleteModel", "Delete Model"),
    ("Edit.DeleteNullNodes", "Delete Null Nodes"),
    ("Edit.CleanUp", "Clean Up"),
    ("File.ImportCanvas", "Import Canvas"),
    ("File.SaveNextVersion", "Increment and Save"),
    ("File.Checkpoint", "Checkpoint"),
    ("File.SaveAutomaticCheckpoint", "Auto Checkpoint"),
    ("File.ExportActive", "Export Active As"),
    ("File.ExportPrototype", "Export Rapid Prototype"),
    ("File.ExportContours", "Export Sliced Contours"),
    ("File.ImportCloud", "Import Cloud"),
    ("Layers.CategoriesLister", "Categories Lister"),
    ("Tools.SystemDiagnostics", "System Diagnostics"),
    ("Tools.ResetAllToolOptions", "Reset All Tool Options"),
    ("Tools.ToolResets", "Tool Resets"),
    ("File.ExportSubdiv", "Export Active as Subdiv"),
    ("File.ExportIllustrator", "Export Illustrator"),
    ("View.CanvasLister", "Canvas Lister"),
    (
        "Edit.DeleteCanvases",
        "Delete Canvases from Construction Plane",
    ),
    ("Layers.NewFolder", "New Layer Folder"),
    ("Layers.SetColors", "Layer Set Colors"),
    ("Layers.Select", "Select Layers"),
    ("Layers.Range", "Layer Range"),
    ("Layers.PickObjects", "Pick Layer Objects"),
    ("Layers.Duplicate", "Duplicate Layers and Contents"),
    ("Layers.MergeDuplicates", "Merge Duplicate Layers"),
    ("Layers.DeleteUnused", "Delete Unused Layers and Folders"),
    (
        "Layers.DeleteWithContents",
        "Delete Layers Folders and Contents",
    ),
    ("Layers.ToggleUnused", "Toggle Unused Layers in Layer Bar"),
    ("Layers.LayerBar", "Layer Bar"),
    ("Edit.ExpandInstances", "Expand Instances"),
    ("Edit.QueryEdit", "Query Edit"),
    ("Edit.Group", "Group"),
    ("Edit.Ungroup", "Ungroup"),
    ("Surface.SetConstructionPlane", "Set Construction Plane"),
    (
        "Surface.ConstructionPlaneEditor",
        "Construction Plane Editor",
    ),
    (
        "Surface.ToggleConstructionPlane",
        "Toggle Construction Plane",
    ),
    ("Edit.ReinvokeLast", "Reinvoke Last"),
    ("Inspect.InformationWindow", "Information Window"),
    ("Tools.ErrorLog", "Error Log"),
    ("Tools.GeneralPreferences", "General Preferences"),
    ("Tools.SelectionOptions", "Selection Options"),
    ("Edit.Copy", "Copy Objects"),
    ("Edit.Cut", "Cut Objects"),
    ("Edit.Paste", "Paste Objects"),
    ("Surface.PlanarizeCurve", "Curve Planarize"),
    ("Surface.GeometricOrientation", "Geometric Orientation"),
    ("Surface.BlendCurveAddPoints", "Blend Curve Add Points"),
    ("Surface.BlendCurveEdit", "Blend Curve Edit"),
    ("Surface.BlendCurvePlanarize", "Blend Curve Planarize"),
    ("Surface.BlendPointMakeMaster", "Blend Pt Make Master"),
    ("Surface.PickBlendPoint", "Pick Blend Point"),
    ("Surface.Scale", "Scale"),
    ("Surface.Move", "Move"),
    ("Surface.SetPivot", "Set Pivot"),
    ("Surface.ConstructionVector", "Construction Vector"),
    ("Surface.CenterPivot", "Center Pivot"),
    ("Surface.MoveCv", "Move CV"),
    ("Surface.MoveCvNormal", "Move CV Normal"),
    ("Surface.DragKeypoints", "Drag Keypoints"),
    ("Surface.KeypointLines", "Lines"),
    ("Surface.FitCurve", "Fit Curve"),
    ("Surface.SketchCurve", "New Sketch Curve"),
    ("Surface.KeypointArc", "Arc"),
    ("Surface.KeypointLineArc", "Line-arc"),
    ("Surface.KeypointCircle", "Circular Arc"),
    ("Surface.KeypointEllipse", "Ellipse"),
    ("Surface.KeypointRectangle", "Rectangle"),
    ("Surface.BreakJoin", "Break & Join"),
    ("Surface.PlaceTool", "Place Tool"),
    ("Surface.ProjectCos", "Project"),
    ("Surface.OffsetCurve", "Curve & COS Offset"),
    ("Surface.TrimCurve", "Curve & COS Trim"),
    ("Surface.CombineCurves", "Combine Curves"),
    ("Surface.LineTangent", "Line Tangent"),
    ("Surface.EditCvs", "Transform CV"),
    ("Surface.SymmetryPlane", "Symmetry Plane"),
    ("Surface.SuspendSymmetry", "Suspend Symmetry"),
];

fn ribbon_tab_for(spec: &CommandSpec) -> &'static str {
    if spec.action_id == "View.ConstructionSurfaces" {
        return "View";
    }
    match spec.context {
        CommandContext::Sketch3D => "3D Sketch",
        CommandContext::Sketch2D => "Sketch",
        CommandContext::Part => "3D Model",
        CommandContext::Assembly => "Assemble",
        CommandContext::Drawing => "Place Views",
        CommandContext::SheetMetal => "Sheet Metal",
        CommandContext::Global => spec.context.label(),
    }
}

fn ribbon_panel_for(spec: &CommandSpec) -> &'static str {
    if spec.action_id == "View.ConstructionSurfaces" {
        return "View > Visibility > Object Visibility > Construction Surfaces";
    }
    match spec.context {
        CommandContext::Sketch3D => sketch3d_panel(spec.action_id),
        CommandContext::Sketch2D => sketch2d_panel(spec.action_id),
        CommandContext::Part => part_panel(spec),
        _ => spec.category.label(),
    }
}

const SKETCH3D_CONSTRAIN_IDS: &[&str] = &[
    "Sketch3D.Dimension",
    "Sketch3D.Coincident",
    "Sketch3D.Perpendicular",
    "Sketch3D.Parallel",
    "Sketch3D.Collinear",
    "Sketch3D.Equal",
    "Sketch3D.Fix",
    "Sketch3D.ParallelX",
    "Sketch3D.ParallelY",
    "Sketch3D.ParallelZ",
    "Sketch3D.ParallelXY",
    "Sketch3D.ParallelYZ",
    "Sketch3D.ParallelXZ",
    "Sketch3D.OnFace",
    "Sketch3D.ShowConstraints",
    "Sketch3D.ShowAllConstraints",
    "Sketch3D.HideAllConstraints",
    "Sketch3D.ConstraintVisibility",
    "Sketch3D.Tangent",
    "Sketch3D.Smooth",
];

const SKETCH2D_CONSTRAIN_IDS: &[&str] = &[
    "Sketch.Dimension",
    "Sketch.AutoDimension",
    "Sketch.Coincident",
    "Sketch.Collinear",
    "Sketch.Concentric",
    "Sketch.Equal",
    "Sketch.Fix",
    "Sketch.Horizontal",
    "Sketch.Vertical",
    "Sketch.Parallel",
    "Sketch.Perpendicular",
    "Sketch.Tangent",
    "Sketch.Symmetric",
    "Sketch.Smooth",
];

const SKETCH2D_MODIFY_IDS: &[&str] = &[
    "Sketch.Fillet",
    "Sketch.Chamfer",
    "Sketch.Trim",
    "Sketch.Extend",
    "Sketch.Offset",
    "Sketch.Mirror",
    "Sketch.Move",
    "Sketch.Copy",
    "Sketch.Rotate",
    "Sketch.Scale",
    "Sketch.Stretch",
    "Sketch.Split",
];

fn sketch3d_panel(action_id: &str) -> &'static str {
    match action_id {
        "Sketch3D.Construction" => "Format",
        "Sketch3D.Trim" | "Sketch3D.Extend" => "Modify",
        "Sketch3D.Finish" => "Exit",
        id if SKETCH3D_CONSTRAIN_IDS.contains(&id) => "Constrain",
        _ => "Draw",
    }
}

fn sketch2d_panel(action_id: &str) -> &'static str {
    match action_id {
        "Sketch.Centerline" | "Sketch.Construction" => "Format",
        "Sketch.Finish" => "Exit",
        "Sketch.RectangularPattern" | "Sketch.CircularPattern" => "Pattern",
        id if SKETCH2D_MODIFY_IDS.contains(&id) => "Modify",
        id if SKETCH2D_CONSTRAIN_IDS.contains(&id) => "Constrain",
        _ => "Draw",
    }
}

fn part_panel(spec: &CommandSpec) -> &'static str {
    match spec.action_id {
        "Modify.Mirror"
        | "Modify.RectangularPattern"
        | "Modify.CircularPattern"
        | "Modify.SketchDrivenPattern" => "Pattern",
        "Sketch3D.Start" | "Sketch3D.Edit" | "Sketch.Create2D" | "Sketch.Create3D" => "Sketch",
        _ => spec.category.label(),
    }
}

fn display_name_for(spec: &CommandSpec) -> String {
    if let Some(&(_, name)) = DISPLAY_NAME_OVERRIDES
        .iter()
        .chain(window_tools::NAMES)
        .find(|&&(id, _)| id == spec.action_id)
    {
        return name.to_owned();
    }
    spec.action_id
        .rsplit('.')
        .next()
        .unwrap_or(spec.canonical)
        .to_owned()
}

fn single_letter_alias(action_id: &str) -> Option<&'static str> {
    SINGLE_LETTER_ALIASES
        .iter()
        .find(|&&(id, _)| id == action_id)
        .map(|&(_, alias)| alias)
}

fn spec_keywords(spec: &CommandSpec) -> Vec<String> {
    let mut kw = Vec::with_capacity(1 + spec.aliases.len());
    kw.push(spec.canonical.to_owned());
    kw.extend(spec.aliases.iter().map(|alias| (*alias).to_owned()));
    kw
}

pub(super) fn descriptor_from_create_args(args: &CreateCommandArgs) -> CommandDescriptor {
    let mut d = CommandDescriptor::builtin(&args.id, &args.display_name);
    d.ribbon = args.ribbon.clone();
    d.ribbons = args.ribbons.clone().unwrap_or_default();
    d.tab = args.tab.clone();
    d.category = args.category.clone();
    d.kind = args.kind;
    d.button_style = args.button_style;
    d.placement = args.placement;
    d.environment = args.environment;
    d.environment_id = args.environment_id.clone();
    d.alias = args.alias.clone();
    d.items = args.items.clone().unwrap_or_default();
    d.is_addin = true;
    apply_visual_metadata(&mut d, args);
    d
}

fn apply_visual_metadata(d: &mut CommandDescriptor, args: &CreateCommandArgs) {
    d.icon = args.icon.clone();
    d.icon_svg = args.icon_svg.clone();
    d.icon_small_svg = args.icon_small_svg.clone();
    d.tooltip = args.tooltip.clone();
    d.tooltip_title = args.tooltip_title.clone();
    d.tooltip_expanded = args.tooltip_expanded.clone();
}
