// SPDX-License-Identifier: GPL-2.0-only
//! Part Precision Selection ("Select Other") session state and candidate formatting (#4364).

use crate::part_scene::pick_candidates::{PickCandidate, PickTarget};
use oblikovati_gui::GuiPartSelectOther;
use oblikovati_model::history::DocumentSnapshot;

/// A single labeled candidate in an active part Precision Selection ("Select Other") session.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct PartPickCandidate {
    pub label: String,
    pub target: PickTarget,
    pub line_parameter: f64,
}

/// Active Precision Selection ("Select Other") session for overlapping part viewport hits.
#[derive(Clone, Debug)]
pub(crate) struct PartSelectOtherSession {
    pub document: u64,
    pub toggle: bool,
    pub line: [[f64; 3]; 2],
    pub candidates: Vec<PartPickCandidate>,
    pub active_index: usize,
}

/// Resolved choice returned when the user picks an item from a Precision Selection session.
#[derive(Debug)]
pub(crate) struct ChosenPartPick {
    pub line: [[f64; 3]; 2],
    pub toggle: bool,
    pub candidate: PickCandidate,
}

/// Build a new Precision Selection session from ambiguous ray-pick candidates.
///
/// Example: called when `PickResolution::Ambiguous(hits)` is returned from a part viewport click.
pub(crate) fn open_session(
    document: u64,
    line: [[f64; 3]; 2],
    toggle: bool,
    hits: Vec<PickCandidate>,
    snapshot: Option<&DocumentSnapshot>,
) -> PartSelectOtherSession {
    let candidates = hits
        .into_iter()
        .enumerate()
        .map(|(index, hit)| PartPickCandidate {
            label: format_part_pick_label(index + 1, &hit.target, snapshot),
            target: hit.target,
            line_parameter: hit.line_parameter,
        })
        .collect();
    PartSelectOtherSession {
        document,
        toggle,
        line,
        candidates,
        active_index: 0,
    }
}

/// Project an optional session into the GUI model browser state for `document`.
///
/// Example: called while populating `GuiModelBrowser::part_select_other`.
pub(crate) fn gui_state(
    session: Option<&PartSelectOtherSession>,
    document: u64,
) -> Option<GuiPartSelectOther> {
    let session = session.filter(|s| s.document == document && !s.candidates.is_empty())?;
    Some(GuiPartSelectOther {
        candidates: session
            .candidates
            .iter()
            .map(|candidate| candidate.label.clone())
            .collect(),
        active_index: session
            .active_index
            .min(session.candidates.len().saturating_sub(1)),
    })
}

/// Consume the active session for `document` and resolve the chosen candidate at `index`.
///
/// Example: called when handling `GuiBrowserChoice::PartSelectOtherChoose(index)`.
pub(crate) fn choose_candidate(
    slot: &mut Option<PartSelectOtherSession>,
    document: u64,
    index: usize,
) -> Option<ChosenPartPick> {
    if !slot.as_ref().is_some_and(|s| s.document == document) {
        return None;
    }
    let session = slot.take()?;
    let chosen = session.candidates.get(index)?;
    Some(ChosenPartPick {
        line: session.line,
        toggle: session.toggle,
        candidate: PickCandidate {
            target: chosen.target.clone(),
            line_parameter: chosen.line_parameter,
        },
    })
}

/// Clear the active session if it belongs to `document`, returning whether one was cleared.
///
/// Example: called when handling `GuiBrowserChoice::PartSelectOtherDismiss`.
pub(crate) fn dismiss_session(slot: &mut Option<PartSelectOtherSession>, document: u64) -> bool {
    let matches = slot.as_ref().is_some_and(|s| s.document == document);
    if matches {
        *slot = None;
    }
    matches
}

/// Format a human-readable candidate label for a part pick target.
///
/// Example: `format_part_pick_label(1, &PickTarget::Face(id, key), None)` -> `"Face 1 (Feature 1)"`.
pub(crate) fn format_part_pick_label(
    ordinal: usize,
    target: &PickTarget,
    snapshot: Option<&DocumentSnapshot>,
) -> String {
    match target {
        PickTarget::Face(feature, _) => {
            format!("Face {ordinal} ({})", feature_label(*feature, snapshot))
        }
        PickTarget::Edge(feature, _) => {
            format!("Edge {ordinal} ({})", feature_label(*feature, snapshot))
        }
        PickTarget::Body(feature, _) => {
            format!("Solid {ordinal} ({})", feature_label(*feature, snapshot))
        }
        PickTarget::WorkPlane(feature) => {
            format!("Work Plane ({})", feature_label(*feature, snapshot))
        }
        PickTarget::Occurrence(_) => format!("Component {ordinal}"),
    }
}

fn feature_label(
    id: oblikovati_model::feature::FeatureId,
    snapshot: Option<&DocumentSnapshot>,
) -> String {
    snapshot
        .and_then(|snap| snap.work_geometry.get(id).ok())
        .map(|entry| entry.name().to_owned())
        .unwrap_or_else(|| format!("Feature {}", id.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use oblikovati_model::feature::FeatureId;

    fn sample_hits() -> Vec<PickCandidate> {
        vec![
            PickCandidate {
                target: PickTarget::Face(FeatureId(2), vec![1]),
                line_parameter: 3.0,
            },
            PickCandidate {
                target: PickTarget::Edge(FeatureId(4), vec![2]),
                line_parameter: 3.0,
            },
        ]
    }

    #[test]
    fn open_project_and_choose_candidate_round_trip() {
        let line = [[0.0, 0.0, 10.0], [0.0, 0.0, -1.0]];
        let mut slot = Some(open_session(7, line, true, sample_hits(), None));
        let gui = gui_state(slot.as_ref(), 7).expect("expected gui state for doc 7");
        assert_eq!(
            gui.candidates,
            vec!["Face 1 (Feature 2)", "Edge 2 (Feature 4)"]
        );
        assert_eq!(gui.active_index, 0);
        assert!(gui_state(slot.as_ref(), 99).is_none());

        assert!(choose_candidate(&mut slot, 99, 0).is_none());
        assert!(slot.is_some());

        let chosen = choose_candidate(&mut slot, 7, 1).expect("expected candidate 1");
        assert!(slot.is_none());
        assert_eq!(chosen.line, line);
        assert!(chosen.toggle);
        assert_eq!(
            chosen.candidate.target,
            PickTarget::Edge(FeatureId(4), vec![2])
        );
        assert_eq!(chosen.candidate.line_parameter, 3.0);
    }

    #[test]
    fn dismiss_session_clears_only_matching_document() {
        let line = [[0.0; 3]; 2];
        let mut slot = Some(open_session(3, line, false, sample_hits(), None));
        assert!(!dismiss_session(&mut slot, 4));
        assert!(slot.is_some());
        assert!(dismiss_session(&mut slot, 3));
        assert!(slot.is_none());
    }
}
