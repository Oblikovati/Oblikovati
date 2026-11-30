// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for `clientGraphics.*` and `fonts.list`.

use crate::{decode, encode};
use oblikovati_api::{
    Error,
    wire::{
        ClientGraphicsInfo, ColorMapperInfo, ColorMappersResult, DeleteClientGraphicsArgs,
        FontFace, ListClientGraphicsResult, ListFontsResult, OKResult, RegisterColorMapperArgs,
        SetClientGraphicsArgs, SetClientGraphicsResult, SetClientGraphicsVisibleArgs,
    },
};
use std::collections::BTreeMap;

struct GraphicsGroup {
    lane: String,
    visible: bool,
    node_count: i64,
    primitive_count: i64,
}

#[derive(Default)]
pub(crate) struct ClientGraphicsState {
    groups: BTreeMap<String, GraphicsGroup>,
    mappers: BTreeMap<String, i64>,
}

impl ClientGraphicsState {
    pub(crate) fn set(&mut self, method: &str, request: &[u8]) -> Result<Vec<u8>, Error> {
        let args: SetClientGraphicsArgs = decode(method, request)?;
        let client_id = args.client_id.trim();
        if client_id.is_empty() {
            return Err(Error(
                "clientGraphics.set: clientId must not be empty".into(),
            ));
        }
        let nodes = args.nodes.unwrap_or_default();
        let node_count = i64::try_from(nodes.len()).unwrap_or(i64::MAX);
        let primitive_count = nodes
            .iter()
            .map(|n| n.primitives.as_ref().map_or(0, Vec::len))
            .sum::<usize>();
        let primitive_count = i64::try_from(primitive_count).unwrap_or(i64::MAX);
        let visible = args.visible.as_deref().copied().unwrap_or(true);
        let lane = if args.lane.trim().is_empty() {
            "document".to_string()
        } else {
            args.lane.trim().to_string()
        };
        self.groups.insert(
            client_id.to_string(),
            GraphicsGroup {
                lane,
                visible,
                node_count,
                primitive_count,
            },
        );
        encode(&SetClientGraphicsResult {
            client_id: client_id.to_string(),
            node_count,
            primitive_count,
        })
    }

    pub(crate) fn list(&self) -> Result<Vec<u8>, Error> {
        let groups = self
            .groups
            .iter()
            .map(|(client_id, g)| ClientGraphicsInfo {
                client_id: client_id.clone(),
                lane: g.lane.clone(),
                visible: g.visible,
                node_count: g.node_count,
                primitive_count: g.primitive_count,
            })
            .collect();
        encode(&ListClientGraphicsResult {
            groups: Some(groups),
        })
    }

    pub(crate) fn delete(&mut self, method: &str, request: &[u8]) -> Result<Vec<u8>, Error> {
        let args: DeleteClientGraphicsArgs = decode(method, request)?;
        self.groups.remove(&args.client_id);
        encode(&OKResult { ok: true })
    }

    pub(crate) fn set_visible(&mut self, method: &str, request: &[u8]) -> Result<Vec<u8>, Error> {
        let args: SetClientGraphicsVisibleArgs = decode(method, request)?;
        let group = self.groups.get_mut(&args.client_id).ok_or_else(|| {
            Error(format!(
                "clientGraphics.setVisible: no client graphics group {:?}",
                args.client_id
            ))
        })?;
        group.visible = args.visible;
        encode(&OKResult { ok: true })
    }

    pub(crate) fn register_color_mapper(
        &mut self,
        method: &str,
        request: &[u8],
    ) -> Result<Vec<u8>, Error> {
        let args: RegisterColorMapperArgs = decode(method, request)?;
        let name = args.name.trim();
        if name.is_empty() {
            return Err(Error(
                "clientGraphics.registerColorMapper: name must not be empty".into(),
            ));
        }
        let values = args.mapper.values.unwrap_or_default();
        let colors = args.mapper.colors.unwrap_or_default();
        if values.len() < 2 {
            return Err(Error(
                "clientGraphics.registerColorMapper: mapper requires at least 2 stop values".into(),
            ));
        }
        if colors.len() != values.len() * 4 && colors.len() != values.len() * 3 {
            return Err(Error(format!(
                "clientGraphics.registerColorMapper: expected {} or {} color components for {} stops, got {}",
                values.len() * 3,
                values.len() * 4,
                values.len(),
                colors.len()
            )));
        }
        let stop_count = i64::try_from(values.len()).unwrap_or(i64::MAX);
        self.mappers.insert(name.to_string(), stop_count);
        encode(&OKResult { ok: true })
    }

    pub(crate) fn list_color_mappers(&self) -> Result<Vec<u8>, Error> {
        let mappers = self
            .mappers
            .iter()
            .map(|(name, stop_count)| ColorMapperInfo {
                name: name.clone(),
                stop_count: *stop_count,
            })
            .collect();
        encode(&ColorMappersResult {
            mappers: Some(mappers),
        })
    }
}

pub(crate) fn list_fonts() -> Result<Vec<u8>, Error> {
    let faces = ["Liberation Sans", "Liberation Serif", "Liberation Mono"]
        .into_iter()
        .map(|family| FontFace {
            family: family.to_string(),
            style: String::new(),
            source: "embedded".to_string(),
            path: String::new(),
        })
        .collect();
    encode(&ListFontsResult { faces: Some(faces) })
}
