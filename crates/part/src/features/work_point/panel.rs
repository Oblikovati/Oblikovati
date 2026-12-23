// SPDX-License-Identifier: GPL-2.0-only
//! The panels of the work points as `workPoints.create` arguments.
use crate::features::panel_input::{PanelInput, PanelRequest};
use oblikovati_api::{
    types::{WORK_POINT_ON_POINT, WORK_POINT_POSITION},
    wire::METHOD_WORK_POINTS_CREATE,
};
use oblikovati_foundation::DomainError;
use serde_json::json;

pub(super) fn coordinates(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let at = [
        input.length_cm("x")?,
        input.length_cm("y")?,
        input.length_cm("z")?,
    ];
    let body = json!({ "kind": WORK_POINT_POSITION.0, "at": at });
    Ok(PanelRequest::call(METHOD_WORK_POINTS_CREATE, body))
}

pub(super) fn at_reference(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    input.single_pick("reference")?;
    let refs = input.point_links("reference")?;
    let body = json!({ "kind": WORK_POINT_ON_POINT.0, "refs": refs });
    Ok(PanelRequest::call(METHOD_WORK_POINTS_CREATE, body))
}
