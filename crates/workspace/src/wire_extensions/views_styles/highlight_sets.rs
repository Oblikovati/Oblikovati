// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for `model.highlightSets.*`.

use crate::host::{decode_wire_arguments as decode, encode_wire_reply as encode};
use oblikovati_api::{
    Error,
    types::Rgba,
    wire::{
        CreateHighlightSetArgs, HighlightSetInfo, HighlightSetItemsArgs, HighlightSetRefArgs,
        ListHighlightSetsResult, OKResult, SetHighlightSetColorArgs,
    },
};
use std::collections::{BTreeMap, BTreeSet};

struct HighlightSetRecord {
    color: String,
    items: BTreeSet<String>,
}

#[derive(Default)]
pub(crate) struct HighlightSetsState {
    sets: BTreeMap<String, HighlightSetRecord>,
}

fn validate_hex_color(raw: &str, method: &str) -> Result<String, Error> {
    let trimmed = raw.trim();
    let hex = trimmed.strip_prefix('#').unwrap_or(trimmed);
    if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(Error(format!(
            "{method}: color {raw:?}: expected #rrggbb hex string"
        )));
    }
    Ok(format!("#{}", hex.to_ascii_lowercase()))
}

/// The color of a checked `#rrggbb` text.
fn color_of(hex: &str) -> Rgba {
    let channel = |at: usize| {
        let digits = hex.get(at..at + 2).unwrap_or_default();
        f32::from(u8::from_str_radix(digits, 16).unwrap_or_default()) / 255.0
    };
    Rgba {
        r: channel(1),
        g: channel(3),
        b: channel(5),
        a: 1.0,
    }
}

fn highlight_info(name: &str, record: &HighlightSetRecord) -> HighlightSetInfo {
    HighlightSetInfo {
        name: name.to_string(),
        color: record.color.clone(),
        count: i64::try_from(record.items.len()).unwrap_or(i64::MAX),
    }
}

impl HighlightSetsState {
    pub(crate) fn create_highlight_set(
        &mut self,
        method: &str,
        request: &[u8],
    ) -> Result<Vec<u8>, Error> {
        let args: CreateHighlightSetArgs = decode(method, request)?;
        let name = self.validate_new_set_name(method, &args.name)?;
        let record = HighlightSetRecord {
            color: validate_hex_color(&args.color, method)?,
            items: BTreeSet::new(),
        };
        let info = highlight_info(&name, &record);
        self.sets.insert(name, record);
        encode(&info)
    }

    fn validate_new_set_name(&self, method: &str, raw: &str) -> Result<String, Error> {
        let name = raw.trim();
        if name.is_empty() {
            return Err(Error(format!("{method}: name must not be empty")));
        }
        if self.sets.contains_key(name) {
            return Err(Error(format!(
                "{method}: highlight set {name:?} already exists"
            )));
        }
        Ok(name.to_string())
    }

    pub(crate) fn add_highlight_items(
        &mut self,
        method: &str,
        request: &[u8],
    ) -> Result<Vec<u8>, Error> {
        let args: HighlightSetItemsArgs = decode(method, request)?;
        let record = self
            .sets
            .get_mut(&args.name)
            .ok_or_else(|| Error(format!("{method}: no highlight set {:?}", args.name)))?;
        for item in args.refs.unwrap_or_default() {
            let trimmed = item.trim();
            if !trimmed.is_empty() {
                record.items.insert(trimmed.to_string());
            }
        }
        encode(&highlight_info(&args.name, record))
    }

    pub(crate) fn set_highlight_set_color(
        &mut self,
        method: &str,
        request: &[u8],
    ) -> Result<Vec<u8>, Error> {
        let args: SetHighlightSetColorArgs = decode(method, request)?;
        let color = validate_hex_color(&args.color, method)?;
        let record = self
            .sets
            .get_mut(&args.name)
            .ok_or_else(|| Error(format!("{method}: no highlight set {:?}", args.name)))?;
        record.color = color;
        encode(&highlight_info(&args.name, record))
    }

    pub(crate) fn delete_highlight_set(
        &mut self,
        method: &str,
        request: &[u8],
    ) -> Result<Vec<u8>, Error> {
        let args: HighlightSetRefArgs = decode(method, request)?;
        if self.sets.remove(&args.name).is_none() {
            return Err(Error(format!("{method}: no highlight set {:?}", args.name)));
        }
        encode(&OKResult { ok: true })
    }

    /// The color and the items of each set, in the order of the names.
    pub(crate) fn drawn(&self) -> Vec<(Rgba, Vec<String>)> {
        let sets = self.sets.values();
        sets.map(|set| (color_of(&set.color), set.items.iter().cloned().collect()))
            .collect()
    }

    pub(crate) fn list_highlight_sets(&self) -> Result<Vec<u8>, Error> {
        let sets = self
            .sets
            .iter()
            .map(|(name, record)| highlight_info(name, record))
            .collect();
        encode(&ListHighlightSetsResult { sets: Some(sets) })
    }
}
