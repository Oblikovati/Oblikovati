// SPDX-License-Identifier: GPL-2.0-only
//! Source and minimum program version mapping for persisted part feature definitions.

use super::WorkPlaneDefinitionRecipe;
use crate::feature::sketch_loft::SketchLoftOutput;

impl WorkPlaneDefinitionRecipe {
    pub(in crate::feature::work_plane) fn source_version(&self) -> u32 {
        if self.has_go_face_reference() {
            return 14;
        }
        if self.has_face_reference() {
            return 13;
        }
        self.version_pair().0
    }

    pub(in crate::feature::work_plane) fn minimum_program_version(&self) -> u32 {
        if self.has_go_face_reference() {
            return 19;
        }
        if self.has_face_reference() {
            return 18;
        }
        self.version_pair().1
    }

    fn version_pair(&self) -> (u32, u32) {
        self.version_pair_sketch()
            .or_else(|| self.version_pair_modify())
            .or_else(|| self.version_pair_surface())
            .or_else(|| self.version_pair_pattern())
            .or_else(|| self.version_pair_datum())
            .unwrap_or((1, 1))
    }

    fn version_pair_sketch(&self) -> Option<(u32, u32)> {
        Some(match self {
            Self::SketchLoft(r) => loft_version_pair(r),
            Self::SketchSweep(r) => sweep_version_pair(r.version),
            Self::SketchPrism(r) => prism_version_pair(r),
            Self::SketchRevolve(_) => (38, 44),
            Self::SketchCoil(_) => (39, 45),
            Self::SketchEmboss(_) => (40, 46),
            Self::DerivedPart(_) => (41, 47),
            Self::SketchRib(_) => (42, 48),
            Self::SketchDecal(_) => (43, 49),
            Self::ImportedModel(_) => (44, 50),
            Self::Unwrap(_) => (45, 51),
            Self::Slot(_) => (46, 53),
            _ => return None,
        })
    }

    fn version_pair_modify(&self) -> Option<(u32, u32)> {
        Some(match self {
            Self::Chamfer(r) => (16, if r.version == 2 { 55 } else { 21 }),
            Self::Hole(r) => (17, if r.version == 2 { 52 } else { 22 }),
            Self::MoveBody(r) if r.version == 2 => (73, 83),
            Self::MoveBody(_) => (18, 23),
            Self::Shell(r) => (19, if r.version == 2 { 56 } else { 24 }),
            Self::Fillet(r) => (15, if r.version == 2 { 54 } else { 20 }),
            Self::DeleteBody(_) => (12, 17),
            Self::Combine(_) => (49, 59),
            Self::DirectEdit(_) => (52, 62),
            Self::Draft(_) => (47, 57),
            Self::Thread(_) => (48, 58),
            Self::DeleteFace(_) => (53, 63),
            Self::ThickenOffset(_) => (50, 60),
            Self::Split(_) => (51, 61),
            Self::Mark(_) => (54, 64),
            _ => return None,
        })
    }

    fn version_pair_surface(&self) -> Option<(u32, u32)> {
        Some(match self {
            Self::Finish(_) => (55, 65),
            Self::BoundaryPatch(_) => (60, 70),
            Self::ExtendSurface(_) => (61, 71),
            Self::ReplaceFace(_) => (62, 72),
            Self::Sculpt(_) => (63, 73),
            Self::Stitch(_) => (64, 74),
            Self::SurfaceTrim(_) => (65, 75),
            Self::RuledSurface(_) => (66, 76),
            Self::RepairBodies(_) => (67, 77),
            Self::FitMeshFace(_) => (68, 78),
            Self::CopyObject(_) => (74, 84),
            Self::BendPart(_) => (75, 85),
            Self::Simplify(_) => (76, 86),
            Self::IMate(_) => (78, 88),
            Self::Freeform(r) => freeform_version_pair(r),
            _ => return None,
        })
    }

    fn version_pair_pattern(&self) -> Option<(u32, u32)> {
        let pair = |v: u32, v2: (u32, u32), v1: (u32, u32)| if v == 2 { v2 } else { v1 };
        Some(match self {
            Self::NonParametricBase(_) => (87, 97),
            Self::Surfacing(_) => (88, 98),
            Self::ZeroTransforms(_) => (91, 102),
            Self::Mirror(r) => pair(r.version, (69, 79), (22, 27)),
            Self::CircularPattern(r) => pair(r.version, (71, 81), (21, 26)),
            Self::RectangularPattern(r) => pair(r.version, (70, 80), (20, 25)),
            Self::SketchDrivenPattern(_) => (72, 82),
            _ => return None,
        })
    }

    /// An attached point, a view or slice plane, and an axis with an end.
    fn is_placed_datum(&self) -> bool {
        match self {
            Self::WorkPoint(point) => point.is_attached(),
            Self::WorkPlaneExtended(plane) => plane.definition.is_placed(),
            Self::WorkAxis(axis) => axis.has_end(),
            _ => false,
        }
    }

    fn version_pair_datum(&self) -> Option<(u32, u32)> {
        Some(match self {
            _ if self.is_placed_datum() => (92, 103),
            Self::WorkPoint(_) => (56, 66),
            Self::WorkPlaneExtended(_) => (58, 68),
            Self::Ucs(_) => (59, 69),
            Self::WorkAxis(_) => (89, 99),
            Self::AtAngleAboutAxis(_) => (10, 15),
            Self::ThroughTwoAxes(_) => (9, 14),
            Self::NormalToAxis(_) => (8, 13),
            Self::LineThroughPoint(_) => (7, 12),
            Self::ThroughThreePoints(_) => (6, 11),
            Self::ParallelThroughPoint(_) => (5, 10),
            Self::PointAtReference(_) => (4, 6),
            Self::Axis(_) => (2, 3),
            Self::Point(_) | Self::AxisThroughPoints(_) => (3, 4),
            _ => return None,
        })
    }
}

fn loft_version_pair(r: &crate::feature::sketch_loft::SketchLoftRecipe) -> (u32, u32) {
    if r.has_profiles() {
        return (90, 100);
    }
    let solid = matches!(r.output, SketchLoftOutput::Solid);
    let src = match (r.placed.is_some(), r.center_line.is_some(), solid) {
        (true, _, _) => 33,
        (false, true, _) => 32,
        (false, false, true) => 30,
        (false, false, false) => 31,
    };
    let min = if r.takeoff.is_some() { 39 } else { src + 5 };
    (src, min)
}

fn sweep_version_pair(v: u32) -> (u32, u32) {
    match v {
        7 => (29, 34),
        6 => (28, 33),
        5 => (27, 32),
        4 => (26, 31),
        3 => (25, 30),
        2 => (24, 29),
        _ => (23, 28),
    }
}

fn prism_version_pair(r: &crate::feature::sketch_prism::SketchPrismRecipe) -> (u32, u32) {
    if r.version == 5 {
        (37, 43)
    } else if r.version == 4 {
        (36, 42)
    } else if r.intersection_target.is_some() {
        (35, 41)
    } else if r.taper.is_some() {
        (34, 40)
    } else {
        (11, 16)
    }
}

fn freeform_version_pair(r: &crate::feature::freeform::FreeformRecipe) -> (u32, u32) {
    if r.has_thicken() {
        (86, 96)
    } else if r.has_plane() {
        (85, 95)
    } else if r.has_quadball() {
        (84, 94)
    } else if r.has_torus() {
        (83, 93)
    } else if r.has_cylinder() {
        (82, 92)
    } else if r.has_sphere() {
        (80, 90)
    } else {
        (77, 87)
    }
}
