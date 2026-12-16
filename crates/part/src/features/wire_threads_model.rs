// SPDX-License-Identifier: GPL-2.0-only
//! Part model-tree, model-health, and thread-table/resolution wire handlers
//! (`model.tree`, `analysis.modelHealth`, `threads.tableQuery`, `threads.resolve`).

use crate::{
    document::PartDocument,
    eval::{EvaluatedPart, PartEvaluationService},
    features::{
        wire_ext::{decode_json, encode_json},
        wire_helpers::wire_err,
    },
};
use oblikovati_api::wire::{
    FeatureHealth, FeatureInfo, METHOD_ANALYSIS_MODEL_HEALTH, METHOD_MODEL_TREE,
    METHOD_THREADS_RESOLVE, METHOD_THREADS_TABLE_QUERY, ModelHealthResult, ModelTreeResult,
    ResolveThreadArgs, ThreadInfoResult, ThreadTableQueryArgs, ThreadTableQueryResult,
};
use oblikovati_foundation::{Document, DomainError};
use oblikovati_parameters::ParameterWireService;

const INCH_PER_MM: f64 = 25.4;

struct ThreadEntry {
    name: &'static str,
    imperial: bool,
    pitches: &'static [f64],
}

const METRIC_SIZES: &[ThreadEntry] = &[
    ThreadEntry {
        name: "M2",
        imperial: false,
        pitches: &[0.4, 0.25],
    },
    ThreadEntry {
        name: "M3",
        imperial: false,
        pitches: &[0.5, 0.35],
    },
    ThreadEntry {
        name: "M4",
        imperial: false,
        pitches: &[0.7, 0.5],
    },
    ThreadEntry {
        name: "M5",
        imperial: false,
        pitches: &[0.8, 0.5],
    },
    ThreadEntry {
        name: "M6",
        imperial: false,
        pitches: &[1.0, 0.75],
    },
    ThreadEntry {
        name: "M8",
        imperial: false,
        pitches: &[1.25, 1.0],
    },
    ThreadEntry {
        name: "M10",
        imperial: false,
        pitches: &[1.5, 1.25, 1.0],
    },
    ThreadEntry {
        name: "M12",
        imperial: false,
        pitches: &[1.75, 1.5, 1.25],
    },
    ThreadEntry {
        name: "M16",
        imperial: false,
        pitches: &[2.0, 1.5],
    },
    ThreadEntry {
        name: "M20",
        imperial: false,
        pitches: &[2.5, 1.5],
    },
    ThreadEntry {
        name: "M24",
        imperial: false,
        pitches: &[3.0, 2.0],
    },
];

const ANSI_SIZES: &[ThreadEntry] = &[
    ThreadEntry {
        name: "#6",
        imperial: true,
        pitches: &[INCH_PER_MM / 32.0, INCH_PER_MM / 40.0],
    },
    ThreadEntry {
        name: "#8",
        imperial: true,
        pitches: &[INCH_PER_MM / 32.0, INCH_PER_MM / 36.0],
    },
    ThreadEntry {
        name: "#10",
        imperial: true,
        pitches: &[INCH_PER_MM / 24.0, INCH_PER_MM / 32.0],
    },
    ThreadEntry {
        name: "1/4",
        imperial: true,
        pitches: &[INCH_PER_MM / 20.0, INCH_PER_MM / 28.0],
    },
    ThreadEntry {
        name: "3/8",
        imperial: true,
        pitches: &[INCH_PER_MM / 16.0, INCH_PER_MM / 24.0],
    },
    ThreadEntry {
        name: "1/2",
        imperial: true,
        pitches: &[INCH_PER_MM / 13.0, INCH_PER_MM / 20.0],
    },
];

/// Dispatch `model.tree`, `analysis.modelHealth`, `threads.tableQuery`, and `threads.resolve`.
pub(crate) fn try_dispatch_model_and_threads(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    Some(match method {
        METHOD_MODEL_TREE => handle_model_tree(doc, eval),
        METHOD_ANALYSIS_MODEL_HEALTH => handle_model_health(doc, eval),
        METHOD_THREADS_TABLE_QUERY => handle_thread_table_query(json),
        METHOD_THREADS_RESOLVE => handle_thread_resolve(json),
        _ => return None,
    })
}

fn handle_model_tree(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
) -> Result<String, DomainError> {
    let evaluated = eval.evaluate(doc)?;
    let param_list = ParameterWireService::list(doc.parameters())
        .map_err(|e| wire_err(METHOD_MODEL_TREE, e.0))?;
    let parameters: Vec<String> = param_list
        .parameters
        .unwrap_or_default()
        .into_iter()
        .map(|p| p.name)
        .collect();
    let features = collect_feature_infos(doc, &evaluated);
    encode_json(&ModelTreeResult {
        document: doc.base().metadata().display_name.clone(),
        parameters: Some(parameters),
        sketches: doc.sketches().sketches().len() as i64,
        features: Some(features),
        bodies: evaluated.body_count() as i64,
    })
}

fn collect_feature_infos(doc: &PartDocument, evaluated: &EvaluatedPart) -> Vec<FeatureInfo> {
    doc.features()
        .features()
        .iter()
        .map(|f| FeatureInfo {
            id: f.id().0,
            name: f.name().to_owned(),
            kind: f.definition().kind().to_owned(),
            suppressed: doc.feature_suppressed(f.id()).unwrap_or(f.suppressed()),
            health: evaluated.feature_health_summary(f.id()),
        })
        .collect()
}

fn handle_model_health(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
) -> Result<String, DomainError> {
    let evaluated = eval.evaluate(doc)?;
    let unhealthy = collect_unhealthy_features(doc, &evaluated);
    let sick_count = unhealthy.len() as i64;
    let overall = if sick_count == 0 { "ok" } else { "error" }.into();
    encode_json(&ModelHealthResult {
        overall,
        sick_count,
        unhealthy: (!unhealthy.is_empty()).then_some(unhealthy),
    })
}

fn collect_unhealthy_features(doc: &PartDocument, evaluated: &EvaluatedPart) -> Vec<FeatureHealth> {
    doc.features()
        .features()
        .iter()
        .filter_map(|f| {
            let reason = evaluated.feature_health_summary(f.id());
            (!reason.is_empty()).then(|| FeatureHealth {
                name: f.name().to_owned(),
                status: "error".into(),
                reason,
            })
        })
        .collect()
}

fn handle_thread_table_query(json: &str) -> Result<String, DomainError> {
    let args: ThreadTableQueryArgs = decode_json(METHOD_THREADS_TABLE_QUERY, json)?;
    let mut out = ThreadTableQueryResult {
        thread_types: Some(vec!["ISO".into(), "ANSI".into(), "JIS".into()]),
        nominal_sizes: None,
        designations: None,
        classes: None,
    };
    if args.thread_type.is_empty() {
        return encode_json(&out);
    }
    let sizes = sizes_for_standard(&args.thread_type)?;
    out.nominal_sizes = Some(sizes.iter().map(|s| s.name.to_owned()).collect());
    if !args.nominal_size.is_empty() {
        fill_designations_and_classes(sizes, &args, &mut out)?;
    }
    encode_json(&out)
}

fn fill_designations_and_classes(
    sizes: &[ThreadEntry],
    args: &ThreadTableQueryArgs,
    out: &mut ThreadTableQueryResult,
) -> Result<(), DomainError> {
    let entry = sizes
        .iter()
        .find(|s| s.name == args.nominal_size)
        .ok_or_else(|| {
            wire_err(
                format!("thread size {:?}", args.nominal_size),
                format!("valid size in {}", args.thread_type),
            )
        })?;
    let designations = entry
        .pitches
        .iter()
        .map(|&p| format_designation(entry, p))
        .collect();
    out.designations = Some(designations);
    out.classes = Some(classes_for_standard(&args.thread_type));
    Ok(())
}

struct ParsedDesignation {
    major_mm: f64,
    pitch_mm: f64,
    nominal: String,
    standard: &'static str,
    metric: bool,
}

fn handle_thread_resolve(json: &str) -> Result<String, DomainError> {
    let args: ResolveThreadArgs = decode_json(METHOD_THREADS_RESOLVE, json)?;
    let parsed = parse_designation(&args.designation)?;
    encode_json(&build_thread_info(args, parsed))
}

fn build_thread_info(args: ResolveThreadArgs, p: ParsedDesignation) -> ThreadInfoResult {
    let height = 0.866_025_403_784_438_6 * p.pitch_mm;
    let minor = (p.major_mm - 1.25 * height).max(0.1);
    let pitch_diam = (p.major_mm - 0.75 * height).max(minor);
    ThreadInfoResult {
        designation: args.designation,
        thread_type: p.standard.into(),
        nominal_size: p.nominal,
        class: args.class,
        metric: p.metric,
        internal: args.internal,
        right_handed: !args.left_handed,
        tapered: args.tapered,
        pitch: p.pitch_mm,
        major_diameter: p.major_mm,
        minor_diameter: minor,
        pitch_diameter: pitch_diam,
        tap_drill_diameter: (p.major_mm - p.pitch_mm).max(0.1),
    }
}

fn sizes_for_standard(standard: &str) -> Result<&'static [ThreadEntry], DomainError> {
    match standard.to_ascii_uppercase().as_str() {
        "ISO" | "JIS" => Ok(METRIC_SIZES),
        "ANSI" => Ok(ANSI_SIZES),
        other => Err(wire_err(
            format!("threadType {other:?}"),
            "ISO, ANSI, or JIS",
        )),
    }
}

fn classes_for_standard(standard: &str) -> Vec<String> {
    if standard.eq_ignore_ascii_case("ANSI") {
        return vec!["2A".into(), "2B".into(), "3A".into(), "3B".into()];
    }
    vec!["6g".into(), "6H".into()]
}

fn format_designation(entry: &ThreadEntry, pitch_mm: f64) -> String {
    if entry.imperial {
        let tpi = (INCH_PER_MM / pitch_mm).round() as i64;
        return format!("{}-{tpi} UNC", entry.name);
    }
    format!("{}x{pitch_mm}", entry.name)
}

fn parse_designation(raw: &str) -> Result<ParsedDesignation, DomainError> {
    let trimmed = raw.trim();
    if let Some(rest) = trimmed
        .strip_prefix('M')
        .or_else(|| trimmed.strip_prefix('m'))
    {
        return parse_metric_designation(rest, trimmed);
    }
    if trimmed.contains('-') {
        return parse_ansi_designation(trimmed);
    }
    Err(wire_err(
        format!("thread designation {trimmed:?}"),
        "ISO metric (e.g. M6x1.0) or ANSI imperial (e.g. 1/4-20 UNC) designation",
    ))
}

fn parse_metric_designation(rest: &str, full: &str) -> Result<ParsedDesignation, DomainError> {
    let (size_str, pitch_opt) = rest
        .split_once(['x', 'X'])
        .map_or((rest, None), |(s, p)| (s, Some(p)));
    let major: f64 = size_str.trim().parse().map_err(|_| {
        wire_err(
            format!("thread designation {full:?}"),
            "numeric metric major diameter",
        )
    })?;
    let pitch = parse_metric_pitch(pitch_opt, major)?;
    validate_positive_thread_dims(major, pitch, full)?;
    Ok(ParsedDesignation {
        major_mm: major,
        pitch_mm: pitch,
        nominal: format!("M{}", size_str.trim()),
        standard: "ISO",
        metric: true,
    })
}

fn parse_metric_pitch(pitch_opt: Option<&str>, major: f64) -> Result<f64, DomainError> {
    match pitch_opt {
        Some(p) => p.trim().parse::<f64>().map_err(|_| {
            wire_err(
                format!("thread pitch {p:?}"),
                "positive numeric pitch in mm",
            )
        }),
        None => Ok(default_metric_pitch(major)),
    }
}

fn parse_ansi_designation(full: &str) -> Result<ParsedDesignation, DomainError> {
    let primary = full.split_whitespace().next().unwrap_or(full);
    let (size_str, tpi_str) = primary.split_once('-').ok_or_else(|| {
        wire_err(
            format!("thread designation {full:?}"),
            "ANSI designation such as 1/4-20 UNC or #8-32 UNC",
        )
    })?;
    let major_mm = parse_ansi_major_inches(size_str, full)? * INCH_PER_MM;
    let tpi: f64 = tpi_str
        .trim()
        .parse()
        .map_err(|_| wire_err(format!("thread TPI {tpi_str:?}"), "positive TPI value"))?;
    let pitch_mm = INCH_PER_MM / tpi;
    validate_positive_thread_dims(major_mm, pitch_mm, full)?;
    Ok(ParsedDesignation {
        major_mm,
        pitch_mm,
        nominal: size_str.trim().to_owned(),
        standard: "ANSI",
        metric: false,
    })
}

fn parse_ansi_major_inches(size_str: &str, full: &str) -> Result<f64, DomainError> {
    let s = size_str.trim();
    if let Some(num) = s.strip_prefix('#') {
        let gauge: f64 = num
            .parse()
            .map_err(|_| wire_err(format!("thread gauge {s:?}"), "numeric ANSI gauge"))?;
        return Ok(0.060 + 0.013 * gauge);
    }
    if let Some((num_s, den_s)) = s.split_once('/') {
        let num: f64 = num_s
            .parse()
            .map_err(|_| wire_err(format!("thread fraction {full:?}"), "numeric numerator"))?;
        let den: f64 = den_s
            .parse()
            .map_err(|_| wire_err(format!("thread fraction {full:?}"), "numeric denominator"))?;
        return Ok(num / den);
    }
    s.parse::<f64>()
        .map_err(|_| wire_err(format!("thread size {s:?}"), "ANSI size in inches"))
}

fn validate_positive_thread_dims(major: f64, pitch: f64, full: &str) -> Result<(), DomainError> {
    if !major.is_finite() || major <= 0.0 || !pitch.is_finite() || pitch <= 0.0 {
        return Err(wire_err(
            format!("thread designation {full:?}"),
            "positive finite major diameter and pitch",
        ));
    }
    Ok(())
}

fn default_metric_pitch(major_mm: f64) -> f64 {
    METRIC_SIZES
        .iter()
        .find(|e| e.name.strip_prefix('M').and_then(|s| s.parse::<f64>().ok()) == Some(major_mm))
        .map_or(1.0, |e| e.pitches[0])
}

#[cfg(test)]
#[path = "wire_threads_model_tests.rs"]
mod tests;
