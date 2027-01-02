// SPDX-License-Identifier: GPL-2.0-only
//! Read the section, the flange and the curves of one side from the `features.add` arguments.
use super::{
    super::{
        curve_line::{CurveLine, EdgeUse, LineRequest, curve_line},
        source_args::SourceArgs,
    },
    ENDS, MEASURES, MODES, SECTIONS, SPECIFIES, STRUCTURE_ARGS, place,
    range_fields::{RangeFields, range_of},
    side_names::SideNames,
};
use crate::{
    feature::surfacing_feature::{
        SurfacingGeometryRef, SurfacingInputRefs, SurfacingOperation,
        rolled_edge::{RolledPanel, rolled_panel},
    },
    features::{
        add_registry::AddedFeature,
        arg_schema::{ArgTable, NO_ARGS},
        spec::prelude::*,
        wire_surfacing_refs::{eval_scalar_expr, finalize_with_refs, live_sources},
    },
    surfacing::fillets_blends::edge_roll::{
        RollEnd, RollFlange, RollLaw, RollSection, RollSide, RollStart, RolledEdgeSpec,
    },
};
use oblikovati_api::wire::featureargs::SurfacingEntityRef;

pub(super) type Part<'a> = (&'a mut PartDocument, &'a mut PartEvaluationService);

const SECTION_ARGS: ArgTable = ArgTable {
    text: &["radius", "centerRadius", "tangentOffset", "formFactor"],
    boolean: &["flip"],
    list: &["radiusStations"],
    choice: &[
        (
            "sectionMode",
            &[SECTIONS[0].1, SECTIONS[1].1, SECTIONS[2].1],
        ),
        ("specify", &[SPECIFIES[0].1, SPECIFIES[1].1, SPECIFIES[2].1]),
    ],
    ..NO_ARGS
};
const FLANGE_ARGS: ArgTable = ArgTable {
    text: &["angle", "length"],
    boolean: &["create", "flip"],
    list: &["angleStations", "lengthStations"],
    choice: &[("type", &[ENDS[0].1, ENDS[1].1, ENDS[2].1])],
    ..NO_ARGS
};

/// Refuse a value of `structure` that has no function yet.
pub(super) fn check_structure(source: SourceArgs<'_>) -> Result<(), DomainError> {
    STRUCTURE_ARGS.require_known(&source.label("structure"), &source.args["structure"])
}

/// What a size measures in the arguments, and the value that it has without one.
#[derive(Clone, Copy)]
pub(super) enum SizeUnit {
    Cm,
    Degrees,
}

/// The size in argument `key` with the stations in `${key}Stations`.
pub(super) fn law_arg(
    doc: &PartDocument,
    source: SourceArgs<'_>,
    (key, default): (&str, Option<f64>),
    unit: SizeUnit,
) -> Result<RollLaw, DomainError> {
    let value = match (source.text(key), default) {
        (None, Some(default)) => default,
        _ => unit.read(doc, source.required(key)?, &source.label(key))?,
    };
    let (law, key) = (RollLaw::constant(value), format!("{key}Stations"));
    let given = source.args[&key].as_array().map_or(&[][..], Vec::as_slice);
    if given.is_empty() {
        return Ok(law);
    }
    let (label, stations) = (source.label(&key), given.iter().enumerate());
    let stations = stations.map(|(at, it)| unit.station(doc, it, &format!("{label}[{at}]")));
    law.through(stations.collect::<Result<_, _>>()?)
        .map_err(|cause| wire_err(label, cause))
}

impl SizeUnit {
    fn read(self, doc: &PartDocument, text: &str, label: &str) -> Result<f64, DomainError> {
        match self {
            Self::Cm => eval_length_expr_cm(doc, text, label, 0.0),
            Self::Degrees => Ok(eval_angle_expr_rad(doc, text, label, 0.0)?.to_degrees()),
        }
    }

    /// The contract names the size of a station `radius` or `value`.
    fn station(
        self,
        doc: &PartDocument,
        given: &Value,
        label: &str,
    ) -> Result<(f64, f64), DomainError> {
        let size = given["radius"].as_str().or(given["value"].as_str());
        let (Some(position), Some(size)) = (given["position"].as_f64(), size) else {
            return Err(wire_err(
                format!("{label} {given}"),
                "a position from 0 to 1 and a size",
            ));
        };
        Ok((position, self.read(doc, size, label)?))
    }
}

/// The arguments of one side.
#[derive(Clone, Copy)]
pub(super) struct SideArgs<'a> {
    pub(super) doc: &'a PartDocument,
    pub(super) source: SourceArgs<'a>,
    pub(super) names: &'static SideNames,
}

impl<'a> SideArgs<'a> {
    fn object(
        self,
        [key, kind]: [&'static str; 2],
        table: &ArgTable,
    ) -> Result<SourceArgs<'a>, DomainError> {
        let args = &self.source.args[key];
        table.require_known(kind, args)?;
        Ok(SourceArgs { args, kind })
    }

    pub(super) fn section(self) -> Result<RollSection, DomainError> {
        let source = self.object(self.names.section, &SECTION_ARGS)?;
        let [mode, measure] = self.names.first;
        let mode = table_place(source, "sectionMode", &SECTIONS, mode)?;
        let measure = table_place(source, "specify", &SPECIFIES, measure)?;
        refuse_unused_size(source, measure)?;
        let size = (SPECIFIES[measure].1, self.names.default_sizes[measure]);
        Ok(RollSection {
            mode: MODES[mode],
            measure: MEASURES[measure],
            size: law_arg(self.doc, source, size, SizeUnit::Cm)?,
            form_factor: self.form_factor(source, mode == 0)?,
            flip: source.args["flip"] == true,
        })
    }

    fn form_factor(self, source: SourceArgs<'_>, is_circular: bool) -> Result<f64, DomainError> {
        let key = "formFactor";
        match (source.text(key), is_circular) {
            (None, true) => Ok(1.0),
            (None, false) => Ok(self.names.default_factor),
            (Some(text), false) => eval_scalar_expr(self.doc, text, &source.label(key)),
            (Some(text), true) => Err(wire_err(
                format!("{} {text:?}", source.label(key)),
                "no form factor: a circular section has none",
            )),
        }
    }

    /// The side along the curves of `on`. `start` is the place of its ball.
    pub(super) fn side(
        self,
        on: &SideLine,
        range: &RangeFields,
        (start, pull): (RollStart, Option<[f64; 3]>),
    ) -> Result<RollSide, DomainError> {
        let (panel, panel_body) = on.panel.clone();
        Ok(RollSide {
            panel,
            panel_body,
            curves: on.line.curves.clone(),
            start,
            section: self.section()?,
            flange: self.flange(pull)?,
            range: range_of(self.source, range)?,
        })
    }

    /// `pull` is the direction that a draft angle needs.
    pub(super) fn flange(self, pull: Option<[f64; 3]>) -> Result<RollFlange, DomainError> {
        let source = self.object(self.names.flange, &FLANGE_ARGS)?;
        let end = end_of(source, pull)?;
        refuse_unused_angle(source, end)?;
        Ok(RollFlange {
            create: source.args["create"] != false,
            end,
            angle: law_arg(self.doc, source, ("angle", Some(90.0)), SizeUnit::Degrees)?,
            length: law_arg(self.doc, source, ("length", Some(1.0)), SizeUnit::Cm)?,
            flip: source.args["flip"] == true,
        })
    }
}

fn end_of(source: SourceArgs<'_>, pull: Option<[f64; 3]>) -> Result<RollEnd, DomainError> {
    match (table_place(source, "type", &ENDS, 0)?, pull) {
        (0, _) => Ok(RollEnd::Sweep),
        (1, _) => Ok(RollEnd::Tangent),
        (_, Some(pull)) => Ok(RollEnd::Draft(pull)),
        (_, None) => Err(wire_err(
            source.label("type draftAngle"),
            "a pull direction, which this tool does not have or did not get",
        )),
    }
}

/// The place of the chosen name in its table, or `first` when the request has no `key`.
fn table_place(
    source: SourceArgs<'_>,
    key: &str,
    table: &[(&str, &'static str); 3],
    first: usize,
) -> Result<usize, DomainError> {
    match source.text(key) {
        None => Ok(first),
        Some(_) => {
            let name = source.choice(key, table)?;
            Ok(place(&table.map(|(_, name)| name), &name))
        }
    }
}

/// A size that `specify` did not select would have no effect.
fn refuse_unused_size(source: SourceArgs<'_>, measure: usize) -> Result<(), DomainError> {
    let sizes = SPECIFIES
        .iter()
        .enumerate()
        .filter(|(at, _)| *at != measure);
    let mut unused = sizes.map(|(_, (_, key))| *key);
    let stations = (measure != 0).then_some("radiusStations");
    let given = |key: &&str| !matches!(&source.args[*key], Value::Null) && source.args[*key] != "";
    match unused.by_ref().chain(stations).find(given) {
        None => Ok(()),
        Some(key) => Err(wire_err(
            format!("{} {}", source.label(key), source.args[key]),
            format!("only {} as specify tells", SPECIFIES[measure].1),
        )),
    }
}

fn refuse_unused_angle(source: SourceArgs<'_>, end: RollEnd) -> Result<(), DomainError> {
    let angle = ["angle", "angleStations"]
        .into_iter()
        .find(|key| !source.args[*key].is_null() && source.args[*key] != "");
    match (end, angle) {
        (RollEnd::Tangent, Some(key)) => Err(wire_err(
            format!("{} {}", source.label(key), source.args[key]),
            "no angle: a tangent flange continues the wall",
        )),
        _ => Ok(()),
    }
}

/// The flange of a roll with a wall continues the wall, thus it has no other side.
pub(super) fn refuse_flange_flip(
    source: SourceArgs<'_>,
    side: &'static SideNames,
) -> Result<(), DomainError> {
    let [key, label] = side.flange;
    match source.args[key]["flip"] == true {
        true => Err(wire_err(
            format!("{label}.flip true"),
            "false: the flange continues the wall; flip the wall",
        )),
        false => Ok(()),
    }
}

/// The curves of one side with their panel, as the engine and the recompute need them.
pub(super) struct SideLine {
    pub(super) line: CurveLine,
    panel: RolledPanel,
}

/// The selection of the curves of one side.
pub(super) struct SidePicks<'a> {
    pub(super) items: Option<&'a [SurfacingEntityRef]>,
    pub(super) key: &'static str,
    pub(super) chain: bool,
}

/// Read the curves of one side and the panel that has them.
pub(super) fn read_line(
    (doc, eval): Part<'_>,
    source: SourceArgs<'_>,
    picks: &SidePicks<'_>,
) -> Result<SideLine, DomainError> {
    let label = source.label(picks.key);
    let request = LineRequest {
        items: picks.items,
        label: label.clone(),
        edges: EdgeUse::Taken,
        chain: picks.chain,
    };
    let line = curve_line((doc, eval), &request)?;
    let sources = live_sources(doc, eval)?;
    let host = line.host.geom_ref.as_ref();
    let host = host.ok_or_else(|| wire_err(&label, "a curve on a body"))?;
    let panel = rolled_panel(&sources, host, doc.first_rolled_back())
        .map_err(|cause| wire_err(&label, cause))?;
    Ok(SideLine { line, panel })
}

/// Make the feature of a rolled edge. `lines` has the curves of each panel.
pub(super) fn add_rolled_edge(
    doc: &PartDocument,
    (kind, name): (&'static str, &str),
    spec: RolledEdgeSpec,
    lines: Vec<CurveLine>,
) -> AddedFeature {
    let hosts = lines.iter().filter_map(|line| line.host.geom_ref.clone());
    let body_refs: Vec<SurfacingGeometryRef> = hosts.collect();
    let references = SurfacingInputRefs {
        body_refs,
        sketch_curve_refs: lines.into_iter().flat_map(|line| line.references).collect(),
        ..Default::default()
    };
    spec.validate().map_err(|cause| wire_err(kind, cause))?;
    let operation = SurfacingOperation::RolledEdge {
        spec: Box::new(spec),
    };
    let (_, made) = finalize_with_refs(doc, kind, operation, references)?;
    Ok((name.into(), made))
}
