// SPDX-License-Identifier: GPL-2.0-only
//! Public GUI action, request, pick, and preview types for Part Freeform Convert (#3918).
use crate::{GuiAuthoringContext, GuiCommandState};
use oblikovati_model::feature::{FeatureId, work_plane::WorkPlaneReference};

/// Subdivision spacing mode for each direction in Convert to Freeform.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiFreeformConvertSpacing {
    #[default]
    Uniform,
    Curvature,
}

impl GuiFreeformConvertSpacing {
    /// Display label for this spacing mode.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Uniform => "Uniform",
            Self::Curvature => "Curvature",
        }
    }

    /// All available spacing modes in UI order.
    pub const ALL: [Self; 2] = [Self::Uniform, Self::Curvature];
}

/// Live or committed Convert to Freeform request sent from the dialog to `DesktopOwner`.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiFreeformConvertRequest {
    pub document: u64,
    pub generation: u64,
    pub form_id: Option<FeatureId>,
    pub face: WorkPlaneReference,
    pub center_cm: [f64; 2],
    pub length_cm: f64,
    pub width_cm: f64,
    pub length_spacing: GuiFreeformConvertSpacing,
    pub width_spacing: GuiFreeformConvertSpacing,
    pub length_faces: u32,
    pub width_faces: u32,
    pub length_deviation_mm: f64,
    pub width_deviation_mm: f64,
}

/// Preview status published by `DesktopOwner` for the active Freeform Convert draft.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiFreeformConvertPreview {
    Ready,
    Incomplete,
    Failed(String),
}

/// Generation-scoped preview snapshot consumed by `FreeformConvertDialog`.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiFreeformConvertPreviewState {
    pub request: GuiFreeformConvertRequest,
    pub result: GuiFreeformConvertPreview,
}

/// Planar face pick delivered from `DesktopOwner` to `FreeformConvertDialog`.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiFreeformConvertPick {
    pub document: u64,
    pub generation: u64,
    pub sequence: u64,
    pub face: WorkPlaneReference,
    pub label: String,
    pub center_cm: [f64; 2],
    pub length_cm: f64,
    pub width_cm: f64,
}

/// Typed GUI actions for the Convert to Freeform command.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiFreeformConvertAction {
    Open,
    Preview(Box<GuiFreeformConvertRequest>),
    Commit(Box<GuiFreeformConvertRequest>),
    Clear,
}

impl GuiFreeformConvertAction {
    /// Whether this Convert to Freeform action is enabled in the current authoring context.
    pub(crate) fn enabled(&self, state: &GuiCommandState) -> bool {
        let ready = state.document.is_some()
            && !state.transaction_open
            && matches!(
                state.authoring,
                GuiAuthoringContext::Part | GuiAuthoringContext::Freeform
            )
            && state.certified_part_feature_available;
        match self {
            Self::Open => ready,
            Self::Clear => true,
            Self::Preview(req) => {
                ready
                    && state.document == Some(req.document)
                    && state.document_generation == Some(req.generation)
                    && req.length_cm.is_finite()
                    && req.length_cm > 0.0
                    && req.width_cm.is_finite()
                    && req.width_cm > 0.0
                    && req.length_faces >= 1
                    && req.width_faces >= 1
                    && req.length_deviation_mm.is_finite()
                    && req.length_deviation_mm > 0.0
                    && req.width_deviation_mm.is_finite()
                    && req.width_deviation_mm > 0.0
            }
            Self::Commit(req) => {
                ready
                    && state.document == Some(req.document)
                    && state.document_generation == Some(req.generation)
                    && state
                        .freeform_convert_preview
                        .as_ref()
                        .is_some_and(|preview| {
                            preview.request == **req
                                && matches!(preview.result, GuiFreeformConvertPreview::Ready)
                        })
            }
        }
    }
}

/// Parse a deviation string such as `"1,000 mm"`, `"1.0 mm"`, or `"0.5"` into millimeters.
pub(crate) fn parse_deviation_mm(text: &str) -> Option<f64> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return None;
    }
    let normalized = trimmed.replace(',', ".");
    let (num_str, factor) = if let Some(prefix) = normalized.strip_suffix("mm") {
        (prefix.trim(), 1.0)
    } else if let Some(prefix) = normalized.strip_suffix("cm") {
        (prefix.trim(), 10.0)
    } else {
        (normalized.as_str(), 1.0)
    };
    let value: f64 = num_str.parse().ok()?;
    (value.is_finite() && value > 0.0).then_some(value * factor)
}

#[cfg(test)]
mod tests {
    use super::*;
    use oblikovati_model::feature::work_plane::WorkPlaneOrigin;

    #[test]
    fn parse_deviation_mm_accepts_comma_and_dot_formats() {
        assert_eq!(parse_deviation_mm("1,000 mm"), Some(1.0));
        assert_eq!(parse_deviation_mm("1.5 mm"), Some(1.5));
        assert_eq!(parse_deviation_mm("0.25 cm"), Some(2.5));
        assert_eq!(parse_deviation_mm("0 mm"), None);
        assert_eq!(parse_deviation_mm("-1 mm"), None);
        assert_eq!(parse_deviation_mm(""), None);
    }

    #[test]
    fn convert_action_enablement_gates_commit_on_ready_preview() {
        let mut state = GuiCommandState {
            document: Some(1),
            document_generation: Some(2),
            authoring: GuiAuthoringContext::Part,
            certified_part_feature_available: true,
            ..GuiCommandState::default()
        };
        assert!(GuiFreeformConvertAction::Open.enabled(&state));
        let req = GuiFreeformConvertRequest {
            document: 1,
            generation: 2,
            form_id: None,
            face: WorkPlaneReference::Origin(WorkPlaneOrigin::XY),
            center_cm: [0.0, 0.0],
            length_cm: 4.0,
            width_cm: 2.5,
            length_spacing: GuiFreeformConvertSpacing::Uniform,
            width_spacing: GuiFreeformConvertSpacing::Uniform,
            length_faces: 4,
            width_faces: 4,
            length_deviation_mm: 1.0,
            width_deviation_mm: 1.0,
        };
        assert!(GuiFreeformConvertAction::Preview(Box::new(req.clone())).enabled(&state));
        assert!(!GuiFreeformConvertAction::Commit(Box::new(req.clone())).enabled(&state));
        state.freeform_convert_preview = Some(GuiFreeformConvertPreviewState {
            request: req.clone(),
            result: GuiFreeformConvertPreview::Ready,
        });
        assert!(GuiFreeformConvertAction::Commit(Box::new(req)).enabled(&state));
    }
}
