// SPDX-License-Identifier: GPL-2.0-only
//! Cross-process disk cache for composed icon atlases and legacy role masks.
use super::{
    IconRoleMasks,
    catalog::{GLYPHS, IconGlyph},
    identity_paints, identity_sources,
};
use crate::GuiAtlas;
use std::{
    fs,
    path::{Path, PathBuf},
    sync::{
        Arc, OnceLock,
        atomic::{AtomicU64, Ordering},
    },
};

const MAGIC: &[u8; 8] = b"OBKICO01";
const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;
const MAX_DIMENSION: u32 = 4096;

pub(crate) struct CachedBank {
    pub images: Vec<GuiAtlas>,
    pub masks: Vec<(IconGlyph, u32, Arc<IconRoleMasks>)>,
}

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn default_dir() -> Option<PathBuf> {
    Some(std::env::temp_dir().join("oblikovati-icon-cache"))
}

#[cfg(target_arch = "wasm32")]
pub(super) fn default_dir() -> Option<PathBuf> {
    None
}

#[cfg(not(target_arch = "wasm32"))]
fn current_process_tag() -> u32 {
    std::process::id()
}

#[cfg(target_arch = "wasm32")]
fn current_process_tag() -> u32 {
    0
}

pub(super) fn load_from_optional_dir(dir: Option<&Path>, filename: &str) -> Option<CachedBank> {
    load_from_dir(dir?, filename)
}

pub(super) fn save_to_optional_dir(dir: Option<&Path>, filename: &str, bank: &CachedBank) {
    if let Some(dir) = dir {
        save_to_dir(dir, filename, bank);
    }
}

pub(super) fn cache_filename(
    edges: [u32; 2],
    colors: [[u32; 4]; 4],
    identity_mode: usize,
) -> String {
    let mut prep = FNV_OFFSET;
    for edge in edges {
        prep = fnv1a_update(prep, &edge.to_le_bytes());
    }
    for color in colors {
        for channel in color {
            prep = fnv1a_update(prep, &channel.to_le_bytes());
        }
    }
    prep = fnv1a_update(prep, &(identity_mode as u64).to_le_bytes());
    format!("{:016x}-{prep:016x}.bin", catalog_hash())
}

pub(super) fn load_from_dir(dir: &Path, filename: &str) -> Option<CachedBank> {
    let bytes = fs::read(dir.join(filename)).ok()?;
    decode(&bytes)
}

pub(super) fn save_to_dir(dir: &Path, filename: &str, bank: &CachedBank) {
    if fs::create_dir_all(dir).is_err() {
        return;
    }
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let seq = COUNTER.fetch_add(1, Ordering::Relaxed);
    let tmp = dir.join(format!(".tmp-{}-{seq}-{filename}", current_process_tag()));
    let target = dir.join(filename);
    let encoded = encode(bank);
    if fs::write(&tmp, &encoded).is_err() {
        let _ = fs::remove_file(&tmp);
        return;
    }
    if fs::rename(&tmp, &target).is_err() {
        // On Windows, rename fails if a parallel process already wrote the target file.
        let _ = fs::remove_file(&tmp);
    }
}

pub(crate) fn catalog_hash() -> u64 {
    static HASH: OnceLock<u64> = OnceLock::new();
    *HASH.get_or_init(compute_catalog_hash)
}

fn compute_catalog_hash() -> u64 {
    let mut hash = fnv1a_update(FNV_OFFSET, MAGIC);
    hash = fnv1a_update(hash, &(GLYPHS.len() as u64).to_le_bytes());
    for glyph in GLYPHS {
        hash = hash_glyph(hash, *glyph);
    }
    for (token, colors) in identity_paints::PAINTS {
        hash = fnv1a_update(hash, token.as_bytes());
        for color in colors {
            hash = fnv1a_update(hash, color.as_bytes());
        }
    }
    hash
}

fn hash_glyph(mut hash: u64, glyph: IconGlyph) -> u64 {
    hash = fnv1a_update(hash, glyph.name().as_bytes());
    hash = fnv1a_update(hash, &[0]);
    hash = fnv1a_update(hash, glyph.source());
    hash = fnv1a_update(hash, &[1]);
    for light in [false, true] {
        if let Some(svg) = identity_sources::source(glyph, light) {
            hash = fnv1a_update(hash, svg.as_bytes());
        }
        hash = fnv1a_update(hash, &[2]);
    }
    hash
}

fn fnv1a_update(mut hash: u64, bytes: &[u8]) -> u64 {
    for &byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(FNV_PRIME);
    }
    hash
}

pub(crate) fn encode(bank: &CachedBank) -> Vec<u8> {
    let mut out = Vec::with_capacity(2 * 1024 * 1024);
    out.extend_from_slice(MAGIC);
    encode_images(&mut out, &bank.images);
    encode_masks(&mut out, &bank.masks);
    let checksum = fnv1a_update(FNV_OFFSET, &out);
    out.extend_from_slice(&checksum.to_le_bytes());
    out
}

fn encode_images(out: &mut Vec<u8>, images: &[GuiAtlas]) {
    out.extend_from_slice(&(images.len() as u32).to_le_bytes());
    for atlas in images {
        out.extend_from_slice(&atlas.extent[0].to_le_bytes());
        out.extend_from_slice(&atlas.extent[1].to_le_bytes());
        for pixel in atlas.rgba.iter() {
            out.extend_from_slice(pixel);
        }
    }
}

fn encode_masks(out: &mut Vec<u8>, masks: &[(IconGlyph, u32, Arc<IconRoleMasks>)]) {
    out.extend_from_slice(&(masks.len() as u32).to_le_bytes());
    for (glyph, edge, mask) in masks {
        out.extend_from_slice(&(glyph.index() as u32).to_le_bytes());
        out.extend_from_slice(&edge.to_le_bytes());
        for plane in &mask.cover {
            out.extend_from_slice(plane);
        }
    }
}

pub(crate) fn decode(bytes: &[u8]) -> Option<CachedBank> {
    if bytes.len() < MAGIC.len() + 8 || &bytes[..MAGIC.len()] != MAGIC {
        return None;
    }
    let (payload, trailer) = bytes.split_at(bytes.len() - 8);
    if fnv1a_update(FNV_OFFSET, payload) != u64::from_le_bytes(trailer.try_into().ok()?) {
        return None;
    }
    let mut reader = SliceReader::new(&payload[MAGIC.len()..]);
    let images = decode_images(&mut reader)?;
    let masks = decode_masks(&mut reader)?;
    reader.is_empty().then_some(CachedBank { images, masks })
}

fn decode_images(reader: &mut SliceReader<'_>) -> Option<Vec<GuiAtlas>> {
    let count = reader.read_u32()? as usize;
    if count != GLYPHS.len() * 2 {
        return None;
    }
    (0..count).map(|_| decode_one_image(reader)).collect()
}

fn decode_one_image(reader: &mut SliceReader<'_>) -> Option<GuiAtlas> {
    let (width, height) = (reader.read_u32()?, reader.read_u32()?);
    if !(1..=MAX_DIMENSION).contains(&width) || !(1..=MAX_DIMENSION).contains(&height) {
        return None;
    }
    let pixels = (width as usize).checked_mul(height as usize)?;
    let raw = reader.read_bytes(pixels.checked_mul(4)?)?;
    Some(GuiAtlas {
        extent: [width, height],
        rgba: Arc::new(raw.as_chunks::<4>().0.to_vec()),
    })
}

fn decode_masks(reader: &mut SliceReader<'_>) -> Option<Vec<(IconGlyph, u32, Arc<IconRoleMasks>)>> {
    let mask_count = reader.read_u32()? as usize;
    let mut masks = Vec::with_capacity(mask_count);
    for _ in 0..mask_count {
        let glyph = *GLYPHS.get(reader.read_u32()? as usize)?;
        let edge = reader.read_u32()?;
        if !(1..=512).contains(&edge) {
            return None;
        }
        let plane_len = (edge as usize).checked_mul(edge as usize)?;
        let mut cover: [Vec<u8>; 4] = Default::default();
        for plane in &mut cover {
            *plane = reader.read_bytes(plane_len)?.to_vec();
        }
        masks.push((glyph, edge, Arc::new(IconRoleMasks { edge, cover })));
    }
    Some(masks)
}

struct SliceReader<'a> {
    rest: &'a [u8],
}

impl<'a> SliceReader<'a> {
    fn new(rest: &'a [u8]) -> Self {
        Self { rest }
    }

    fn read_u32(&mut self) -> Option<u32> {
        let raw = self.read_bytes(4)?;
        Some(u32::from_le_bytes(raw.try_into().ok()?))
    }

    fn read_bytes(&mut self, len: usize) -> Option<&'a [u8]> {
        let (head, tail) = self.rest.split_at_checked(len)?;
        self.rest = tail;
        Some(head)
    }

    fn is_empty(&self) -> bool {
        self.rest.is_empty()
    }
}
