// SPDX-License-Identifier: GPL-2.0-only
//! The text notes and the leader texts that the Format Text window makes and changes (#4434).

use super::PanelInput;
use crate::{
    model::{
        DrawingAnnotationDefinition as Annotation, DrawingDocument, DrawingLeaderTextDefinition,
        DrawingTextNoteDefinition, DrawingTextStyleRun, sync_runs_with_text,
    },
    slices::{
        spec_table_annotations::{LEADER_TEXT_SPEC, NOTE_SPEC},
        tool::DrawingInteractiveTool,
        wire::wire_err,
    },
};
use oblikovati_command_core::{InteractiveTool, PanelValue, ToolLaunchMode};
use oblikovati_foundation::{DomainError, FeatureId};
use std::collections::BTreeMap;

/// The fields of a note that have its text and the formatting of the text.
const TEXT_FIELDS: [&str; 2] = ["text", "runs"];

/// The panel of a note or of a leader text of the active sheet, with the values that it has now.
pub(in crate::slices) fn note_tool(
    doc: &DrawingDocument,
    name: &str,
) -> Result<Box<dyn InteractiveTool>, DomainError> {
    let annotations = &doc.sheets()[doc.active_sheet()].annotations;
    let index = annotations.iter().position(|own| own.name() == name);
    let missing = || wire_err("editText", format!("a text of the sheet, got {name:?}"));
    let index = index.ok_or_else(missing)?;
    let (spec, values) = match &annotations[index] {
        Annotation::TextNote(note) => (&NOTE_SPEC, note_values(note)?),
        Annotation::LeaderText(leader) => (&LEADER_TEXT_SPEC, leader_values(leader)?),
        _ => return Err(missing()),
    };
    let target_id = FeatureId::new(index as u64 + 1)?;
    let mode = ToolLaunchMode::Edit { target_id };
    let tool = DrawingInteractiveTool::new(spec, mode);
    Ok(Box::new(tool.with_values(
        values.into_iter().collect::<BTreeMap<_, _>>(),
    )))
}

fn note_values(note: &DrawingTextNoteDefinition) -> Result<Vec<(String, PanelValue)>, DomainError> {
    Ok(vec![
        ("text".into(), PanelValue::Text(note.text.clone())),
        ("runs".into(), runs_value(&note.runs)?),
        ("style".into(), PanelValue::Choice(note.style_name.clone())),
        (
            "height".into(),
            PanelValue::Choice(note.text_height_label.clone()),
        ),
        ("anchor".into(), points_value(&[note.position_mm])),
    ])
}

fn leader_values(
    leader: &DrawingLeaderTextDefinition,
) -> Result<Vec<(String, PanelValue)>, DomainError> {
    Ok(vec![
        ("text".into(), PanelValue::Text(leader.text.clone())),
        ("runs".into(), runs_value(&leader.runs)?),
        ("points".into(), points_value(&leader.points_mm)),
    ])
}

fn points_value(points: &[[f64; 2]]) -> PanelValue {
    let tags = points.iter().map(|[x, y]| format!("pt2:{x},{y}"));
    PanelValue::Selection(tags.collect())
}

/// The formatting of a text as the value of a field that the panel does not show.
pub(super) fn runs_value(runs: &[DrawingTextStyleRun]) -> Result<PanelValue, DomainError> {
    let encoded = serde_json::to_string(runs);
    let encoded = encoded.map_err(|cause| wire_err("textFormat", cause))?;
    Ok(PanelValue::Text(encoded))
}

/// The text of a panel and its pieces, or `None` when no window gave a text to the panel.
pub(super) fn formatted(
    input: &PanelInput,
    [text, runs]: [&str; 2],
) -> Result<Option<(String, Vec<DrawingTextStyleRun>)>, DomainError> {
    let Some(PanelValue::Text(text)) = input.picks.get(text) else {
        return Ok(None);
    };
    let decoded = decode_runs(input, runs)?;
    let runs = sync_runs_with_text(&decoded, text);
    let is_plain = |r: &DrawingTextStyleRun| !r.bold && !r.italic && !r.underline;
    let runs = if runs.iter().all(is_plain) {
        Vec::new()
    } else {
        runs
    };
    Ok(Some((text.clone(), runs)))
}

fn decode_runs(input: &PanelInput, runs: &str) -> Result<Vec<DrawingTextStyleRun>, DomainError> {
    let Some(PanelValue::Text(encoded)) = input.picks.get(runs) else {
        return Ok(Vec::new());
    };
    serde_json::from_str(encoded).map_err(|e| {
        wire_err(
            runs,
            format!("a list of pieces of text, got {encoded:?}: {e}"),
        )
    })
}

fn required_text(input: &PanelInput) -> Result<(String, Vec<DrawingTextStyleRun>), DomainError> {
    let given = formatted(input, TEXT_FIELDS)?;
    let given = given.filter(|(text, _)| !text.trim().is_empty());
    given.ok_or_else(|| wire_err("text", "a text that is not empty"))
}

/// The annotation that an open panel changes.
fn edited(doc: &DrawingDocument, target: FeatureId) -> Result<&Annotation, DomainError> {
    let annotations = &doc.sheets()[doc.active_sheet()].annotations;
    let index = target.raw() as usize - 1;
    let missing = || wire_err("editText", format!("text {target:?} on the sheet"));
    annotations.get(index).ok_or_else(missing)
}

/// The note that the open panel changes, or an empty one for a new note.
fn note_of(
    doc: &DrawingDocument,
    mode: ToolLaunchMode,
) -> Result<DrawingTextNoteDefinition, DomainError> {
    let ToolLaunchMode::Edit { target_id } = mode else {
        return Ok(DrawingTextNoteDefinition::new("", [0.0; 2], ""));
    };
    match edited(doc, target_id)? {
        Annotation::TextNote(note) => Ok((**note).clone()),
        other => Err(wire_err(
            "editText",
            format!("a note, got {:?}", other.name()),
        )),
    }
}

/// Two picks give the box of the text, and one pick gives its place.
fn place_note(note: &mut DrawingTextNoteDefinition, input: &PanelInput) -> Result<(), DomainError> {
    match input.points("anchor")?[..] {
        [a, b] => note.place_in_box(a, b),
        _ => note.position_mm = input.point("anchor")?,
    }
    Ok(())
}

pub(super) fn commit_note(
    doc: &mut DrawingDocument,
    input: &PanelInput,
    mode: ToolLaunchMode,
) -> Result<String, DomainError> {
    let mut note = note_of(doc, mode)?;
    (note.text, note.runs) = required_text(input)?;
    note.style_name = input.shown("style")?.to_owned();
    note.text_height_label = input.shown("height")?.trim().to_owned();
    place_note(&mut note, input)?;
    let refusal = |cause| wire_err("textNote", cause);
    let sheet = doc.active_sheet();
    if mode == ToolLaunchMode::Create {
        let name = doc.add_text_note(sheet, note).map_err(refusal)?;
        return Ok(format!("Added text {name}"));
    }
    let done = format!("Changed text {}", note.name);
    doc.update_text_note(sheet, note).map_err(refusal)?;
    Ok(done)
}

fn leader_of(
    doc: &DrawingDocument,
    mode: ToolLaunchMode,
) -> Result<DrawingLeaderTextDefinition, DomainError> {
    let ToolLaunchMode::Edit { target_id } = mode else {
        return Ok(DrawingLeaderTextDefinition::new("", None, Vec::new(), ""));
    };
    match edited(doc, target_id)? {
        Annotation::LeaderText(leader) => Ok((**leader).clone()),
        other => Err(wire_err(
            "editText",
            format!("a leader text, got {:?}", other.name()),
        )),
    }
}

pub(super) fn commit_leader(
    doc: &mut DrawingDocument,
    input: &PanelInput,
    mode: ToolLaunchMode,
) -> Result<String, DomainError> {
    let mut leader = leader_of(doc, mode)?;
    (leader.text, leader.runs) = required_text(input)?;
    leader.points_mm = input.points("points")?;
    let refusal = |cause| wire_err("leaderText", cause);
    let sheet = doc.active_sheet();
    if mode == ToolLaunchMode::Create {
        let name = doc.add_leader_text(sheet, leader).map_err(refusal)?;
        return Ok(format!("Added leader text {name}"));
    }
    let done = format!("Changed leader text {}", leader.name);
    doc.update_leader_text(sheet, leader).map_err(refusal)?;
    Ok(done)
}

/// Turn a note a quarter of a turn around its position.
pub(in crate::slices) fn turn_note(
    doc: &mut DrawingDocument,
    name: &str,
    clockwise: bool,
) -> Result<(), DomainError> {
    let sheet = doc.active_sheet();
    let notes = doc.text_notes_on_sheet(sheet);
    let note = notes.into_iter().find(|note| note.name == name).cloned();
    let mut note =
        note.ok_or_else(|| wire_err("turnText", format!("a note of the sheet, got {name:?}")))?;
    if clockwise {
        note.rotate_cw();
    } else {
        note.rotate_ccw();
    }
    doc.update_text_note(sheet, note)
        .map_err(|cause| wire_err("turnText", cause))
}

#[cfg(test)]
#[path = "notes_tests.rs"]
mod tests;
