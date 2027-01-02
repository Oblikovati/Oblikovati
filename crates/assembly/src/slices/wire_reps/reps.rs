// SPDX-License-Identifier: GPL-2.0-only
//! Handlers for `designReps.*` (7) and shared representation helpers (#4308).

use super::{
    RepsMutContext, RepsReadContext, decode, encode, err, reps_pos_lod, state::StoredDesignView,
};
use crate::assembly::AssemblyOccurrenceRecipe;
use oblikovati_api::{types::SectionPlane, wire::*};
use oblikovati_foundation::DomainError;
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn design_list(ctx: &RepsReadContext<'_>) -> Result<String, DomainError> {
    encode(&DesignViewsResult {
        representations: Some(ctx.state.design_views.iter().map(design_info).collect()),
    })
}

pub(super) fn apply_mut(
    ctx: &mut RepsMutContext<'_>,
    method: &str,
    request_json: &str,
) -> Result<String, DomainError> {
    match method {
        METHOD_DESIGN_REPS_CAPTURE => design_capture(ctx, decode(method, request_json)?),
        METHOD_DESIGN_REPS_ACTIVATE => design_activate(ctx, decode(method, request_json)?),
        METHOD_DESIGN_REPS_DELETE => design_delete(ctx, decode(method, request_json)?),
        METHOD_DESIGN_REPS_SET_VISIBILITY => {
            design_set_visibility(ctx, decode(method, request_json)?)
        }
        METHOD_DESIGN_REPS_SET_APPEARANCE => {
            design_set_appearance(ctx, decode(method, request_json)?)
        }
        METHOD_DESIGN_REPS_ADD_SECTION => design_add_section(ctx, decode(method, request_json)?),
        _ => reps_pos_lod::apply_mut(ctx, method, request_json),
    }
}

fn design_capture(
    ctx: &mut RepsMutContext<'_>,
    args: CaptureRepArgs,
) -> Result<String, DomainError> {
    let hidden = hidden_occurrence_names(ctx.occurrences);
    let rep = StoredDesignView {
        id: alloc_rep_id(&mut ctx.state.next_rep_id),
        name: rep_name(&args.name, "DesignView", ctx.state.design_views.len() + 1),
        active: false,
        hidden,
        appearance: BTreeMap::new(),
        sections: Vec::new(),
    };
    ctx.state.design_views.push(rep.clone());
    encode_design_view(&rep)
}

fn hidden_occurrence_names(
    occurrences: &[crate::assembly::AssemblyOccurrenceRecipe],
) -> BTreeSet<String> {
    occurrences
        .iter()
        .filter(|r| r.hidden)
        .map(|r| r.name.clone())
        .collect()
}

fn design_activate(ctx: &mut RepsMutContext<'_>, args: RepRef) -> Result<String, DomainError> {
    let hidden = find_design_hidden(ctx, args.id)?;
    ctx.occurrences
        .iter_mut()
        .for_each(|row| row.hidden = hidden.contains(&row.name));
    let mut out = None;
    for d in &mut ctx.state.design_views {
        d.active = d.id == args.id;
        if d.active {
            out = Some(d.clone());
        }
    }
    let activated =
        out.ok_or_else(|| err(format!("no design-view representation with id {}", args.id)))?;
    encode_design_view(&activated)
}

fn find_design_hidden(ctx: &RepsMutContext<'_>, id: u64) -> Result<BTreeSet<String>, DomainError> {
    ctx.state
        .design_views
        .iter()
        .find(|d| d.id == id)
        .map(|d| d.hidden.clone())
        .ok_or_else(|| {
            err(format!(
                "{METHOD_DESIGN_REPS_ACTIVATE}: no design-view representation with id {id}"
            ))
        })
}

fn design_delete(ctx: &mut RepsMutContext<'_>, args: RepRef) -> Result<String, DomainError> {
    ctx.state.design_views.retain(|d| d.id != args.id);
    encode(&DesignViewsResult {
        representations: Some(ctx.state.design_views.iter().map(design_info).collect()),
    })
}

fn design_set_visibility(
    ctx: &mut RepsMutContext<'_>,
    args: SetVisibilityArgs,
) -> Result<String, DomainError> {
    const M: &str = METHOD_DESIGN_REPS_SET_VISIBILITY;
    let occ_name = find_occ_name(ctx.occurrences, args.occurrence, M)?;
    let rep = edit_design_view(ctx, M, args.rep, |rep| {
        if args.visible {
            rep.hidden.remove(&occ_name);
        } else {
            rep.hidden.insert(occ_name);
        }
    })?;
    // The active view is what the user sees, thus a change to it shows at once.
    if rep.active {
        change_occurrence(ctx, args.occurrence, |row| row.hidden = !args.visible);
    }
    encode_design_view(&rep)
}

fn design_set_appearance(
    ctx: &mut RepsMutContext<'_>,
    args: SetAppearanceArgs,
) -> Result<String, DomainError> {
    let occ_name = find_occ_name(
        ctx.occurrences,
        args.occurrence,
        METHOD_DESIGN_REPS_SET_APPEARANCE,
    )?;
    let rep = edit_design_view(ctx, METHOD_DESIGN_REPS_SET_APPEARANCE, args.rep, |rep| {
        if args.appearance_id.is_empty() {
            rep.appearance.remove(&occ_name);
        } else {
            rep.appearance.insert(occ_name, args.appearance_id);
        }
    })?;
    encode_design_view(&rep)
}

fn design_add_section(
    ctx: &mut RepsMutContext<'_>,
    args: AddSectionArgs,
) -> Result<String, DomainError> {
    validate_section(&args.plane)?;
    let rep = edit_design_view(ctx, METHOD_DESIGN_REPS_ADD_SECTION, args.rep, |rep| {
        rep.sections.push(args.plane);
    })?;
    encode_design_view(&rep)
}

fn validate_section(plane: &SectionPlane) -> Result<(), DomainError> {
    let (o, n) = (&plane.origin, &plane.normal);
    let length = (n.x * n.x + n.y * n.y + n.z * n.z).sqrt();
    if [o.x, o.y, o.z].iter().all(|cell| cell.is_finite()) && length.is_normal() {
        return Ok(());
    }
    Err(err(format!(
        "{METHOD_DESIGN_REPS_ADD_SECTION} plane origin [{}, {}, {}] normal [{}, {}, {}]: expected a finite origin and a nonzero finite normal",
        o.x, o.y, o.z, n.x, n.y, n.z
    )))
}

fn edit_design_view(
    ctx: &mut RepsMutContext<'_>,
    method: &str,
    rep_id: u64,
    mutate: impl FnOnce(&mut StoredDesignView),
) -> Result<StoredDesignView, DomainError> {
    let rep = ctx
        .state
        .design_views
        .iter_mut()
        .find(|d| d.id == rep_id)
        .ok_or_else(|| {
            err(format!(
                "{method}: no design-view representation with id {rep_id}"
            ))
        })?;
    mutate(rep);
    Ok(rep.clone())
}

fn encode_design_view(rep: &StoredDesignView) -> Result<String, DomainError> {
    encode(&DesignViewResult {
        representation: design_info(rep),
    })
}

pub(super) fn change_occurrence(
    ctx: &mut RepsMutContext<'_>,
    occurrence: u64,
    change: impl FnMut(&mut AssemblyOccurrenceRecipe),
) {
    let mut rows = ctx.occurrences.iter_mut();
    rows.find(|row| row.session_id == occurrence)
        .into_iter()
        .for_each(change);
}

fn design_info(d: &StoredDesignView) -> DesignViewInfo {
    let section_planes = (!d.sections.is_empty()).then(|| d.sections.clone());
    DesignViewInfo {
        representation_info: RepresentationInfo {
            id: d.id,
            name: d.name.clone(),
            kind: "designView".into(),
            active: d.active,
        },
        hidden_count: d.hidden.len() as i64,
        appearance_count: d.appearance.len() as i64,
        section_planes,
        camera: None,
    }
}

pub(super) fn alloc_rep_id(next: &mut u64) -> u64 {
    let id = *next;
    *next = id.saturating_add(1);
    id
}

pub(super) fn rep_name(raw: &str, prefix: &str, ordinal: usize) -> String {
    if raw.trim().is_empty() {
        format!("{prefix}:{ordinal}")
    } else {
        raw.to_string()
    }
}

pub(super) fn find_occ_name(
    rows: &[AssemblyOccurrenceRecipe],
    occ_id: u64,
    method: &str,
) -> Result<String, DomainError> {
    rows.iter()
        .find(|r| r.session_id == occ_id)
        .map(|r| r.name.clone())
        .ok_or_else(|| {
            err(format!(
                "{method}: no occurrence with id {occ_id} in the assembly"
            ))
        })
}
