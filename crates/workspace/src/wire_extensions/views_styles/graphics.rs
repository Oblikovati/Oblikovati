// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for `clientGraphics.*` (groups, mappers, legends, scalar updates) and `fonts.list`.

use crate::host::{decode_wire_arguments as decode, encode_wire_reply as encode};
use oblikovati_api::{
    Error,
    types::{
        COLORMAP_CATEGORICAL, COLORMAP_CIVIDIS, COLORMAP_COOL_WARM, COLORMAP_PLASMA,
        COLORMAP_TURBO, COLORMAP_VIRIDIS, LEGEND_LOWER_RIGHT, LEGEND_UPPER_LEFT, LegendPlacement,
    },
    wire::{
        ClientGraphicsInfo, ColorMapperInfo, ColorMappersResult, DeleteClientGraphicsArgs,
        DeleteViewportLegendArgs, FontFace, GraphicsNode, ListClientGraphicsResult,
        ListFontsResult, ListViewportLegendsResult, OKResult, RegisterColorMapperArgs,
        SetClientGraphicsArgs, SetClientGraphicsResult, SetClientGraphicsVisibleArgs,
        SetViewportLegendArgs, UpdateClientGraphicsScalarsArgs, ViewportLegendSpec,
    },
};
use std::collections::BTreeMap;

/// Built-in perceptual colormaps guaranteed by the host (`Oblikovati.API` v0.168.0).
const BUILTIN_COLORMAPS: [&str; 6] = [
    COLORMAP_VIRIDIS,
    COLORMAP_CIVIDIS,
    COLORMAP_PLASMA,
    COLORMAP_COOL_WARM,
    COLORMAP_TURBO,
    COLORMAP_CATEGORICAL,
];

struct GraphicsGroup {
    lane: String,
    visible: bool,
    nodes: Vec<GraphicsNode>,
}

impl GraphicsGroup {
    fn node_count(&self) -> i64 {
        i64::try_from(self.nodes.len()).unwrap_or(i64::MAX)
    }

    fn primitive_count(&self) -> i64 {
        let count: usize = self
            .nodes
            .iter()
            .map(|n| n.primitives.as_ref().map_or(0, Vec::len))
            .sum();
        i64::try_from(count).unwrap_or(i64::MAX)
    }
}

#[derive(Default)]
pub(crate) struct ClientGraphicsState {
    groups: BTreeMap<String, GraphicsGroup>,
    mappers: BTreeMap<String, i64>,
    legends: Vec<ViewportLegendSpec>,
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
        let visible = args.visible.as_deref().copied().unwrap_or(true);
        let lane = if args.lane.trim().is_empty() {
            "document".to_string()
        } else {
            args.lane.trim().to_string()
        };
        let group = GraphicsGroup {
            lane,
            visible,
            nodes,
        };
        let node_count = group.node_count();
        let primitive_count = group.primitive_count();
        self.groups.insert(client_id.to_string(), group);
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
                node_count: g.node_count(),
                primitive_count: g.primitive_count(),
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

    pub(crate) fn set_legend(&mut self, method: &str, request: &[u8]) -> Result<Vec<u8>, Error> {
        let args: SetViewportLegendArgs = decode(method, request)?;
        let mut legend = args.legend;
        if legend.id.trim().is_empty() || legend.title.trim().is_empty() {
            return Err(Error(
                "clientGraphics.setLegend: id and title are required".into(),
            ));
        }
        if !legend.min.is_finite() || !legend.max.is_finite() || legend.min > legend.max {
            return Err(Error(format!(
                "clientGraphics.setLegend: expected finite min <= max, got min={} max={}",
                legend.min, legend.max
            )));
        }
        if !legend.placement.0.is_empty() && !is_valid_legend_placement(&legend.placement) {
            return Err(Error(format!(
                "clientGraphics.setLegend: unknown legend placement {:?}",
                legend.placement.0
            )));
        }
        if !legend.mapper_name.is_empty() && !self.is_known_mapper(&legend.mapper_name) {
            return Err(Error(format!(
                "clientGraphics.setLegend: unknown color mapper {:?}",
                legend.mapper_name
            )));
        }
        if legend.placement.0.is_empty() {
            legend.placement = LEGEND_LOWER_RIGHT;
        }
        if let Some(existing) = self.legends.iter_mut().find(|item| item.id == legend.id) {
            *existing = legend;
        } else {
            self.legends.push(legend);
        }
        encode(&OKResult { ok: true })
    }

    pub(crate) fn delete_legend(&mut self, method: &str, request: &[u8]) -> Result<Vec<u8>, Error> {
        let args: DeleteViewportLegendArgs = decode(method, request)?;
        let before = self.legends.len();
        self.legends.retain(|item| item.id != args.id);
        if self.legends.len() == before {
            return Err(Error(format!(
                "clientGraphics.deleteLegend: unknown legend {:?}",
                args.id
            )));
        }
        encode(&OKResult { ok: true })
    }

    pub(crate) fn list_legends(&self) -> Result<Vec<u8>, Error> {
        encode(&ListViewportLegendsResult {
            legends: Some(self.legends.clone()),
        })
    }

    pub(crate) fn update_scalars(
        &mut self,
        method: &str,
        request: &[u8],
    ) -> Result<Vec<u8>, Error> {
        let args: UpdateClientGraphicsScalarsArgs = decode(method, request)?;
        if !args.mapper_name.is_empty() && !self.is_known_mapper(&args.mapper_name) {
            return Err(Error(format!(
                "clientGraphics.updateScalars: unknown color mapper {:?}",
                args.mapper_name
            )));
        }
        let group = self.groups.get_mut(&args.client_id).ok_or_else(|| {
            Error(format!(
                "clientGraphics.updateScalars: no client graphics group {:?}",
                args.client_id
            ))
        })?;
        let node = if args.node_id.is_empty() {
            group.nodes.first_mut()
        } else {
            group.nodes.iter_mut().find(|n| n.id == args.node_id)
        }
        .ok_or_else(|| {
            Error(format!(
                "clientGraphics.updateScalars: node {:?} not found in group {:?}",
                args.node_id, args.client_id
            ))
        })?;
        let prim_idx = usize::try_from(args.primitive_index).map_err(|_| {
            Error(format!(
                "clientGraphics.updateScalars: negative primitiveIndex {}",
                args.primitive_index
            ))
        })?;
        let primitives = node.primitives.as_mut().ok_or_else(|| {
            Error(format!(
                "clientGraphics.updateScalars: node {:?} has no primitives",
                node.id
            ))
        })?;
        let prim_len = primitives.len();
        let primitive = primitives.get_mut(prim_idx).ok_or_else(|| {
            Error(format!(
                "clientGraphics.updateScalars: primitiveIndex {prim_idx} out of range (len {prim_len})"
            ))
        })?;
        primitive.scalars = args.scalars;
        if !args.mapper_name.is_empty() {
            primitive.mapper_name = args.mapper_name;
        }
        encode(&OKResult { ok: true })
    }

    fn is_known_mapper(&self, name: &str) -> bool {
        BUILTIN_COLORMAPS.contains(&name) || self.mappers.contains_key(name)
    }
}

fn is_valid_legend_placement(placement: &LegendPlacement) -> bool {
    *placement == LEGEND_LOWER_RIGHT || *placement == LEGEND_UPPER_LEFT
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
