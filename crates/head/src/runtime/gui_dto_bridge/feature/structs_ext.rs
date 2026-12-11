// SPDX-License-Identifier: GPL-2.0-only
//! Bidirectional conversions for pattern, import, repair, simplify, and freeform DTOs (#4308).

use super::{FromGui, ToGui};
use oblikovati_gui::declarative::view_models::feature as gui;
use oblikovati_model::feature as model;

impl ToGui<gui::PatternDirectionRef> for model::rectangular_pattern::PatternDirectionRef {
    fn to_gui(self) -> gui::PatternDirectionRef {
        match self {
            Self::OriginX => gui::PatternDirectionRef::OriginX,
            Self::OriginY => gui::PatternDirectionRef::OriginY,
            Self::OriginZ => gui::PatternDirectionRef::OriginZ,
            Self::WorkAxis(id) => gui::PatternDirectionRef::WorkAxis(id),
            Self::Custom(v) => gui::PatternDirectionRef::Custom(v),
        }
    }
}
impl FromGui<model::rectangular_pattern::PatternDirectionRef> for gui::PatternDirectionRef {
    fn from_gui(self) -> model::rectangular_pattern::PatternDirectionRef {
        match self {
            Self::OriginX => model::rectangular_pattern::PatternDirectionRef::OriginX,
            Self::OriginY => model::rectangular_pattern::PatternDirectionRef::OriginY,
            Self::OriginZ => model::rectangular_pattern::PatternDirectionRef::OriginZ,
            Self::WorkAxis(id) => model::rectangular_pattern::PatternDirectionRef::WorkAxis(id),
            Self::Custom(v) => model::rectangular_pattern::PatternDirectionRef::Custom(v),
        }
    }
}

impl ToGui<gui::PatternPointRef> for model::rectangular_pattern::PatternPointRef {
    fn to_gui(self) -> gui::PatternPointRef {
        match self {
            Self::OriginCenter => gui::PatternPointRef::OriginCenter,
            Self::Point(p) => gui::PatternPointRef::Point(p),
        }
    }
}
impl FromGui<model::rectangular_pattern::PatternPointRef> for gui::PatternPointRef {
    fn from_gui(self) -> model::rectangular_pattern::PatternPointRef {
        match self {
            Self::OriginCenter => model::rectangular_pattern::PatternPointRef::OriginCenter,
            Self::Point(p) => model::rectangular_pattern::PatternPointRef::Point(p),
        }
    }
}

impl ToGui<gui::CircularPatternAxisRef> for model::circular_pattern::CircularPatternAxisRef {
    fn to_gui(self) -> gui::CircularPatternAxisRef {
        match self {
            Self::Origin(a) => gui::CircularPatternAxisRef::Origin(a.to_gui()),
            Self::WorkAxis(id) => gui::CircularPatternAxisRef::WorkAxis(id),
            Self::Custom { origin, direction } => {
                gui::CircularPatternAxisRef::Custom { origin, direction }
            }
        }
    }
}
impl FromGui<model::circular_pattern::CircularPatternAxisRef> for gui::CircularPatternAxisRef {
    fn from_gui(self) -> model::circular_pattern::CircularPatternAxisRef {
        match self {
            Self::Origin(a) => {
                model::circular_pattern::CircularPatternAxisRef::Origin(a.from_gui())
            }
            Self::WorkAxis(id) => model::circular_pattern::CircularPatternAxisRef::WorkAxis(id),
            Self::Custom { origin, direction } => {
                model::circular_pattern::CircularPatternAxisRef::Custom { origin, direction }
            }
        }
    }
}

impl ToGui<gui::CircularPatternPointRef> for model::circular_pattern::CircularPatternPointRef {
    fn to_gui(self) -> gui::CircularPatternPointRef {
        match self {
            Self::OriginCenter => gui::CircularPatternPointRef::OriginCenter,
            Self::WorkPoint(id) => gui::CircularPatternPointRef::WorkPoint(id),
            Self::Custom(p) => gui::CircularPatternPointRef::Custom(p),
        }
    }
}
impl FromGui<model::circular_pattern::CircularPatternPointRef> for gui::CircularPatternPointRef {
    fn from_gui(self) -> model::circular_pattern::CircularPatternPointRef {
        match self {
            Self::OriginCenter => model::circular_pattern::CircularPatternPointRef::OriginCenter,
            Self::WorkPoint(id) => model::circular_pattern::CircularPatternPointRef::WorkPoint(id),
            Self::Custom(p) => model::circular_pattern::CircularPatternPointRef::Custom(p),
        }
    }
}

impl ToGui<gui::CircularPatternIrregularMember>
    for model::circular_pattern::CircularPatternIrregularMember
{
    fn to_gui(self) -> gui::CircularPatternIrregularMember {
        gui::CircularPatternIrregularMember {
            member_index: self.member_index,
            angle_radians: self.angle_radians,
        }
    }
}
impl FromGui<model::circular_pattern::CircularPatternIrregularMember>
    for gui::CircularPatternIrregularMember
{
    fn from_gui(self) -> model::circular_pattern::CircularPatternIrregularMember {
        model::circular_pattern::CircularPatternIrregularMember {
            member_index: self.member_index,
            angle_radians: self.angle_radians,
        }
    }
}

impl ToGui<gui::MirrorPlaneRef> for model::mirror::MirrorPlaneRef {
    fn to_gui(self) -> gui::MirrorPlaneRef {
        match self {
            Self::Origin(p) => gui::MirrorPlaneRef::Origin(p.to_gui()),
            Self::WorkPlane(id) => gui::MirrorPlaneRef::WorkPlane(id),
            Self::Custom { origin, normal } => gui::MirrorPlaneRef::Custom { origin, normal },
        }
    }
}
impl FromGui<model::mirror::MirrorPlaneRef> for gui::MirrorPlaneRef {
    fn from_gui(self) -> model::mirror::MirrorPlaneRef {
        match self {
            Self::Origin(p) => model::mirror::MirrorPlaneRef::Origin(p.from_gui()),
            Self::WorkPlane(id) => model::mirror::MirrorPlaneRef::WorkPlane(id),
            Self::Custom { origin, normal } => {
                model::mirror::MirrorPlaneRef::Custom { origin, normal }
            }
        }
    }
}

impl ToGui<gui::SketchDrivenPatternBasePoint>
    for model::sketch_driven_pattern::SketchDrivenPatternBasePoint
{
    fn to_gui(self) -> gui::SketchDrivenPatternBasePoint {
        match self {
            Self::Vertex(v) => gui::SketchDrivenPatternBasePoint::Vertex(v),
            Self::Coordinates(c) => gui::SketchDrivenPatternBasePoint::Coordinates(c),
        }
    }
}
impl FromGui<model::sketch_driven_pattern::SketchDrivenPatternBasePoint>
    for gui::SketchDrivenPatternBasePoint
{
    fn from_gui(self) -> model::sketch_driven_pattern::SketchDrivenPatternBasePoint {
        match self {
            Self::Vertex(v) => {
                model::sketch_driven_pattern::SketchDrivenPatternBasePoint::Vertex(v)
            }
            Self::Coordinates(c) => {
                model::sketch_driven_pattern::SketchDrivenPatternBasePoint::Coordinates(c)
            }
        }
    }
}

impl ToGui<gui::StepImportOptions> for model::imported_model::StepImportOptions {
    fn to_gui(self) -> gui::StepImportOptions {
        gui::StepImportOptions {
            import_solids: self.import_solids,
            import_surfaces: self.import_surfaces,
            import_wires: self.import_wires,
            import_points: self.import_points,
            surfaces_mode: self.surfaces_mode,
        }
    }
}
impl FromGui<model::imported_model::StepImportOptions> for gui::StepImportOptions {
    fn from_gui(self) -> model::imported_model::StepImportOptions {
        model::imported_model::StepImportOptions {
            import_solids: self.import_solids,
            import_surfaces: self.import_surfaces,
            import_wires: self.import_wires,
            import_points: self.import_points,
            surfaces_mode: self.surfaces_mode,
        }
    }
}

impl ToGui<gui::StlImportOptions> for model::imported_model::StlImportOptions {
    fn to_gui(self) -> gui::StlImportOptions {
        gui::StlImportOptions {
            units: self.units.to_gui(),
            template_units: self.template_units,
            bounding_box: self.bounding_box,
            translation_report: self.translation_report,
            color_enabled: self.color_enabled,
            color_rgb: self.color_rgb,
        }
    }
}
impl FromGui<model::imported_model::StlImportOptions> for gui::StlImportOptions {
    fn from_gui(self) -> model::imported_model::StlImportOptions {
        model::imported_model::StlImportOptions {
            units: self.units.from_gui(),
            template_units: self.template_units,
            bounding_box: self.bounding_box,
            translation_report: self.translation_report,
            color_enabled: self.color_enabled,
            color_rgb: self.color_rgb,
        }
    }
}

impl ToGui<gui::RepairBodyStatus> for model::repair_bodies::RepairBodyStatus {
    fn to_gui(self) -> gui::RepairBodyStatus {
        match self {
            Self::Unchecked => gui::RepairBodyStatus::Unchecked,
            Self::Valid => gui::RepairBodyStatus::Valid,
            Self::Warning { orientation_issues } => {
                gui::RepairBodyStatus::Warning { orientation_issues }
            }
        }
    }
}
impl FromGui<model::repair_bodies::RepairBodyStatus> for gui::RepairBodyStatus {
    fn from_gui(self) -> model::repair_bodies::RepairBodyStatus {
        match self {
            Self::Unchecked => model::repair_bodies::RepairBodyStatus::Unchecked,
            Self::Valid => model::repair_bodies::RepairBodyStatus::Valid,
            Self::Warning { orientation_issues } => {
                model::repair_bodies::RepairBodyStatus::Warning { orientation_issues }
            }
        }
    }
}

impl ToGui<gui::SimplifyFeatureRemoval> for model::simplify::SimplifyFeatureRemoval {
    fn to_gui(self) -> gui::SimplifyFeatureRemoval {
        gui::SimplifyFeatureRemoval {
            mode: self.mode.to_gui(),
            max_value_cm: self.max_value_cm,
        }
    }
}
impl FromGui<model::simplify::SimplifyFeatureRemoval> for gui::SimplifyFeatureRemoval {
    fn from_gui(self) -> model::simplify::SimplifyFeatureRemoval {
        model::simplify::SimplifyFeatureRemoval {
            mode: self.mode.from_gui(),
            max_value_cm: self.max_value_cm,
        }
    }
}

impl ToGui<gui::SimplifyRecipe> for model::simplify::SimplifyRecipe {
    fn to_gui(self) -> gui::SimplifyRecipe {
        gui::SimplifyRecipe {
            version: self.version,
            preset: self.preset.to_gui(),
            body_mode: self.body_mode.to_gui(),
            selected_bodies: self.selected_bodies,
            exclude_by_size: self.exclude_by_size,
            max_diagonal_cm: self.max_diagonal_cm,
            envelope_mode: self.envelope_mode.to_gui(),
            envelope_type: self.envelope_type.to_gui(),
            envelope_bodies: self.envelope_bodies,
            remove_holes: self.remove_holes.to_gui(),
            remove_fillets: self.remove_fillets.to_gui(),
            remove_chamfers: self.remove_chamfers.to_gui(),
            remove_pockets: self.remove_pockets.to_gui(),
            remove_embosses: self.remove_embosses.to_gui(),
            remove_tunnels: self.remove_tunnels.to_gui(),
            fill_internal_voids: self.fill_internal_voids,
            remove_internal_bodies: self.remove_internal_bodies,
        }
    }
}
impl FromGui<model::simplify::SimplifyRecipe> for gui::SimplifyRecipe {
    fn from_gui(self) -> model::simplify::SimplifyRecipe {
        model::simplify::SimplifyRecipe {
            version: self.version,
            preset: self.preset.from_gui(),
            body_mode: self.body_mode.from_gui(),
            selected_bodies: self.selected_bodies,
            exclude_by_size: self.exclude_by_size,
            max_diagonal_cm: self.max_diagonal_cm,
            envelope_mode: self.envelope_mode.from_gui(),
            envelope_type: self.envelope_type.from_gui(),
            envelope_bodies: self.envelope_bodies,
            remove_holes: self.remove_holes.from_gui(),
            remove_fillets: self.remove_fillets.from_gui(),
            remove_chamfers: self.remove_chamfers.from_gui(),
            remove_pockets: self.remove_pockets.from_gui(),
            remove_embosses: self.remove_embosses.from_gui(),
            remove_tunnels: self.remove_tunnels.from_gui(),
            fill_internal_voids: self.fill_internal_voids,
            remove_internal_bodies: self.remove_internal_bodies,
        }
    }
}

impl ToGui<gui::FreeformThickenDirection> for model::freeform::FreeformThickenDirection {
    fn to_gui(self) -> gui::FreeformThickenDirection {
        match self {
            Self::Normal => gui::FreeformThickenDirection::Normal,
            Self::Axis(a) => gui::FreeformThickenDirection::Axis(a),
        }
    }
}
impl FromGui<model::freeform::FreeformThickenDirection> for gui::FreeformThickenDirection {
    fn from_gui(self) -> model::freeform::FreeformThickenDirection {
        match self {
            Self::Normal => model::freeform::FreeformThickenDirection::Normal,
            Self::Axis(a) => model::freeform::FreeformThickenDirection::Axis(a),
        }
    }
}

impl ToGui<gui::LoftTakeoffCondition> for model::sketch_loft::LoftTakeoffCondition {
    fn to_gui(self) -> gui::LoftTakeoffCondition {
        gui::LoftTakeoffCondition {
            angle_degrees: self.angle_degrees,
            weight: self.weight,
        }
    }
}
impl FromGui<model::sketch_loft::LoftTakeoffCondition> for gui::LoftTakeoffCondition {
    fn from_gui(self) -> model::sketch_loft::LoftTakeoffCondition {
        model::sketch_loft::LoftTakeoffCondition {
            angle_degrees: self.angle_degrees,
            weight: self.weight,
        }
    }
}

impl ToGui<gui::SketchLoftPlacedSection> for model::sketch_loft::SketchLoftPlacedSection {
    fn to_gui(self) -> gui::SketchLoftPlacedSection {
        gui::SketchLoftPlacedSection {
            position: self.position,
            area_scale: self.area_scale,
        }
    }
}
impl FromGui<model::sketch_loft::SketchLoftPlacedSection> for gui::SketchLoftPlacedSection {
    fn from_gui(self) -> model::sketch_loft::SketchLoftPlacedSection {
        model::sketch_loft::SketchLoftPlacedSection {
            position: self.position,
            area_scale: self.area_scale,
        }
    }
}
