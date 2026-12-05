// SPDX-License-Identifier: GPL-2.0-only
//! Exhaustive metadata, `PropertyPanelSpec`, and datum descriptor tables for `PartFeatureKind`.

use crate::graph::{PartFeatureKind, PartFeaturePayload, PartFeatureRecipe, WorkPlaneKind};
use oblikovati_api::types::Environment;
use oblikovati_command_core::{
    CommandDescriptor, PanelMode, PropertyControlSpec, PropertyPanelSpec,
};

pub(crate) struct PartFeatureMeta {
    pub(crate) id: &'static str,
    pub(crate) display_name: &'static str,
    pub(crate) panel: &'static str,
    pub(crate) alias: &'static str,
    pub(crate) word: &'static str,
    pub(crate) chord: Option<&'static str>,
    pub(crate) wire_method: &'static str,
    pub(crate) prompt: &'static str,
}

macro_rules! pmeta {
    ($id:literal, $name:literal, $panel:literal, $alias:literal, $word:literal, $chord:expr, $wire:literal, $prompt:literal) => {
        PartFeatureMeta {
            id: $id,
            display_name: $name,
            panel: $panel,
            alias: $alias,
            word: $word,
            chord: $chord,
            wire_method: $wire,
            prompt: $prompt,
        }
    };
}

/// Exhaustive metadata lookup over every `PartFeatureKind` variant (T07 #4270).
/// Bare single letters (`"E"`, `"R"`, `"F"`, `"H"`) live strictly as Command Bar aliases;
/// keyboard shortcuts always include modifiers per ADR-0048.
pub(crate) fn feature_meta(kind: PartFeatureKind) -> PartFeatureMeta {
    match kind {
        PartFeatureKind::Extrude => pmeta!(
            "Create.Extrude",
            "Extrude",
            "Create",
            "E",
            "EXTRUDE",
            Some("Shift+E"),
            "features.add",
            "Select profile or enter distance"
        ),
        PartFeatureKind::Revolve => pmeta!(
            "Create.Revolve",
            "Revolve",
            "Create",
            "R",
            "REVOLVE",
            Some("Shift+R"),
            "features.add",
            "Select profile and axis or enter angle"
        ),
        PartFeatureKind::Sweep => pmeta!(
            "Create.Sweep",
            "Sweep",
            "Create",
            "SW",
            "SWEEP",
            Some("Ctrl+Shift+W"),
            "features.add",
            "Select profile and path curve"
        ),
        PartFeatureKind::Loft => pmeta!(
            "Create.Loft",
            "Loft",
            "Create",
            "LOFT",
            "LOFT",
            Some("Ctrl+Shift+L"),
            "features.add",
            "Select section profiles in order"
        ),
        PartFeatureKind::Fillet => pmeta!(
            "Modify.Fillet",
            "Fillet",
            "Modify",
            "F",
            "FILLET",
            Some("Shift+F"),
            "features.add",
            "Select edges and enter fillet radius"
        ),
        PartFeatureKind::Chamfer => pmeta!(
            "Modify.Chamfer",
            "Chamfer",
            "Modify",
            "CF",
            "CHAMFER",
            Some("Ctrl+Shift+K"),
            "features.add",
            "Select edges and enter chamfer distance"
        ),
        PartFeatureKind::Hole => pmeta!(
            "Modify.Hole",
            "Hole",
            "Modify",
            "H",
            "HOLE",
            Some("Shift+H"),
            "features.add",
            "Select placement center and enter diameter"
        ),
        PartFeatureKind::Shell => pmeta!(
            "Modify.Shell",
            "Shell",
            "Modify",
            "SH",
            "SHELL",
            Some("Alt+S"),
            "features.add",
            "Select faces to remove and enter thickness"
        ),
        PartFeatureKind::MoveBody => pmeta!(
            "Modify.MoveBodies",
            "Move Bodies",
            "Modify",
            "MB",
            "MOVEBODY",
            Some("Ctrl+Shift+M"),
            "features.add",
            "Select solid body and specify offset"
        ),
        PartFeatureKind::DeleteBody => pmeta!(
            "Modify.DeleteBody",
            "Delete Body",
            "Modify",
            "DB",
            "DELETEBODY",
            Some("Alt+Delete"),
            "features.add",
            "Select solid body to remove"
        ),
        PartFeatureKind::RectangularPattern => pmeta!(
            "Pattern.Rectangular",
            "Rectangular Pattern",
            "Pattern",
            "RP",
            "RECTPATTERN",
            Some("Ctrl+Shift+R"),
            "features.add",
            "Select features, count, and spacing"
        ),
        PartFeatureKind::CircularPattern => pmeta!(
            "Pattern.Circular",
            "Circular Pattern",
            "Pattern",
            "CP",
            "CIRCPATTERN",
            Some("Ctrl+Shift+O"),
            "features.add",
            "Select features, axis, and count"
        ),
        PartFeatureKind::Mirror => pmeta!(
            "Pattern.Mirror",
            "Mirror",
            "Pattern",
            "MI",
            "MIRROR",
            Some("Ctrl+Shift+I"),
            "features.add",
            "Select features and mirror plane"
        ),
        PartFeatureKind::WorkPlane => pmeta!(
            "WorkPlane.Offset",
            "Work Plane",
            "Work Features",
            "WP",
            "WORKPLANE",
            Some("Alt+P"),
            "workPlanes.create",
            "Select base plane and enter offset"
        ),
        PartFeatureKind::WorkAxis => pmeta!(
            "WorkAxis.Line",
            "Work Axis",
            "Work Features",
            "WA",
            "WORKAXIS",
            Some("Alt+A"),
            "workAxes.create",
            "Specify axis start and end points"
        ),
        PartFeatureKind::WorkPoint => pmeta!(
            "WorkPoint.Coordinates",
            "Work Point",
            "Work Features",
            "WPT",
            "WORKPOINT",
            Some("Alt+T"),
            "workPoints.create",
            "Specify 3D point coordinates"
        ),
    }
}

/// Build the declarative `PropertyPanelSpec` for Create or Browser Edit mode.
pub(crate) fn build_panel_spec(
    kind: PartFeatureKind,
    mode: PanelMode,
    recipe: Option<&PartFeatureRecipe>,
) -> PropertyPanelSpec {
    let meta = feature_meta(kind);
    let mut spec = PropertyPanelSpec::new(meta.id, meta.display_name, mode);
    let controls = match (kind, recipe.map(|r| &r.payload)) {
        (PartFeatureKind::Extrude, payload) => {
            let (dist, taper, sym) = match payload {
                Some(PartFeaturePayload::Extrude(e)) => (e.distance_cm, e.taper_deg, e.symmetric),
                _ => (1.0, 0.0, false),
            };
            vec![
                num("distance_cm", "Distance (cm)", dist, "cm"),
                num("taper_deg", "Taper (deg)", taper, "deg"),
                toggle("symmetric", "Symmetric", sym),
            ]
        }
        (PartFeatureKind::Revolve, payload) => {
            let (rad, h, ang) = match payload {
                Some(PartFeaturePayload::Revolve(r)) => (r.radius_cm, r.height_cm, r.angle_deg),
                _ => (1.0, 2.0, 360.0),
            };
            vec![
                num("radius_cm", "Radius (cm)", rad, "cm"),
                num("height_cm", "Height (cm)", h, "cm"),
                num("angle_deg", "Angle (deg)", ang, "deg"),
            ]
        }
        (PartFeatureKind::Sweep, payload) => {
            let (len, rad, twist, taper) = match payload {
                Some(PartFeaturePayload::Sweep(s)) => {
                    (s.length_cm, s.section_radius_cm, s.twist_deg, s.taper_deg)
                }
                _ => (3.0, 0.5, 0.0, 0.0),
            };
            vec![
                num("length_cm", "Length (cm)", len, "cm"),
                num("section_radius_cm", "Section Radius (cm)", rad, "cm"),
                num("twist_deg", "Twist (deg)", twist, "deg"),
                num("taper_deg", "Taper (deg)", taper, "deg"),
            ]
        }
        (PartFeatureKind::Loft, payload) => {
            let (w, d, h, closed) = match payload {
                Some(PartFeaturePayload::Loft(l)) => {
                    (l.width_cm, l.depth_cm, l.height_cm, l.closed_solid)
                }
                _ => (2.0, 2.0, 2.0, true),
            };
            vec![
                num("width_cm", "Width (cm)", w, "cm"),
                num("depth_cm", "Depth (cm)", d, "cm"),
                num("height_cm", "Height (cm)", h, "cm"),
                toggle("closed_solid", "Closed Solid", closed),
            ]
        }
        (PartFeatureKind::Fillet, payload) => {
            let rad = match payload {
                Some(PartFeaturePayload::Fillet(f)) => f.radius_cm,
                _ => 0.2,
            };
            vec![num("radius_cm", "Radius (cm)", rad, "cm")]
        }
        (PartFeatureKind::Chamfer, payload) => {
            let dist = match payload {
                Some(PartFeaturePayload::Chamfer(c)) => c.distance_cm,
                _ => 0.2,
            };
            vec![num("distance_cm", "Distance (cm)", dist, "cm")]
        }
        (PartFeatureKind::Hole, payload) => {
            let (dia, dep, through) = match payload {
                Some(PartFeaturePayload::Hole(h)) => (h.diameter_cm, h.depth_cm, h.through_all),
                _ => (0.6, 2.0, true),
            };
            vec![
                num("diameter_cm", "Diameter (cm)", dia, "cm"),
                num("depth_cm", "Depth (cm)", dep, "cm"),
                toggle("through_all", "Through All", through),
            ]
        }
        (PartFeatureKind::Shell, payload) => {
            let t = match payload {
                Some(PartFeaturePayload::Shell(s)) => s.thickness_cm,
                _ => 0.2,
            };
            vec![num("thickness_cm", "Thickness (cm)", t, "cm")]
        }
        (PartFeatureKind::MoveBody, payload) => {
            let t = match payload {
                Some(PartFeaturePayload::MoveBody(m)) => m.translation,
                _ => oblikovati_foundation::Vec3::ZERO,
            };
            vec![
                num("tx", "Offset X (cm)", t.x, "cm"),
                num("ty", "Offset Y (cm)", t.y, "cm"),
                num("tz", "Offset Z (cm)", t.z, "cm"),
            ]
        }
        (PartFeatureKind::DeleteBody, payload) => {
            let key = match payload {
                Some(PartFeaturePayload::DeleteBody(d)) => d.target_body.as_str().to_owned(),
                _ => "body/f1".into(),
            };
            vec![text("target_body", "Target Body", key)]
        }
        (PartFeatureKind::RectangularPattern, payload) => {
            let (cnt, sp) = match payload {
                Some(PartFeaturePayload::RectangularPattern(p)) => {
                    (f64::from(p.count_primary), p.spacing_primary_cm)
                }
                _ => (2.0, 4.0),
            };
            vec![
                num("count_primary", "Count", cnt, "ul"),
                num("spacing_primary_cm", "Spacing (cm)", sp, "cm"),
            ]
        }
        (PartFeatureKind::CircularPattern, payload) => {
            let (cnt, ang) = match payload {
                Some(PartFeaturePayload::CircularPattern(p)) => {
                    (f64::from(p.count_primary), p.angle_deg)
                }
                _ => (4.0, 360.0),
            };
            vec![
                num("count_primary", "Count", cnt, "ul"),
                num("angle_deg", "Angle (deg)", ang, "deg"),
            ]
        }
        (PartFeatureKind::Mirror, payload) => {
            let plane = match payload {
                Some(PartFeaturePayload::Mirror(p)) => p
                    .mirror_plane_ref
                    .clone()
                    .unwrap_or_else(|| "origin/plane/yz".into()),
                _ => "origin/plane/yz".into(),
            };
            vec![text("mirror_plane_ref", "Mirror Plane", plane)]
        }
        (PartFeatureKind::WorkPlane, payload) => {
            let (base, off, ang) = match payload {
                Some(PartFeaturePayload::WorkPlane(w)) => {
                    (w.base_ref.clone(), w.offset_cm, w.angle_deg)
                }
                _ => ("origin/plane/xy".into(), 1.0, 0.0),
            };
            vec![
                text("base_ref", "Base Reference", base),
                num("offset_cm", "Offset (cm)", off, "cm"),
                num("angle_deg", "Angle (deg)", ang, "deg"),
            ]
        }
        (PartFeatureKind::WorkAxis, payload) => {
            let (s, e) = match payload {
                Some(PartFeaturePayload::WorkAxis(a)) => (a.start, a.end),
                _ => (
                    oblikovati_foundation::Vec3::ZERO,
                    oblikovati_foundation::Vec3::new(0.0, 0.0, 5.0),
                ),
            };
            vec![
                num("start_z", "Start Z (cm)", s.z, "cm"),
                num("end_z", "End Z (cm)", e.z, "cm"),
            ]
        }
        (PartFeatureKind::WorkPoint, payload) => {
            let p = match payload {
                Some(PartFeaturePayload::WorkPoint(w)) => w.position,
                _ => oblikovati_foundation::Vec3::ZERO,
            };
            vec![
                num("x", "X (cm)", p.x, "cm"),
                num("y", "Y (cm)", p.y, "cm"),
                num("z", "Z (cm)", p.z, "cm"),
            ]
        }
    };
    spec = spec.with_section("Parameters", controls);
    spec
}

/// Additional live Ribbon/Search descriptors for the 6 extra WorkPlane constructors plus
/// `WorkAxis.ThroughPoints` and `WorkPoint.AtReference` (replacing `NOT_PORTED` placeholders).
pub(crate) fn extra_datum_descriptors() -> Vec<CommandDescriptor> {
    let entries = [
        (
            "WorkPlane.ParallelThroughPoint",
            "Plane Parallel Through Point",
            "WPP",
        ),
        (
            "WorkPlane.ThroughThreePoints",
            "Plane Through Three Points",
            "WP3",
        ),
        (
            "WorkPlane.LineThroughPoint",
            "Plane Through Line and Point",
            "WPL",
        ),
        ("WorkPlane.NormalToAxis", "Plane Normal to Axis", "WPN"),
        (
            "WorkPlane.AtAngleAboutAxis",
            "Plane at Angle About Axis",
            "WPA",
        ),
        ("WorkPlane.ThroughTwoAxes", "Plane Through Two Axes", "WP2"),
        ("WorkAxis.ThroughPoints", "Work Axis Through Points", "WAP"),
        ("WorkPoint.AtReference", "Work Point at Reference", "WPR"),
    ];
    entries
        .into_iter()
        .map(|(id, name, alias)| {
            let mut d = CommandDescriptor::new(id, name);
            d.tab = "3D Model".into();
            d.panel = "Work Features".into();
            d.alias = alias.into();
            d.environment = Environment(1);
            d.keywords = vec!["datum".into(), "work".into(), name.to_ascii_lowercase()];
            d
        })
        .collect()
}

pub(crate) fn parse_work_plane_kind(raw: &str) -> WorkPlaneKind {
    match raw.to_ascii_lowercase().as_str() {
        "parallel_through_point" | "parallelthroughpoint" => WorkPlaneKind::ParallelThroughPoint,
        "through_three_points" | "throughthreepoints" => WorkPlaneKind::ThroughThreePoints,
        "line_through_point" | "linethroughpoint" => WorkPlaneKind::LineThroughPoint,
        "normal_to_axis" | "normaltoaxis" => WorkPlaneKind::NormalToAxis,
        "at_angle_about_axis" | "atangleaboutaxis" => WorkPlaneKind::AtAngleAboutAxis,
        "through_two_axes" | "throughtwoaxes" => WorkPlaneKind::ThroughTwoAxes,
        _ => WorkPlaneKind::Offset,
    }
}

fn num(id: &str, label: &str, value: f64, unit: &str) -> PropertyControlSpec {
    PropertyControlSpec::QuantityExpression {
        id: id.into(),
        label: label.into(),
        expression: format!("{value} {unit}"),
        unit: unit.into(),
        allow_parameter_menu: true,
    }
}

fn toggle(id: &str, label: &str, value: bool) -> PropertyControlSpec {
    PropertyControlSpec::Toggle {
        id: id.into(),
        label: label.into(),
        value,
    }
}

fn text(id: &str, label: &str, value: String) -> PropertyControlSpec {
    PropertyControlSpec::Text {
        id: id.into(),
        label: label.into(),
        value,
    }
}
