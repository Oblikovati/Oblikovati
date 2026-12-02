// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use oblikovati_model::{
    history::{SketchCircularPatternRequest, SketchRectangularPatternRequest},
    sketch::SketchEntityId,
};
use std::collections::BTreeSet;

pub(super) fn apply<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    request: AddSketchPatternArgs,
) -> Result<Vec<u8>, Error> {
    let (document, sketch) = active_sketch(files, request.sketch_index)?;
    if request.kind == "circular" {
        let input = prepare_circular(request)?;
        return run_pattern_command(files, document, "Create circular sketch pattern", |s, r| {
            let p = s
                .create_circular_pattern_from_expressions(sketch, input, r)
                .map_err(api_error)?;
            Ok(p.members
                .into_iter()
                .flat_map(|m| m.entities.into_iter().map(|id| id.0))
                .collect())
        });
    }
    let input = prepare(request)?;
    run_pattern_command(
        files,
        document,
        "Create rectangular sketch pattern",
        |s, r| {
            let p = s
                .create_pattern_from_expressions(sketch, input, r)
                .map_err(api_error)?;
            Ok(p.members
                .into_iter()
                .flat_map(|m| m.entities.into_iter().map(|id| id.0))
                .collect())
        },
    )
}

fn run_pattern_command<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    document: u64,
    label: &str,
    build: impl FnOnce(
        &mut oblikovati_model::history::DocumentSnapshot,
        &mut oblikovati_model::history::RecipeReservations<'_>,
    ) -> Result<Vec<u64>, Error>,
) -> Result<Vec<u8>, Error> {
    files
        .commands(document)
        .map_err(api_error)?
        .run_projected(label, build, |_, created| {
            encode(&AddSketchPatternResult {
                created: Some(created),
            })
        })
        .map_err(api_error)
}

fn parse_seed_entities(entities: Option<Vec<u64>>) -> Result<Vec<SketchEntityId>, Error> {
    let seed: Vec<_> = entities
        .unwrap_or_default()
        .into_iter()
        .map(SketchEntityId)
        .collect();
    if seed.is_empty() {
        return Err(Error(
            "sketch.addPattern entities []: expected at least one seed entity".into(),
        ));
    }
    Ok(seed)
}

fn prepare_circular(request: AddSketchPatternArgs) -> Result<SketchCircularPatternRequest, Error> {
    let seed = parse_seed_entities(request.entities)?;
    let count = count(request.count)?;
    let center = match request.center.as_deref() {
        Some([x, y]) if x.is_finite() && y.is_finite() => [*x, *y],
        None | Some([]) => [0.0, 0.0],
        Some(other) => {
            return Err(Error(format!(
                "sketch.addPattern center {other:?}: expected two finite coordinates"
            )));
        }
    };
    let angle = if request.angle.trim().is_empty() {
        "360 deg".to_owned()
    } else {
        request.angle
    };
    Ok(SketchCircularPatternRequest {
        seed,
        center,
        count,
        count_value: None,
        angle,
        fitted: true,
        reverse: false,
        symmetric: false,
        associative: true,
        boundary: None,
        suppressed: BTreeSet::new(),
    })
}
fn prepare(request: AddSketchPatternArgs) -> Result<SketchRectangularPatternRequest, Error> {
    if request.kind != "rectangular" {
        return Err(Error(format!(
            "sketch.addPattern kind {:?}: expected rectangular or circular",
            request.kind
        )));
    }
    let seed = parse_seed_entities(request.entities)?;
    Ok(SketchRectangularPatternRequest {
        seed,
        counts: [count(request.count1)?, count(request.count2)?],
        directions: [
            direction(request.dir1, [1., 0.])?,
            direction(request.dir2, [0., 1.])?,
        ],
        spacing: [request.spacing1, request.spacing2],
        fitted: false,
        suppressed: BTreeSet::new(),
        associative: true,
        options: Default::default(),
    })
}
fn count(value: i64) -> Result<u32, Error> {
    u32::try_from(value)
        .ok()
        .filter(|count| *count > 0)
        .ok_or_else(|| {
            Error(format!(
                "sketch.addPattern count {value}: expected a positive 32-bit integer"
            ))
        })
}
fn direction(input: Option<Vec<f64>>, fallback: [f64; 2]) -> Result<[f64; 2], Error> {
    let values = input.unwrap_or_default();
    let vector = if values.len() == 2 {
        [values[0], values[1]]
    } else {
        fallback
    };
    let scale = vector[0].abs().max(vector[1].abs());
    if !scale.is_finite() || scale == 0.0 {
        return Err(Error(format!(
            "sketch.addPattern direction {vector:?}: expected a finite nonzero vector"
        )));
    }
    let scaled = vector.map(|value| value / scale);
    let length = scaled[0].hypot(scaled[1]);
    Ok(scaled.map(|value| value / length))
}
