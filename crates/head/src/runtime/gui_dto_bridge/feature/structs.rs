// SPDX-License-Identifier: GPL-2.0-only
//! Bidirectional conversions for payload-carrying Part feature dialog DTOs (#4308).

use super::{FromGui, ToGui};
use oblikovati_gui::declarative::view_models::feature as gui;
use oblikovati_model::feature as model;

impl ToGui<gui::SketchDirectedCurve> for model::sketch_prism::SketchDirectedCurve {
    fn to_gui(self) -> gui::SketchDirectedCurve {
        gui::SketchDirectedCurve {
            curve: self.curve,
            reversed: self.reversed,
        }
    }
}
impl FromGui<model::sketch_prism::SketchDirectedCurve> for gui::SketchDirectedCurve {
    fn from_gui(self) -> model::sketch_prism::SketchDirectedCurve {
        model::sketch_prism::SketchDirectedCurve {
            curve: self.curve,
            reversed: self.reversed,
        }
    }
}

impl ToGui<gui::SketchPrismSelection> for model::sketch_prism::SketchPrismSelection {
    fn to_gui(self) -> gui::SketchPrismSelection {
        gui::SketchPrismSelection {
            outer: self.outer.to_gui(),
            holes: self.holes.into_iter().map(ToGui::to_gui).collect(),
        }
    }
}
impl FromGui<model::sketch_prism::SketchPrismSelection> for gui::SketchPrismSelection {
    fn from_gui(self) -> model::sketch_prism::SketchPrismSelection {
        model::sketch_prism::SketchPrismSelection {
            outer: self.outer.from_gui(),
            holes: self.holes.into_iter().map(FromGui::from_gui).collect(),
        }
    }
}

impl ToGui<gui::CoilAxisSource> for model::sketch_coil::CoilAxisSource {
    fn to_gui(self) -> gui::CoilAxisSource {
        match self {
            Self::WorkAxis(a) => gui::CoilAxisSource::WorkAxis(a),
            Self::SketchLine(e) => gui::CoilAxisSource::SketchLine(e),
        }
    }
}
impl FromGui<model::sketch_coil::CoilAxisSource> for gui::CoilAxisSource {
    fn from_gui(self) -> model::sketch_coil::CoilAxisSource {
        match self {
            Self::WorkAxis(a) => model::sketch_coil::CoilAxisSource::WorkAxis(a),
            Self::SketchLine(e) => model::sketch_coil::CoilAxisSource::SketchLine(e),
        }
    }
}

impl ToGui<gui::HoleFastenerSpec> for model::hole::HoleFastenerSpec {
    fn to_gui(self) -> gui::HoleFastenerSpec {
        gui::HoleFastenerSpec {
            standard: self.standard,
            fastener_type: self.fastener_type,
            size: self.size,
            fit: self.fit.to_gui(),
        }
    }
}
impl FromGui<model::hole::HoleFastenerSpec> for gui::HoleFastenerSpec {
    fn from_gui(self) -> model::hole::HoleFastenerSpec {
        model::hole::HoleFastenerSpec {
            standard: self.standard,
            fastener_type: self.fastener_type,
            size: self.size,
            fit: self.fit.from_gui(),
        }
    }
}

impl ToGui<gui::HoleTerminationSurface> for model::hole::HoleTerminationSurface {
    fn to_gui(self) -> gui::HoleTerminationSurface {
        match self {
            Self::OriginPlane(p) => gui::HoleTerminationSurface::OriginPlane(p.to_gui()),
            Self::WorkPlane(id) => gui::HoleTerminationSurface::WorkPlane(id),
            Self::Face(f) => gui::HoleTerminationSurface::Face(f),
        }
    }
}
impl FromGui<model::hole::HoleTerminationSurface> for gui::HoleTerminationSurface {
    fn from_gui(self) -> model::hole::HoleTerminationSurface {
        match self {
            Self::OriginPlane(p) => model::hole::HoleTerminationSurface::OriginPlane(p.from_gui()),
            Self::WorkPlane(id) => model::hole::HoleTerminationSurface::WorkPlane(id),
            Self::Face(f) => model::hole::HoleTerminationSurface::Face(f),
        }
    }
}

impl ToGui<gui::HoleThreadSpec> for model::hole::HoleThreadSpec {
    fn to_gui(self) -> gui::HoleThreadSpec {
        gui::HoleThreadSpec {
            profile: self.profile,
            designation: self.designation,
            full_depth: self.full_depth,
            left_hand: self.left_hand,
        }
    }
}
impl FromGui<model::hole::HoleThreadSpec> for gui::HoleThreadSpec {
    fn from_gui(self) -> model::hole::HoleThreadSpec {
        model::hole::HoleThreadSpec {
            profile: self.profile,
            designation: self.designation,
            full_depth: self.full_depth,
            left_hand: self.left_hand,
        }
    }
}

impl ToGui<gui::ThreadSpecification> for model::thread::ThreadSpecification {
    fn to_gui(self) -> gui::ThreadSpecification {
        gui::ThreadSpecification {
            thread_type: self.thread_type,
            size: self.size,
            designation: self.designation,
            class: self.class,
            handedness: self.handedness.to_gui(),
        }
    }
}
impl FromGui<model::thread::ThreadSpecification> for gui::ThreadSpecification {
    fn from_gui(self) -> model::thread::ThreadSpecification {
        model::thread::ThreadSpecification {
            thread_type: self.thread_type,
            size: self.size,
            designation: self.designation,
            class: self.class,
            handedness: self.handedness.from_gui(),
        }
    }
}

impl ToGui<gui::FilletAdvancedOptions> for model::fillet_options::FilletAdvancedOptions {
    fn to_gui(self) -> gui::FilletAdvancedOptions {
        gui::FilletAdvancedOptions {
            roll_along_sharp_edges: self.roll_along_sharp_edges,
            rolling_ball_where_possible: self.rolling_ball_where_possible,
            preserve_all_features: self.preserve_all_features,
            automatic_edge_chain: self.automatic_edge_chain,
        }
    }
}
impl FromGui<model::fillet_options::FilletAdvancedOptions> for gui::FilletAdvancedOptions {
    fn from_gui(self) -> model::fillet_options::FilletAdvancedOptions {
        model::fillet_options::FilletAdvancedOptions {
            roll_along_sharp_edges: self.roll_along_sharp_edges,
            rolling_ball_where_possible: self.rolling_ball_where_possible,
            preserve_all_features: self.preserve_all_features,
            automatic_edge_chain: self.automatic_edge_chain,
        }
    }
}

impl ToGui<gui::ShellOptions> for model::shell::ShellOptions {
    fn to_gui(self) -> gui::ShellOptions {
        gui::ShellOptions {
            shell_type: self.shell_type.to_gui(),
            allow_approximation: self.allow_approximation,
            approximation_type: self.approximation_type.to_gui(),
            approximation_tolerance: self.approximation_tolerance.to_gui(),
            approximation_percent: self.approximation_percent,
        }
    }
}
impl FromGui<model::shell::ShellOptions> for gui::ShellOptions {
    fn from_gui(self) -> model::shell::ShellOptions {
        model::shell::ShellOptions {
            shell_type: self.shell_type.from_gui(),
            allow_approximation: self.allow_approximation,
            approximation_type: self.approximation_type.from_gui(),
            approximation_tolerance: self.approximation_tolerance.from_gui(),
            approximation_percent: self.approximation_percent,
        }
    }
}

impl ToGui<gui::DraftPartingTool> for model::draft::DraftPartingTool {
    fn to_gui(self) -> gui::DraftPartingTool {
        match self {
            Self::OriginPlane(p) => gui::DraftPartingTool::OriginPlane(p.to_gui()),
            Self::WorkPlane(id) => gui::DraftPartingTool::WorkPlane(id),
            Self::Face(f) => gui::DraftPartingTool::Face(f),
        }
    }
}
impl FromGui<model::draft::DraftPartingTool> for gui::DraftPartingTool {
    fn from_gui(self) -> model::draft::DraftPartingTool {
        match self {
            Self::OriginPlane(p) => model::draft::DraftPartingTool::OriginPlane(p.from_gui()),
            Self::WorkPlane(id) => model::draft::DraftPartingTool::WorkPlane(id),
            Self::Face(f) => model::draft::DraftPartingTool::Face(f),
        }
    }
}

impl ToGui<gui::SplitTool> for model::split::SplitTool {
    fn to_gui(self) -> gui::SplitTool {
        match self {
            Self::SketchCurve { sketch, entity } => gui::SplitTool::SketchCurve { sketch, entity },
            Self::OriginPlane(p) => gui::SplitTool::OriginPlane(p.to_gui()),
            Self::WorkPlane(id) => gui::SplitTool::WorkPlane(id),
        }
    }
}
impl FromGui<model::split::SplitTool> for gui::SplitTool {
    fn from_gui(self) -> model::split::SplitTool {
        match self {
            Self::SketchCurve { sketch, entity } => {
                model::split::SplitTool::SketchCurve { sketch, entity }
            }
            Self::OriginPlane(p) => model::split::SplitTool::OriginPlane(p.from_gui()),
            Self::WorkPlane(id) => model::split::SplitTool::WorkPlane(id),
        }
    }
}

impl ToGui<gui::DirectEditOperationKind> for model::direct_edit::DirectEditOperationKind {
    fn to_gui(self) -> gui::DirectEditOperationKind {
        match self {
            Self::Move {
                filter,
                faces,
                translation,
            } => gui::DirectEditOperationKind::Move {
                filter: filter.to_gui(),
                faces,
                translation,
            },
            Self::Size { faces, offset } => gui::DirectEditOperationKind::Size { faces, offset },
            Self::Scale {
                mode,
                uniform,
                factors,
            } => gui::DirectEditOperationKind::Scale {
                mode: mode.to_gui(),
                uniform,
                factors,
            },
            Self::Rotate {
                filter,
                faces,
                coordinate,
                origin,
                axis,
                angle_deg,
            } => gui::DirectEditOperationKind::Rotate {
                filter: filter.to_gui(),
                faces,
                coordinate: coordinate.to_gui(),
                origin,
                axis,
                angle_deg,
            },
            Self::Delete { faces } => gui::DirectEditOperationKind::Delete { faces },
        }
    }
}
impl FromGui<model::direct_edit::DirectEditOperationKind> for gui::DirectEditOperationKind {
    fn from_gui(self) -> model::direct_edit::DirectEditOperationKind {
        match self {
            Self::Move {
                filter,
                faces,
                translation,
            } => model::direct_edit::DirectEditOperationKind::Move {
                filter: filter.from_gui(),
                faces,
                translation,
            },
            Self::Size { faces, offset } => {
                model::direct_edit::DirectEditOperationKind::Size { faces, offset }
            }
            Self::Scale {
                mode,
                uniform,
                factors,
            } => model::direct_edit::DirectEditOperationKind::Scale {
                mode: mode.from_gui(),
                uniform,
                factors,
            },
            Self::Rotate {
                filter,
                faces,
                coordinate,
                origin,
                axis,
                angle_deg,
            } => model::direct_edit::DirectEditOperationKind::Rotate {
                filter: filter.from_gui(),
                faces,
                coordinate: coordinate.from_gui(),
                origin,
                axis,
                angle_deg,
            },
            Self::Delete { faces } => model::direct_edit::DirectEditOperationKind::Delete { faces },
        }
    }
}

impl ToGui<gui::DirectEditOperation> for model::direct_edit::DirectEditOperation {
    fn to_gui(self) -> gui::DirectEditOperation {
        gui::DirectEditOperation {
            name: self.name,
            kind: self.kind.to_gui(),
        }
    }
}
impl FromGui<model::direct_edit::DirectEditOperation> for gui::DirectEditOperation {
    fn from_gui(self) -> model::direct_edit::DirectEditOperation {
        model::direct_edit::DirectEditOperation {
            name: self.name,
            kind: self.kind.from_gui(),
        }
    }
}

impl ToGui<gui::BoundaryCurveRef> for model::boundary_patch::BoundaryCurveRef {
    fn to_gui(self) -> gui::BoundaryCurveRef {
        match self {
            Self::SketchCurve { sketch, entity } => {
                gui::BoundaryCurveRef::SketchCurve { sketch, entity }
            }
        }
    }
}
impl FromGui<model::boundary_patch::BoundaryCurveRef> for gui::BoundaryCurveRef {
    fn from_gui(self) -> model::boundary_patch::BoundaryCurveRef {
        match self {
            Self::SketchCurve { sketch, entity } => {
                model::boundary_patch::BoundaryCurveRef::SketchCurve { sketch, entity }
            }
        }
    }
}

impl ToGui<gui::BoundaryEdgeSet> for model::boundary_patch::BoundaryEdgeSet {
    fn to_gui(self) -> gui::BoundaryEdgeSet {
        gui::BoundaryEdgeSet {
            edges: self.edges.to_gui(),
            condition: self.condition.to_gui(),
            weight: self.weight,
        }
    }
}
impl FromGui<model::boundary_patch::BoundaryEdgeSet> for gui::BoundaryEdgeSet {
    fn from_gui(self) -> model::boundary_patch::BoundaryEdgeSet {
        model::boundary_patch::BoundaryEdgeSet {
            edges: self.edges.from_gui(),
            condition: self.condition.from_gui(),
            weight: self.weight,
        }
    }
}

impl ToGui<gui::ExtendSurfaceTermination> for model::extend_surface::ExtendSurfaceTermination {
    fn to_gui(self) -> gui::ExtendSurfaceTermination {
        match self {
            Self::Face { body, face } => gui::ExtendSurfaceTermination::Face { body, face },
            Self::WorkPlane(id) => gui::ExtendSurfaceTermination::WorkPlane(id),
            Self::OriginPlane(p) => gui::ExtendSurfaceTermination::OriginPlane(p.to_gui()),
        }
    }
}
impl FromGui<model::extend_surface::ExtendSurfaceTermination> for gui::ExtendSurfaceTermination {
    fn from_gui(self) -> model::extend_surface::ExtendSurfaceTermination {
        match self {
            Self::Face { body, face } => {
                model::extend_surface::ExtendSurfaceTermination::Face { body, face }
            }
            Self::WorkPlane(id) => model::extend_surface::ExtendSurfaceTermination::WorkPlane(id),
            Self::OriginPlane(p) => {
                model::extend_surface::ExtendSurfaceTermination::OriginPlane(p.from_gui())
            }
        }
    }
}

impl ToGui<gui::ExtendSurfaceExtent> for model::extend_surface::ExtendSurfaceExtent {
    fn to_gui(self) -> gui::ExtendSurfaceExtent {
        match self {
            Self::Distance(d) => gui::ExtendSurfaceExtent::Distance(d),
            Self::To(t) => gui::ExtendSurfaceExtent::To(t.to_gui()),
        }
    }
}
impl FromGui<model::extend_surface::ExtendSurfaceExtent> for gui::ExtendSurfaceExtent {
    fn from_gui(self) -> model::extend_surface::ExtendSurfaceExtent {
        match self {
            Self::Distance(d) => model::extend_surface::ExtendSurfaceExtent::Distance(d),
            Self::To(t) => model::extend_surface::ExtendSurfaceExtent::To(t.from_gui()),
        }
    }
}

impl ToGui<gui::RuledSurfaceVector> for model::ruled_surface::RuledSurfaceVector {
    fn to_gui(self) -> gui::RuledSurfaceVector {
        match self {
            Self::OriginX => gui::RuledSurfaceVector::OriginX,
            Self::OriginY => gui::RuledSurfaceVector::OriginY,
            Self::OriginZ => gui::RuledSurfaceVector::OriginZ,
            Self::WorkAxis(id) => gui::RuledSurfaceVector::WorkAxis(id),
            Self::Edge { body, edge } => gui::RuledSurfaceVector::Edge { body, edge },
        }
    }
}
impl FromGui<model::ruled_surface::RuledSurfaceVector> for gui::RuledSurfaceVector {
    fn from_gui(self) -> model::ruled_surface::RuledSurfaceVector {
        match self {
            Self::OriginX => model::ruled_surface::RuledSurfaceVector::OriginX,
            Self::OriginY => model::ruled_surface::RuledSurfaceVector::OriginY,
            Self::OriginZ => model::ruled_surface::RuledSurfaceVector::OriginZ,
            Self::WorkAxis(id) => model::ruled_surface::RuledSurfaceVector::WorkAxis(id),
            Self::Edge { body, edge } => {
                model::ruled_surface::RuledSurfaceVector::Edge { body, edge }
            }
        }
    }
}

impl ToGui<gui::SculptSurfaceSelection> for model::sculpt::SculptSurfaceSelection {
    fn to_gui(self) -> gui::SculptSurfaceSelection {
        gui::SculptSurfaceSelection {
            body: self.body,
            side: self.side.to_gui(),
        }
    }
}
impl FromGui<model::sculpt::SculptSurfaceSelection> for gui::SculptSurfaceSelection {
    fn from_gui(self) -> model::sculpt::SculptSurfaceSelection {
        model::sculpt::SculptSurfaceSelection {
            body: self.body,
            side: self.side.from_gui(),
        }
    }
}

impl ToGui<gui::SurfaceTrimTool> for model::surface_trim::SurfaceTrimTool {
    fn to_gui(self) -> gui::SurfaceTrimTool {
        match self {
            Self::OriginPlane(p) => gui::SurfaceTrimTool::OriginPlane(p.to_gui()),
            Self::WorkPlane(id) => gui::SurfaceTrimTool::WorkPlane(id),
            Self::SurfaceFace { body, face } => gui::SurfaceTrimTool::SurfaceFace { body, face },
        }
    }
}
impl FromGui<model::surface_trim::SurfaceTrimTool> for gui::SurfaceTrimTool {
    fn from_gui(self) -> model::surface_trim::SurfaceTrimTool {
        match self {
            Self::OriginPlane(p) => model::surface_trim::SurfaceTrimTool::OriginPlane(p.from_gui()),
            Self::WorkPlane(id) => model::surface_trim::SurfaceTrimTool::WorkPlane(id),
            Self::SurfaceFace { body, face } => {
                model::surface_trim::SurfaceTrimTool::SurfaceFace { body, face }
            }
        }
    }
}

impl ToGui<gui::ReplaceFaceTarget> for model::replace_face::ReplaceFaceTarget {
    fn to_gui(self) -> gui::ReplaceFaceTarget {
        gui::ReplaceFaceTarget {
            body: self.body,
            face: self.face,
        }
    }
}
impl FromGui<model::replace_face::ReplaceFaceTarget> for gui::ReplaceFaceTarget {
    fn from_gui(self) -> model::replace_face::ReplaceFaceTarget {
        model::replace_face::ReplaceFaceTarget {
            body: self.body,
            face: self.face,
        }
    }
}
