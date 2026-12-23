// SPDX-License-Identifier: GPL-2.0-only
//! The panel values that show the inputs of an existing hole.
use crate::{
    feature::hole::{HoleDrillPoint, HoleExtent, HoleFastenerFit, HoleKind, HoleOptions, HoleSeat},
    features::spec::prelude::*,
};

pub(super) fn extent(extent: &HoleExtent, doc: &PartDocument) -> InitialPanelValues {
    match extent {
        HoleExtent::ThroughAll => panel_map([("termination", choice_value("ThroughAll"))]),
        HoleExtent::ToSurface(_) => panel_map([("termination", choice_value("ToSurface"))]),
        HoleExtent::Distance(depth) => panel_map([
            ("termination", choice_value("Distance")),
            ("depth", length_value(depth, doc)),
        ]),
    }
}

pub(super) fn bore(options: &HoleOptions) -> InitialPanelValues {
    let kind = match options.kind {
        HoleKind::Simple => "Simple",
        HoleKind::Clearance => "Clearance",
        HoleKind::Tapped => "Tapped",
        HoleKind::TaperTapped => "TaperTapped",
    };
    let mut values = panel_map([("hole_type", choice_value(kind))]);
    if let Some(fastener) = &options.fastener {
        let fit = match fastener.fit {
            HoleFastenerFit::Close => "Close",
            HoleFastenerFit::Normal => "Normal",
            HoleFastenerFit::Loose => "Loose",
        };
        values.insert("fastener".into(), choice_value(&fastener.size));
        values.insert("fit".into(), choice_value(fit));
    }
    if let Some(thread) = &options.thread {
        let left_hand = PanelValue::Toggle(thread.left_hand);
        values.insert("thread".into(), choice_value(&thread.designation));
        values.insert("left_handed".into(), left_hand);
    }
    let tip = match options.drill_point {
        HoleDrillPoint::Flat => return values,
        HoleDrillPoint::Angle(degrees) => expr_val(degrees, "deg"),
    };
    values.insert("drill_point".into(), choice_value("Angle"));
    values.insert("tip_angle".into(), tip);
    values
}

pub(super) fn seat(seat: &HoleSeat, doc: &PartDocument) -> InitialPanelValues {
    let (kind, diameter, size) = match seat {
        HoleSeat::None => return panel_map([("seat", choice_value("None"))]),
        HoleSeat::Counterbore { diameter, depth } => (
            "Counterbore",
            diameter,
            ("seat_depth", length_value(depth, doc)),
        ),
        HoleSeat::Spotface { diameter, depth } => (
            "Spotface",
            diameter,
            ("seat_depth", length_value(depth, doc)),
        ),
        HoleSeat::Countersink {
            diameter,
            angle_deg,
        } => (
            "Countersink",
            diameter,
            ("seat_angle", expr_val(*angle_deg, "deg")),
        ),
    };
    panel_map([
        ("seat", choice_value(kind)),
        ("seat_diameter", length_value(diameter, doc)),
        size,
    ])
}
