// SPDX-License-Identifier: GPL-2.0-only
//! `sketch.profiles` and `sketch.regionProperties`. They read the regions that the features use,
//! so a profile index has the same meaning in all methods (#4426).

use super::{
    decode_wire_arguments, encode_wire_reply, sketch::active_part,
    sketch_entity_input::resolve_sketch_id,
};
use crate::workspace_state::WorkspaceState;
use oblikovati_api::{Error, wire::*};

pub(super) const METHODS: &[&str] = &[METHOD_SKETCH_PROFILES, METHOD_SKETCH_REGION_PROPERTIES];

pub(super) fn try_dispatch(
    ws: &WorkspaceState,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    match method {
        METHOD_SKETCH_PROFILES => Some(list_profiles(ws, request)),
        METHOD_SKETCH_REGION_PROPERTIES => Some(region_properties(ws, request)),
        _ => None,
    }
}

fn list_profiles(ws: &WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SketchArgs = decode_wire_arguments(METHOD_SKETCH_PROFILES, request)?;
    let part = active_part(ws)?;
    let sketch = resolve_sketch_id(part, args.sketch_index);
    let profiles = sketch.and_then(|sketch| part.sketch_profiles(sketch));
    encode_wire_reply(&ListProfilesResult {
        profiles: Some(profiles.map_err(|cause| Error(cause.to_string()))?),
    })
}

fn region_properties(ws: &WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: RegionPropertiesArgs =
        decode_wire_arguments(METHOD_SKETCH_REGION_PROPERTIES, request)?;
    let part = active_part(ws)?;
    let measured = resolve_sketch_id(part, args.sketch_index).and_then(|sketch| {
        part.sketch_region_properties(sketch, args.profile_index, &args.accuracy)
    });
    encode_wire_reply(&measured.map_err(|cause| Error(cause.to_string()))?)
}
