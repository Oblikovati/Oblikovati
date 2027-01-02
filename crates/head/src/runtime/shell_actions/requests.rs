// SPDX-License-Identifier: GPL-2.0-only
//! Actions that are exactly one API call on the active document.

use oblikovati_api::wire::*;
use oblikovati_gui::{GuiShellAction, GuiSketchLineStyle};
use serde::Serialize;
use serde_json::{Map, Value};

/// One API call: the method and its JSON body.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::runtime) struct WireRequest {
    pub(super) method: &'static str,
    pub(super) body: Vec<u8>,
}

impl WireRequest {
    pub(in crate::runtime) fn new(
        method: &'static str,
        args: &impl Serialize,
    ) -> Result<Self, String> {
        let body = serde_json::to_vec(args)
            .map_err(|cause| format!("{method}: expected arguments that JSON can hold: {cause}"))?;
        Ok(Self { method, body })
    }

    /// The same request with more arguments; an argument that it has gets the new value.
    pub(in crate::runtime) fn with(
        &self,
        extra: impl IntoIterator<Item = (&'static str, Value)>,
    ) -> Result<Self, String> {
        let body: Result<Map<String, Value>, _> = serde_json::from_slice(&self.body);
        let mut body =
            body.map_err(|cause| format!("{}: expected an object: {cause}", self.method))?;
        body.extend(extra.into_iter().map(|(name, value)| (name.into(), value)));
        Self::new(self.method, &body)
    }

    pub(in crate::runtime) fn without_arguments(method: &'static str) -> Self {
        let body = b"{}".to_vec();
        Self { method, body }
    }
}

/// The API call of `action`, or `None` when the action is not one call.
pub(super) fn wire_request(action: &GuiShellAction) -> Option<Result<WireRequest, String>> {
    document_request(action)
        .or_else(|| sketch_request(action))
        .or_else(|| settings_request(action))
}

fn document_request(action: &GuiShellAction) -> Option<Result<WireRequest, String>> {
    use GuiShellAction as A;
    Some(match action {
        A::LoadFullDocument(id) => WireRequest::new(
            METHOD_DOCUMENTS_LOAD_FULL,
            &LoadFullDocumentArgs { id: *id },
        ),
        A::UpdatePart => WireRequest::new(METHOD_DOCUMENTS_UPDATE, &UpdateDocumentArgs::default()),
        A::JumpHistoryTo { document, position } => jump_history_request(*document, *position),
        A::SetDocumentProperty(args) => WireRequest::new(METHOD_DOCUMENTS_SET_PROPERTY, args),
        _ => return None,
    })
}

fn jump_history_request(document: u64, position: i64) -> Result<WireRequest, String> {
    let args = TransactionJumpToArgs { document, position };
    WireRequest::new(METHOD_TRANSACTION_JUMP_TO, &args)
}

fn sketch_request(action: &GuiShellAction) -> Option<Result<WireRequest, String>> {
    Some(match action {
        GuiShellAction::SetInferenceScope(view) => {
            WireRequest::new(METHOD_SKETCH_SET_INFERENCE_SCOPE, view)
        }
        _ => return None,
    })
}

fn settings_request(action: &GuiShellAction) -> Option<Result<WireRequest, String>> {
    Some(match action {
        GuiShellAction::SetMarkingMenu(args) => WireRequest::new(METHOD_UI_SET_MARKING_MENU, args),
        GuiShellAction::SetColorScheme(args) => {
            WireRequest::new(METHOD_COLOR_SCHEMES_SET_ACTIVE, args)
        }
        GuiShellAction::SetDocumentSketchSettings {
            document, settings, ..
        } => WireRequest::new(
            METHOD_DOCUMENT_SET_SKETCH_SETTINGS,
            &SetSketchSettingsArgs {
                document: *document,
                settings: settings.clone(),
            },
        ),
        _ => return None,
    })
}

pub(super) fn sketch_property(
    sketch_index: i64,
    property: &str,
    value: String,
) -> Result<WireRequest, String> {
    let args = SetSketchPropertyArgs {
        sketch_index,
        property: property.into(),
        value,
    };
    WireRequest::new(METHOD_SKETCH_SET_PROPERTY, &args)
}

/// An unset part goes back to the default of the application. The API has no line type scale.
pub(super) fn line_style_requests(
    sketch_index: i64,
    style: &GuiSketchLineStyle,
) -> Result<Vec<WireRequest>, String> {
    if let Some(scale) = style.scale {
        return Err(format!(
            "sketch line type scale {scale}: expected no scale; it is not available in this version"
        ));
    }
    let color = style.color.map(format_hex_color);
    let weight = style.weight.map(|w| w.to_string());
    [
        ("color", color),
        ("lineType", style.line_type.clone()),
        ("lineWeight", weight),
    ]
    .into_iter()
    .map(|(property, value)| sketch_property(sketch_index, property, value.unwrap_or_default()))
    .collect()
}

fn format_hex_color([r, g, b]: [u8; 3]) -> String {
    format!("#{r:02x}{g:02x}{b:02x}")
}

#[cfg(test)]
#[path = "requests_tests.rs"]
mod tests;
