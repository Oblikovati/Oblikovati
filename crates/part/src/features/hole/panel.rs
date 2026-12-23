// SPDX-License-Identifier: GPL-2.0-only
//! The fields of the Hole panel, and the `features.add` request that they make.
use crate::features::{
    panel_input::{PanelInput, PanelRequest},
    spec::{FieldBlueprint, SectionBlueprint},
};
use oblikovati_api::wire::featureargs;
use oblikovati_command_core::SelectorKind;
use oblikovati_foundation::{Dimension, DomainError};
use serde_json::{Value, json};

const TAPPED: &str = "Tapped";
const TAPER_TAPPED: &str = "TaperTapped";

/// A thread, its API name, and the drill that a tap for it needs.
const THREADS: &[(&str, &str)] = &[
    ("M3x0.5", "2.5 mm"),
    ("M4x0.7", "3.3 mm"),
    ("M5x0.8", "4.2 mm"),
    ("M6x1", "5 mm"),
    ("M8x1.25", "6.8 mm"),
    ("M10x1.5", "8.5 mm"),
    ("1/16-27 NPT", "6.2 mm"),
    ("1/8-27 NPT", "8.5 mm"),
    ("1/4-18 NPT", "11.1 mm"),
    ("3/8-18 NPT", "14.5 mm"),
    ("1/2-14 NPT", "18 mm"),
];

const BORE: &[FieldBlueprint] = &[
    FieldBlueprint::Selector {
        id: "placement",
        label: "Placement Face",
        kind: SelectorKind::Face,
        min_count: 1,
        max_count: Some(1),
    },
    FieldBlueprint::Choice {
        id: "hole_type",
        label: "Type",
        options: &["Simple", "Clearance", TAPPED, TAPER_TAPPED],
        default_selected: "Simple",
        radio: false,
    },
    FieldBlueprint::PositiveQuantity {
        id: "diameter",
        label: "Diameter (Simple)",
        dimension: Dimension::Length,
        default_expr: "6 mm",
    },
    FieldBlueprint::Choice {
        id: "fastener",
        label: "Fastener (Clearance)",
        options: &[
            "M2", "M2.5", "M3", "M4", "M5", "M6", "M8", "M10", "M12", "M16", "M20", "M24",
        ],
        default_selected: "M6",
        radio: false,
    },
    FieldBlueprint::Choice {
        id: "fit",
        label: "Fit (Clearance)",
        options: &["Close", "Normal", "Loose"],
        default_selected: "Normal",
        radio: false,
    },
    FieldBlueprint::Choice {
        id: "thread",
        label: "Thread (Tapped)",
        options: &[
            THREADS[0].0,
            THREADS[1].0,
            THREADS[2].0,
            THREADS[3].0,
            THREADS[4].0,
            THREADS[5].0,
            THREADS[6].0,
            THREADS[7].0,
            THREADS[8].0,
            THREADS[9].0,
            THREADS[10].0,
        ],
        default_selected: THREADS[3].0,
        radio: false,
    },
    FieldBlueprint::Toggle {
        id: "left_handed",
        label: "Left-Hand Thread",
        default_checked: false,
    },
];

pub(crate) const TERMINATION: &[FieldBlueprint] = &[
    FieldBlueprint::Choice {
        id: "termination",
        label: "Termination",
        options: &["ThroughAll", "Distance", "ToSurface"],
        default_selected: "ThroughAll",
        radio: false,
    },
    FieldBlueprint::Selector {
        id: "termination_surface",
        label: "Termination Surface",
        kind: SelectorKind::WorkPlane,
        min_count: 0,
        max_count: Some(1),
    },
    FieldBlueprint::PositiveQuantity {
        id: "depth",
        label: "Depth",
        dimension: Dimension::Length,
        default_expr: "10 mm",
    },
];

const BOTTOM: &[FieldBlueprint] = &[
    FieldBlueprint::Choice {
        id: "drill_point",
        label: "Drill Point",
        options: &["Flat", "Angle"],
        default_selected: "Flat",
        radio: false,
    },
    FieldBlueprint::PositiveQuantity {
        id: "tip_angle",
        label: "Drill Point Angle",
        dimension: Dimension::Angle,
        default_expr: "118 deg",
    },
];

pub(crate) const SEAT: &[FieldBlueprint] = &[
    FieldBlueprint::Choice {
        id: "seat",
        label: "Seat",
        options: &["None", "Counterbore", "Countersink", "Spotface"],
        default_selected: "None",
        radio: false,
    },
    FieldBlueprint::PositiveQuantity {
        id: "seat_diameter",
        label: "Seat Diameter",
        dimension: Dimension::Length,
        default_expr: "10 mm",
    },
    FieldBlueprint::PositiveQuantity {
        id: "seat_depth",
        label: "Seat Depth",
        dimension: Dimension::Length,
        default_expr: "3 mm",
    },
    FieldBlueprint::PositiveQuantity {
        id: "seat_angle",
        label: "Countersink Angle",
        dimension: Dimension::Angle,
        default_expr: "90 deg",
    },
];

const fn section(
    id: &'static str,
    title: &'static str,
    fields: &'static [FieldBlueprint],
) -> SectionBlueprint {
    SectionBlueprint {
        id,
        title,
        collapsed: false,
        fields,
    }
}

pub(super) const SECTIONS: &[SectionBlueprint] = &[
    section("hole", "Hole Geometry", BORE),
    section("end", "Termination", TERMINATION),
    section("bottom", "Bottom", BOTTOM),
    section("seat", "Seat", SEAT),
];

pub(crate) fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let face = input.single_pick("placement")?;
    let mut args = json!({ "faceRef": input.face_key("placement", &face)? });
    add_bore(input, &mut args)?;
    add_end(input, &mut args)?;
    add_seat(input, &mut args)?;
    Ok(PanelRequest::feature(featureargs::KIND_HOLE, args))
}

fn add_bore(input: &mut PanelInput<'_>, args: &mut Value) -> Result<(), DomainError> {
    match input.choice("hole_type")?.as_str() {
        "Clearance" => {
            let fits = [("Close", "close"), ("Normal", "medium"), ("Loose", "free")];
            let (fastener, fit) = (input.choice("fastener")?, input.choice_as("fit", &fits)?);
            args["clearance"] = json!({ "fastener": fastener, "fit": fit });
        }
        TAPPED => add_thread(input, args, "tapped")?,
        TAPER_TAPPED => add_thread(input, args, "taperTapped")?,
        _ => args["diameter"] = json!(input.expression("diameter")?),
    }
    input.not_applicable(&["diameter", "fastener", "fit", "thread", "left_handed"]);
    Ok(())
}

/// The bore of a threaded hole is the drill for its tap.
fn add_thread(input: &mut PanelInput<'_>, args: &mut Value, tap: &str) -> Result<(), DomainError> {
    let thread = input.choice("thread")?;
    let row = THREADS.iter().find(|(name, _)| *name == thread);
    let (_, drill) = row.ok_or_else(|| input.refuse("thread", "a thread of the list"))?;
    args["tap"] = json!(tap);
    args["designation"] = json!(thread);
    args["diameter"] = json!(drill);
    args["leftHanded"] = json!(input.toggle("left_handed")?);
    Ok(())
}

fn add_end(input: &mut PanelInput<'_>, args: &mut Value) -> Result<(), DomainError> {
    let termination = add_termination(input, args)?;
    let has_tip = input.choice("drill_point")? == "Angle";
    if has_tip && termination != "through-all" {
        args["drillPoint"] = json!("angled");
        args["tipAngle"] = json!(input.expression("tip_angle")?);
    }
    input.not_applicable(&["tip_angle"]);
    Ok(())
}

/// Read the fields of [`TERMINATION`]; gives the API name of the choice.
pub(crate) fn add_termination(
    input: &mut PanelInput<'_>,
    args: &mut Value,
) -> Result<&'static str, DomainError> {
    let names = [
        ("ThroughAll", "through-all"),
        ("Distance", "distance"),
        ("ToSurface", "to-face"),
    ];
    let termination = input.choice_as("termination", &names)?;
    args["termination"] = json!(termination);
    match termination {
        "distance" => args["depth"] = json!(input.expression("depth")?),
        "to-face" => args["toFace"] = json!(input.plane_ref("termination_surface")?),
        _ => {}
    }
    input.not_applicable(&["depth", "termination_surface"]);
    Ok(termination)
}

/// Read the fields of [`SEAT`].
pub(crate) fn add_seat(input: &mut PanelInput<'_>, args: &mut Value) -> Result<(), DomainError> {
    let names = [
        ("None", "drilled"),
        ("Counterbore", "counterbore"),
        ("Countersink", "countersink"),
        ("Spotface", "spotface"),
    ];
    let seat = input.choice_as("seat", &names)?;
    args["type"] = json!(seat);
    match seat {
        "counterbore" | "spotface" => {
            args["counterDiameter"] = json!(input.expression("seat_diameter")?);
            args["counterDepth"] = json!(input.expression("seat_depth")?);
        }
        "countersink" => {
            args["sinkDiameter"] = json!(input.expression("seat_diameter")?);
            args["includedAngle"] = json!(input.expression("seat_angle")?);
        }
        _ => {}
    }
    input.not_applicable(&["seat_diameter", "seat_depth", "seat_angle"]);
    Ok(())
}
