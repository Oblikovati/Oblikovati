// SPDX-License-Identifier: GPL-2.0-only
use crate::placement_input::SketchPlacementState;
use crate::sketch_geometric::SketchGeometricState;
use oblikovati_model::document_sketch::DocumentSketchId;

pub(crate) enum SketchToolState {
    Fillet(Box<crate::owner::sketch_fillet::SketchFilletState>),
    Chamfer(Box<crate::owner::sketch_fillet::sketch_chamfer::SketchChamferState>),
    Polygon(Box<crate::owner::sketch_tools_gui::sketch_polygon::SketchPolygonState>),
    EquationCurve(Box<crate::owner::sketch_tools_gui::equation_curve::SketchEquationCurveState>),
    BridgeCurve(Box<crate::owner::sketch_tools_gui::bridge_curve::SketchBridgeCurveState>),
    Text(Box<crate::owner::sketch_text::SketchTextTool>),
    GeometryText(Box<crate::owner::sketch_text::geometry_text::SketchGeometryTextTool>),
    Block(Box<crate::owner::block_placement::SketchBlockPlacement>),
    Image(Box<crate::owner::sketch_tools_gui::sketch_image::SketchImagePlacementState>),
    Move(Box<crate::owner::sketch_move::SketchMoveState>),
    Copy(Box<crate::owner::sketch_interaction::sketch_copy::SketchCopyState>),
    Rotate(Box<crate::owner::sketch_interaction::sketch_rotate::SketchRotateState>),
    Scale(Box<crate::owner::sketch_interaction::sketch_scale::SketchScaleState>),
    Stretch(Box<crate::owner::sketch_interaction::sketch_stretch::SketchStretchState>),
    Trim(Box<crate::owner::sketch_interaction::sketch_trim::SketchTrimState>),
    Extend(Box<crate::owner::sketch_interaction::sketch_extend::SketchExtendState>),
    Split(Box<crate::owner::sketch_interaction::sketch_split::SketchSplitState>),
    Offset(Box<crate::owner::sketch_interaction::sketch_offset::SketchOffsetState>),
    Mirror(Box<crate::owner::sketch_interaction::sketch_mirror::SketchMirrorState>),
    CircularPattern(
        Box<crate::owner::sketch_interaction::sketch_circular_pattern::SketchCircularPatternState>,
    ),
    ProjectGeometry(
        Box<crate::owner::sketch_interaction::sketch_project_geometry::SketchProjectGeometryState>,
    ),
    Placement(Box<SketchPlacementState>),
    Geometric(Box<SketchGeometricState>),
    Dimension(Box<crate::sketch_dimension::SketchDimensionState>),
    AutoDimension(Box<crate::owner::sketch_tools_gui::auto_dimension::SketchAutoDimensionState>),
    Measure(Box<crate::sketch_inspect::measure::SketchMeasureState>),
    Region(Box<crate::sketch_inspect::region_properties::SketchRegionState>),
    SketchDoctor(Box<crate::sketch_inspect::sketch_doctor::SketchDoctorState>),
    CloseLoop(Box<crate::sketch_inspect::sketch_doctor::CloseLoopState>),
    AcadImport(Box<crate::sketch_inspect::acad_import::SketchAcadImportState>),
    InsertSplinePoint(Box<crate::owner::sketch_tools_gui::sketch_spline::SketchInsertPointState>),
    SplineCloseLoop(Box<crate::owner::sketch_tools_gui::sketch_spline::cv::SketchCloseLoopState>),
}
impl SketchToolState {
    pub(crate) fn context(&self) -> (u64, DocumentSketchId, u64) {
        match self {
            Self::Block(tool) => (tool.edit.document, tool.edit.sketch, tool.generation),
            Self::Image(tool) => (tool.edit.document, tool.edit.sketch, tool.generation),
            Self::Move(tool) => (tool.edit.document, tool.edit.sketch, tool.generation),
            Self::Copy(tool) => (tool.edit.document, tool.edit.sketch, tool.generation),
            Self::Rotate(tool) => (tool.edit.document, tool.edit.sketch, tool.generation),
            Self::Scale(tool) => (tool.edit.document, tool.edit.sketch, tool.generation),
            Self::Stretch(tool) => (tool.edit.document, tool.edit.sketch, tool.generation),
            Self::Trim(tool) => (tool.edit.document, tool.edit.sketch, tool.generation),
            Self::Extend(tool) => (tool.edit.document, tool.edit.sketch, tool.generation),
            Self::Split(tool) => (tool.edit.document, tool.edit.sketch, tool.generation),
            Self::Offset(tool) => (tool.edit.document, tool.edit.sketch, tool.generation),
            Self::Mirror(tool) => (tool.edit.document, tool.edit.sketch, tool.generation),
            Self::CircularPattern(tool) => (tool.edit.document, tool.edit.sketch, tool.generation),
            Self::ProjectGeometry(tool) => (tool.edit.document, tool.edit.sketch, tool.generation),
            Self::Placement(tool) => (tool.document, tool.sketch, tool.generation),
            Self::Text(tool) => (tool.edit.document, tool.edit.sketch, tool.generation),
            Self::GeometryText(tool) => (tool.edit.document, tool.edit.sketch, tool.generation),
            Self::Fillet(tool) => (tool.edit.document, tool.edit.sketch, tool.generation),
            Self::Chamfer(tool) => (tool.edit.document, tool.edit.sketch, tool.generation),
            Self::Polygon(tool) => (tool.edit.document, tool.edit.sketch, tool.generation),
            Self::EquationCurve(tool) => (tool.edit.document, tool.edit.sketch, tool.generation),
            Self::BridgeCurve(tool) => (tool.edit.document, tool.edit.sketch, tool.generation),
            Self::Geometric(tool) => (tool.edit.document, tool.edit.sketch, tool.generation),
            Self::Dimension(tool) => (tool.edit.document, tool.edit.sketch, tool.generation),
            Self::AutoDimension(tool) => (tool.edit.document, tool.edit.sketch, tool.generation),
            Self::Measure(tool) => (tool.edit.document, tool.edit.sketch, tool.generation),
            Self::Region(tool) => (tool.edit.document, tool.edit.sketch, tool.generation),
            Self::SketchDoctor(tool) => (tool.edit.document, tool.edit.sketch, tool.generation),
            Self::CloseLoop(tool) => (tool.edit.document, tool.edit.sketch, tool.generation),
            Self::AcadImport(tool) => (tool.edit.document, tool.edit.sketch, tool.generation),
            Self::InsertSplinePoint(tool) => {
                (tool.edit.document, tool.edit.sketch, tool.generation)
            }
            Self::SplineCloseLoop(tool) => (tool.edit.document, tool.edit.sketch, tool.generation),
        }
    }
    pub(crate) fn label(&self) -> &'static str {
        match self {
            Self::Block(_) => "Place Block",
            Self::Image(_) => "Image",
            Self::Move(_) => "Move",
            Self::Copy(_) => "Copy",
            Self::Rotate(_) => "Rotate",
            Self::Scale(_) => "Scale",
            Self::Stretch(_) => "Stretch",
            Self::Trim(_) => "Trim",
            Self::Extend(_) => "Extend",
            Self::Split(_) => "Split",
            Self::Offset(_) => "Offset",
            Self::Mirror(_) => "Mirror",
            Self::CircularPattern(_) => "Circular Pattern",
            Self::ProjectGeometry(tool)
                if matches!(
                    tool.mode,
                    oblikovati_gui::GuiSketchProjectGeometryMode::ProjectDwg(_)
                ) =>
            {
                "Project DWG Geometry"
            }
            Self::ProjectGeometry(tool)
                if matches!(
                    tool.mode,
                    oblikovati_gui::GuiSketchProjectGeometryMode::ProjectTo3d(_)
                ) =>
            {
                "Project to 3D Sketch"
            }
            Self::ProjectGeometry(_) => "Project Geometry",
            Self::Placement(tool) => tool.tool.name(),
            Self::Fillet(_) => "Fillet",
            Self::Chamfer(_) => "Chamfer",
            Self::Polygon(_) => "Polygon",
            Self::BridgeCurve(_) => "Bridge Curve",
            Self::Text(_) => "Text",
            Self::GeometryText(_) => "Geometry Text",
            Self::Geometric(tool) => tool.choice.label(),
            Self::Dimension(_) => "Dimension",
            Self::AutoDimension(_) => "Auto Dimension",
            Self::Measure(_) => "Measure",
            Self::Region(_) => "Region Properties",
            Self::SketchDoctor(_) => "Sketch Diagnostics",
            Self::CloseLoop(_) => "Close Loop",
            Self::AcadImport(_) => "Import Drawing",
            Self::InsertSplinePoint(_) => "Insert Point",
            Self::SplineCloseLoop(_) => "Close Loop",
            Self::EquationCurve(_) => "Equation Curve",
        }
    }
    pub(crate) fn placement(&self) -> Option<&SketchPlacementState> {
        match self {
            Self::Placement(tool) => Some(tool),
            _ => None,
        }
    }
    pub(crate) fn transform_geometry_edit(&self) -> Option<crate::HeadSketchEdit> {
        match self {
            Self::Move(tool) if tool.accepts_geometry() => Some(tool.edit),
            Self::Copy(tool) if tool.accepts_geometry() => Some(tool.edit),
            Self::Rotate(tool) if tool.accepts_geometry() => Some(tool.edit),
            Self::Scale(tool) if tool.accepts_geometry() => Some(tool.edit),
            Self::Stretch(tool) if tool.accepts_geometry() => Some(tool.edit),
            Self::Mirror(tool) if tool.accepts_geometry() => Some(tool.edit),
            Self::CircularPattern(tool) if tool.accepts_geometry() => Some(tool.edit),
            _ => None,
        }
    }
    pub(crate) fn direct_pick_edit(&self) -> Option<(crate::HeadSketchEdit, bool)> {
        self.transform_geometry_edit()
            .map(|edit| (edit, false))
            .or_else(|| self.curve_pick_edit().map(|edit| (edit, true)))
    }
    pub(crate) fn curve_pick_edit(&self) -> Option<crate::HeadSketchEdit> {
        match self {
            Self::Trim(t) => Some(t.edit),
            Self::Extend(t) => Some(t.edit),
            Self::Split(t) => Some(t.edit),
            Self::BridgeCurve(t) => Some(t.edit),
            _ => None,
        }
    }
    pub(crate) fn is_move_copy_or_trim(&self) -> bool {
        matches!(
            self,
            Self::Move(_)
                | Self::Copy(_)
                | Self::Rotate(_)
                | Self::Scale(_)
                | Self::Stretch(_)
                | Self::Trim(_)
                | Self::Extend(_)
                | Self::Split(_)
                | Self::Offset(_)
                | Self::Mirror(_)
                | Self::CircularPattern(_)
        )
    }
    pub(crate) fn transform_preview(
        &self,
    ) -> Option<(
        crate::HeadSketchEdit,
        u64,
        &Option<oblikovati_model::sketch_presentation::ViewportSketchPreview>,
    )> {
        match self {
            Self::Move(tool) => Some((tool.edit, tool.generation, &tool.preview)),
            Self::Copy(tool) => Some((tool.edit, tool.generation, &tool.preview)),
            Self::Rotate(tool) => Some((tool.edit, tool.generation, &tool.preview)),
            Self::Scale(tool) => Some((tool.edit, tool.generation, &tool.preview)),
            Self::Stretch(tool) => Some((tool.edit, tool.generation, &tool.preview)),
            Self::Extend(tool) => Some((tool.edit, tool.generation, &tool.preview)),
            Self::Split(tool) => Some((tool.edit, tool.generation, &tool.preview)),
            Self::Offset(tool) => Some((tool.edit, tool.generation, &tool.preview)),
            Self::Polygon(tool) => Some((tool.edit, tool.generation, &tool.preview)),
            Self::CircularPattern(tool) => Some((tool.edit, tool.generation, &tool.preview)),
            Self::EquationCurve(tool) => Some((tool.edit, tool.generation, &tool.preview)),
            _ => None,
        }
    }
}
