// SPDX-License-Identifier: GPL-2.0-only
//! Parallel cold icon rasterization and portable binary icon-bank persistence for browser hosts.
use crate::{
    GuiAtlas,
    icons::{
        GuiRibbonIcons, IconGlyph, IconPreparation, IconRoleMasks, IconSize, PreparationKey,
        catalog::GLYPHS,
        disk_cache::{CachedBank, catalog_hash, decode, encode},
        identity_sources, raster, rasterize_roles, shared_composed, shared_identity, shared_masks,
    },
};
use std::{
    collections::BTreeMap,
    sync::{
        Arc, Mutex, OnceLock,
        atomic::{AtomicUsize, Ordering},
    },
};

const PORTABLE_MAGIC: &[u8; 8] = b"OBKWBK01";
const PORTABLE_HEADER_LEN: usize = 96;

#[derive(Clone, Copy)]
enum RasterJob {
    Identity(IconGlyph, u32, usize),
    Mask(IconGlyph, u32),
}

enum RasterDone {
    Identity(IconGlyph, u32, usize, GuiAtlas),
    Mask(IconGlyph, u32, Arc<IconRoleMasks>),
}

type PendingBank = Option<(String, Vec<u8>)>;
type IdentityMap = BTreeMap<(IconGlyph, u32, usize), GuiAtlas>;
type MaskMap = BTreeMap<(IconGlyph, u32), Arc<IconRoleMasks>>;

fn pending_portable_bank() -> &'static Mutex<PendingBank> {
    static PENDING: OnceLock<Mutex<PendingBank>> = OnceLock::new();
    PENDING.get_or_init(|| Mutex::new(None))
}

pub(crate) fn prewarm_parallel(preparation: &IconPreparation) -> Result<(), String> {
    let jobs = collect_missing_jobs(preparation);
    if jobs.len() <= 1 {
        return Ok(());
    }
    let workers = oblikovati_viewport::web::active_parallel_participants().min(jobs.len());
    if workers <= 1 {
        return Ok(());
    }
    let outputs = run_raster_jobs(&jobs, workers)?;
    store_raster_outputs(outputs);
    Ok(())
}

fn collect_missing_jobs(preparation: &IconPreparation) -> Vec<RasterJob> {
    let ids = shared_identity()
        .lock()
        .unwrap_or_else(|poison| poison.into_inner());
    let masks = shared_masks()
        .lock()
        .unwrap_or_else(|poison| poison.into_inner());
    let unique_edges: &[u32] = if preparation.edges[0] == preparation.edges[1] {
        &preparation.edges[..1]
    } else {
        &preparation.edges
    };
    let mut jobs = Vec::with_capacity(GLYPHS.len() * unique_edges.len());
    for &glyph in GLYPHS {
        push_missing_glyph_jobs(
            &mut jobs,
            glyph,
            unique_edges,
            preparation.identity_mode,
            &ids,
            &masks,
        );
    }
    jobs
}

fn push_missing_glyph_jobs(
    jobs: &mut Vec<RasterJob>,
    glyph: IconGlyph,
    edges: &[u32],
    mode: usize,
    ids: &IdentityMap,
    masks: &MaskMap,
) {
    let is_identity = identity_sources::source(glyph, mode == 1).is_some();
    for &edge in edges {
        if is_identity && !ids.contains_key(&(glyph, edge, mode)) {
            jobs.push(RasterJob::Identity(glyph, edge, mode));
        } else if !is_identity && !masks.contains_key(&(glyph, edge)) {
            jobs.push(RasterJob::Mask(glyph, edge));
        }
    }
}

fn run_raster_jobs(jobs: &[RasterJob], workers: usize) -> Result<Vec<RasterDone>, String> {
    let cursor = AtomicUsize::new(0);
    let results: Mutex<Vec<Option<Result<RasterDone, String>>>> =
        Mutex::new((0..jobs.len()).map(|_| None).collect());
    oblikovati_viewport::web::run_parallel_scope(workers, |_| {
        drain_worker_jobs(jobs, &cursor, &results);
    })?;
    let slots = results
        .into_inner()
        .unwrap_or_else(|poison| poison.into_inner());
    slots
        .into_iter()
        .map(|slot| slot.unwrap_or_else(|| Err("icon parallel prewarm: missing job slot".into())))
        .collect()
}

fn drain_worker_jobs(
    jobs: &[RasterJob],
    cursor: &AtomicUsize,
    results: &Mutex<Vec<Option<Result<RasterDone, String>>>>,
) {
    loop {
        let idx = cursor.fetch_add(1, Ordering::Relaxed);
        let Some(&job) = jobs.get(idx) else {
            break;
        };
        let outcome = execute_raster_job(job);
        let mut guard = results.lock().unwrap_or_else(|poison| poison.into_inner());
        guard[idx] = Some(outcome);
    }
}

fn execute_raster_job(job: RasterJob) -> Result<RasterDone, String> {
    match job {
        RasterJob::Identity(glyph, edge, mode) => {
            let svg = identity_sources::source(glyph, mode == 1)
                .ok_or_else(|| format!("identity icon {:?}: missing SVG source", glyph.name()))?;
            let rendered = if glyph == IconGlyph::BrandWordmark {
                raster::rasterize_identity_at_size(svg, [edge * 216 / 40, edge], mode)
            } else {
                raster::rasterize_identity(svg, edge, mode)
            };
            let atlas = rendered.map_err(|e| format!("identity icon {:?}: {e}", glyph.name()))?;
            Ok(RasterDone::Identity(glyph, edge, mode, atlas))
        }
        RasterJob::Mask(glyph, edge) => {
            let mask = rasterize_roles(glyph.source(), edge)
                .map_err(|e| format!("icon {:?}: {e}", glyph.name()))?;
            Ok(RasterDone::Mask(glyph, edge, Arc::new(mask)))
        }
    }
}

fn store_raster_outputs(outputs: Vec<RasterDone>) {
    let mut ids = shared_identity()
        .lock()
        .unwrap_or_else(|poison| poison.into_inner());
    let mut masks = shared_masks()
        .lock()
        .unwrap_or_else(|poison| poison.into_inner());
    for item in outputs {
        match item {
            RasterDone::Identity(glyph, edge, mode, atlas) => {
                ids.entry((glyph, edge, mode)).or_insert(atlas);
            }
            RasterDone::Mask(glyph, edge, mask) => {
                masks.entry((glyph, edge)).or_insert(mask);
            }
        }
    }
}

pub(crate) fn record_portable_bank(key: PreparationKey, filename: &str, bank: &CachedBank) {
    let encoded = encode_portable_bank(key, bank);
    *pending_portable_bank()
        .lock()
        .unwrap_or_else(|poison| poison.into_inner()) = Some((filename.to_owned(), encoded));
}

pub(crate) fn encode_portable_bank(key: PreparationKey, bank: &CachedBank) -> Vec<u8> {
    let payload = encode(bank);
    let mut out = Vec::with_capacity(PORTABLE_HEADER_LEN + payload.len());
    out.extend_from_slice(PORTABLE_MAGIC);
    out.extend_from_slice(&catalog_hash().to_le_bytes());
    for edge in key.edges {
        out.extend_from_slice(&edge.to_le_bytes());
    }
    for channel in key.colors.into_iter().flatten() {
        out.extend_from_slice(&channel.to_le_bytes());
    }
    out.extend_from_slice(&(key.identity_mode as u64).to_le_bytes());
    out.extend_from_slice(&payload);
    out
}

/// Install a previously exported portable icon bank into process-shared memory if its catalog hash and checksum match.
/// Example: `let hit = install_portable_icon_bank(&bytes);`.
pub fn install_portable_icon_bank(bytes: &[u8]) -> bool {
    let Some((key, bank)) = decode_portable_bank(bytes) else {
        return false;
    };
    let Ok(ribbon) = GuiRibbonIcons::new() else {
        return false;
    };
    install_bank_into_shared(key, bank, &ribbon);
    true
}

/// Drain the most recently composed portable `(cache_key, bytes)` icon bank for host persistence.
/// Example: `if let Some((key, bytes)) = take_newly_composed_icon_bank() { let _ = (key, bytes); }`.
pub fn take_newly_composed_icon_bank() -> Option<(String, Vec<u8>)> {
    pending_portable_bank()
        .lock()
        .unwrap_or_else(|poison| poison.into_inner())
        .take()
}

fn decode_portable_bank(bytes: &[u8]) -> Option<(PreparationKey, CachedBank)> {
    if bytes.len() <= PORTABLE_HEADER_LEN || &bytes[..8] != PORTABLE_MAGIC {
        return None;
    }
    if read_u64_le(bytes, 8)? != catalog_hash() {
        return None;
    }
    let edges = [read_u32_le(bytes, 16)?, read_u32_le(bytes, 20)?];
    let colors = decode_key_colors(bytes)?;
    let identity_mode = usize::try_from(read_u64_le(bytes, 88)?).ok()?;
    let bank = decode(&bytes[PORTABLE_HEADER_LEN..])?;
    Some((
        PreparationKey {
            edges,
            colors,
            identity_mode,
        },
        bank,
    ))
}

fn decode_key_colors(bytes: &[u8]) -> Option<[[u32; 4]; 4]> {
    let mut colors = [[0u32; 4]; 4];
    for (idx, cell) in colors.iter_mut().flatten().enumerate() {
        *cell = read_u32_le(bytes, 24 + idx * 4)?;
    }
    Some(colors)
}

fn install_bank_into_shared(key: PreparationKey, bank: CachedBank, ribbon: &GuiRibbonIcons) {
    {
        let mut masks = shared_masks()
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        for (glyph, edge, mask) in bank.masks {
            masks.entry((glyph, edge)).or_insert(mask);
        }
    }
    let slots = GLYPHS
        .iter()
        .copied()
        .flat_map(|glyph| [IconSize::Small, IconSize::Large].map(|size| (glyph, size)));
    let images: Vec<_> = slots
        .zip(bank.images)
        .map(|((glyph, size), atlas)| (ribbon.key(glyph, size), atlas))
        .collect();
    shared_composed()
        .lock()
        .unwrap_or_else(|poison| poison.into_inner())
        .insert(key, Arc::new(images));
}

fn read_u32_le(bytes: &[u8], offset: usize) -> Option<u32> {
    let slice = bytes.get(offset..offset + 4)?;
    Some(u32::from_le_bytes(slice.try_into().ok()?))
}

fn read_u64_le(bytes: &[u8], offset: usize) -> Option<u64> {
    let slice = bytes.get(offset..offset + 8)?;
    Some(u64::from_le_bytes(slice.try_into().ok()?))
}
