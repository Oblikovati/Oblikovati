// SPDX-License-Identifier: GPL-2.0-only
//! The panel values that show the inputs of an existing hole.
use super::fields;
use crate::{
    feature::hole::{
        HoleDrillPoint, HoleExtent, HoleFastenerFit, HoleKind, HoleOptions, HoleSeat,
        HoleTerminationSurface, HoleThreadSpec,
    },
    features::{spec::prelude::*, wire_helpers::origin_plane_ref},
    kernel::body_queries::hex_key,
};

pub(crate) fn extent(extent: &HoleExtent, doc: &PartDocument) -> InitialPanelValues {
    match extent {
        HoleExtent::ThroughAll => panel_map([("termination", choice_value("Through All"))]),
        HoleExtent::ToSurface(surface) => panel_map([
            ("termination", choice_value("To Surface")),
            ("termination_surface", sel_val(vec![surface_tag(surface)])),
        ]),
        HoleExtent::Distance(depth) => panel_map([
            ("termination", choice_value("Distance")),
            ("depth", length_value(depth, doc)),
        ]),
    }
}

fn surface_tag(surface: &HoleTerminationSurface) -> String {
    match surface {
        HoleTerminationSurface::OriginPlane(plane) => origin_plane_ref(*plane).into(),
        HoleTerminationSurface::WorkPlane(id) => format!("plane/{}", id.0),
        HoleTerminationSurface::Face(key) => format!("face:{}", hex_key(key)),
    }
}

pub(super) fn bore(options: &HoleOptions) -> InitialPanelValues {
    let mut values = panel_map([
        ("hole_type", choice_value(hole_kind_label(options.kind))),
        ("extend_start", PanelValue::Toggle(options.extend_start)),
    ]);
    if let Some(fastener) = &options.fastener {
        insert_fastener_values(&mut values, fastener);
    }
    if let Some(thread) = &options.thread {
        values.extend(shown_thread(thread, options.kind));
    }
    if let HoleDrillPoint::Angle(degrees) = options.drill_point {
        values.insert("drill_point".into(), choice_value("Angle"));
        values.insert("tip_angle".into(), expr_val(degrees, "deg"));
    }
    values
}

fn hole_kind_label(kind: HoleKind) -> &'static str {
    match kind {
        HoleKind::Simple => fields::SIMPLE,
        HoleKind::Clearance => fields::CLEARANCE,
        HoleKind::Tapped => fields::TAPPED,
        HoleKind::TaperTapped => fields::TAPER_TAPPED,
    }
}

fn insert_fastener_values(
    values: &mut InitialPanelValues,
    fastener: &crate::feature::hole::HoleFastenerSpec,
) {
    let fit = match fastener.fit {
        HoleFastenerFit::Close => "Close",
        HoleFastenerFit::Normal => "Normal",
        HoleFastenerFit::Loose => "Loose",
    };
    values.insert("fastener".into(), choice_value(&fastener.size));
    values.insert("fit".into(), choice_value(fit));
}

fn shown_thread(thread: &HoleThreadSpec, kind: HoleKind) -> InitialPanelValues {
    let is_metric = thread.profile == fields::ISO_METRIC;
    let list = match kind {
        HoleKind::TaperTapped => "thread_pipe",
        _ if is_metric => "thread",
        _ => "thread_unified",
    };
    let profile = [fields::UNIFIED, fields::ISO_METRIC][usize::from(is_metric)];
    let hand = ["Right Hand", fields::LEFT_HAND][usize::from(thread.left_hand)];
    panel_map([
        ("thread_type", choice_value(profile)),
        (list, choice_value(&thread.designation)),
        ("full_depth", PanelValue::Toggle(thread.full_depth)),
        ("thread_direction", choice_value(hand)),
    ])
}

fn seat_pair(
    kind: &'static str,
    diameter: PanelValue,
    size: (&'static str, PanelValue),
) -> InitialPanelValues {
    panel_map([
        ("seat", choice_value(kind)),
        ("seat_diameter", diameter),
        size,
    ])
}

pub(crate) fn seat(seat: &HoleSeat, doc: &PartDocument) -> InitialPanelValues {
    match seat {
        HoleSeat::None => panel_map([("seat", choice_value("None"))]),
        HoleSeat::Counterbore { diameter, depth } => {
            seat_with_depth("Counterbore", diameter, depth, doc)
        }
        HoleSeat::Spotface { diameter, depth } => seat_with_depth("Spotface", diameter, depth, doc),
        HoleSeat::Countersink {
            diameter,
            angle_deg,
        } => {
            let field = ("seat_angle", expr_val(*angle_deg, "deg"));
            seat_pair("Countersink", length_value(diameter, doc), field)
        }
    }
}

fn seat_with_depth(
    kind: &'static str,
    diameter: &crate::feature::work_geometry::DatumLength,
    depth: &crate::feature::work_geometry::DatumLength,
    doc: &PartDocument,
) -> InitialPanelValues {
    seat_pair(
        kind,
        length_value(diameter, doc),
        ("seat_depth", length_value(depth, doc)),
    )
}
