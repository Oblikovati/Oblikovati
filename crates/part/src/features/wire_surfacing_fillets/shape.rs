// SPDX-License-Identifier: GPL-2.0-only
//! The crown and the number of spans of `surfaceFillet` (#4405).

use crate::{
    document::PartDocument,
    features::{
        wire_helpers::wire_err,
        wire_surfacing_refs::{eval_length_expr, eval_scalar_expr_or},
    },
    surfacing::fillets_blends::{CrownMode, FilletCrown, FilletSpans, SurfaceFilletMode},
};
use oblikovati_api::wire::featureargs::SurfaceFillet;
use oblikovati_foundation::DomainError;

const VALUE: &str = "surfaceFillet.crownValue";
/// A larger number would be an error of the user: the accuracy never needs so many spans.
const LARGEST_COUNT: i64 = 128;

/// Only a chamfer has a crown.
pub(super) fn parse_crown(
    doc: &PartDocument,
    args: &SurfaceFillet,
    section: SurfaceFilletMode,
) -> Result<FilletCrown, DomainError> {
    let mode = parse_crown_mode(&args.crown_mode)?;
    let text = args.crown_value.trim();
    let value = match mode {
        _ if text.is_empty() => 0.0,
        CrownMode::Proportional => eval_scalar_expr_or(doc, text, 0.0, VALUE)?,
        CrownMode::Absolute => eval_length_expr(doc, text, VALUE)?,
    };
    if section != SurfaceFilletMode::G0Chamfer && value != 0.0 {
        let expected = format!("the section mode g0Chamfer for the value {text:?}");
        return Err(wire_err(VALUE, expected));
    }
    Ok(FilletCrown { mode, value })
}

fn parse_crown_mode(raw: &str) -> Result<CrownMode, DomainError> {
    match raw.trim() {
        "" | "proportional" => Ok(CrownMode::Proportional),
        "absolute" => Ok(CrownMode::Absolute),
        other => {
            let expected = format!("proportional|absolute, got {other:?}");
            Err(wire_err("surfaceFillet.crownMode", expected))
        }
    }
}

pub(super) fn parse_spans(args: &SurfaceFillet) -> Result<FilletSpans, DomainError> {
    let spans = match args.span_rule.trim() {
        "" if args.max_spans == 0 => return Ok(FilletSpans::Automatic),
        "maximum" => FilletSpans::Maximum,
        "exact" => FilletSpans::Exact,
        other => {
            let count = args.max_spans;
            let expected = format!("maximum|exact for {count} spans, got {other:?}");
            return Err(wire_err("surfaceFillet.spanRule", expected));
        }
    };
    if !(1..=LARGEST_COUNT).contains(&args.max_spans) {
        let expected = format!("1 to {LARGEST_COUNT} spans, got {}", args.max_spans);
        return Err(wire_err("surfaceFillet.maxSpans", expected));
    }
    Ok(spans(args.max_spans as usize))
}
