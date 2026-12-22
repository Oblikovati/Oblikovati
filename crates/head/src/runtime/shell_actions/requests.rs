// SPDX-License-Identifier: GPL-2.0-only
//! Actions that are exactly one API call on the active document.

use oblikovati_api::wire::*;
use oblikovati_gui::{GuiShellAction, GuiSketchLineStyle};
use serde::Serialize;

/// One API call: the method and its JSON body.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct WireRequest {
    pub(super) method: &'static str,
    pub(super) body: Vec<u8>,
}

impl WireRequest {
    pub(super) fn new(method: &'static str, args: &impl Serialize) -> Result<Self, String> {
        let body = serde_json::to_vec(args)
            .map_err(|cause| format!("{method}: expected arguments that JSON can hold: {cause}"))?;
        Ok(Self { method, body })
    }

    pub(super) fn without_arguments(method: &'static str) -> Self {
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
    Some(match action {
        GuiShellAction::LoadFullDocument(id) => WireRequest::new(
            METHOD_DOCUMENTS_LOAD_FULL,
            &LoadFullDocumentArgs { id: *id },
        ),
        GuiShellAction::UpdatePart => {
            WireRequest::new(METHOD_DOCUMENTS_UPDATE, &UpdateDocumentArgs::default())
        }
        GuiShellAction::JumpHistoryTo { document, position } => WireRequest::new(
            METHOD_TRANSACTION_JUMP_TO,
            &TransactionJumpToArgs {
                document: *document,
                position: *position,
            },
        ),
        GuiShellAction::SetDocumentProperty(args) => {
            WireRequest::new(METHOD_DOCUMENTS_SET_PROPERTY, args)
        }
        GuiShellAction::PlaceComponent { request, .. } => {
            WireRequest::new(METHOD_ASSEMBLY_PLACE, request)
        }
        _ => return None,
    })
}

fn sketch_request(action: &GuiShellAction) -> Option<Result<WireRequest, String>> {
    Some(match action {
        GuiShellAction::CreateSketchBlock(name) => WireRequest::new(
            METHOD_SKETCH_BLOCK_DEFINITION_CREATE,
            &CreateBlockDefinitionArgs {
                name: name.clone(),
                ..Default::default()
            },
        ),
        GuiShellAction::ExplodeSketchBlock {
            sketch, instance, ..
        } => WireRequest::new(
            METHOD_SKETCH_EXPLODE_BLOCK_INSTANCE,
            &ExplodeSketchBlockArgs {
                sketch_index: wire_index(sketch.0),
                instance_id: instance.0,
            },
        ),
        GuiShellAction::SetInferenceScope(view) => {
            WireRequest::new(METHOD_SKETCH_SET_INFERENCE_SCOPE, view)
        }
        GuiShellAction::SetSketchVisibility {
            sketch, visible, ..
        } => sketch_property(sketch.0, "visible", visible.to_string()),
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

/// The API sends the saved sketch identity as a signed number.
pub(super) fn wire_index(sketch: u64) -> i64 {
    i64::try_from(sketch).unwrap_or(i64::MAX)
}

pub(super) fn sketch_property(
    sketch: u64,
    property: &str,
    value: String,
) -> Result<WireRequest, String> {
    let args = SetSketchPropertyArgs {
        sketch_index: wire_index(sketch),
        property: property.into(),
        value,
    };
    WireRequest::new(METHOD_SKETCH_SET_PROPERTY, &args)
}

/// An unset part goes back to the default of the application. The API has no line type scale.
pub(super) fn line_style_requests(
    sketch: u64,
    style: &GuiSketchLineStyle,
) -> Result<Vec<WireRequest>, String> {
    if let Some(scale) = style.scale {
        return Err(format!(
            "sketch line type scale {scale}: expected no scale; it is not available in this version"
        ));
    }
    let color = style
        .color
        .map(|[r, g, b]| format!("#{r:02x}{g:02x}{b:02x}"));
    let weight = style.weight.map(|weight| weight.to_string());
    [
        ("color", color),
        ("lineType", style.line_type.clone()),
        ("lineWeight", weight),
    ]
    .into_iter()
    .map(|(property, value)| sketch_property(sketch, property, value.unwrap_or_default()))
    .collect()
}
