// SPDX-License-Identifier: GPL-2.0-only
//! A limit for the live scenarios that run at the same time on this machine (#4429).
//!
//! Several worktrees run scenarios together, and too many of them make each one slow enough to
//! miss its time limits. A slot is a locked file in a folder that all worktrees share. The system
//! releases the lock when its process ends, thus a killed run keeps no slot.

use std::{
    fs::{File, OpenOptions, TryLockError},
    path::{Path, PathBuf},
    time::Duration,
};

/// The folder of the slots; `cargo xtask bdd run` sets it.
const FOLDER: &str = "OBK_BDD_SLOTS_DIR";
/// The number of slots.
const COUNT: &str = "OBK_BDD_SLOTS";
const POLL: Duration = Duration::from_millis(50);

/// One held slot. The drop of the file releases it.
#[derive(Debug)]
pub struct MachineSlot {
    _lock: File,
}

/// Wait for a slot of this machine. `None` when the caller set no limit, as in the gate.
pub(crate) fn acquire_from_env() -> Result<Option<MachineSlot>, String> {
    let Some(folder) = std::env::var_os(FOLDER).filter(|folder| !folder.is_empty()) else {
        return Ok(None);
    };
    let count = parse_count(&std::env::var(COUNT).unwrap_or_default())?;
    // A parked application draws frames all the time, thus it must not wait together with its job.
    acquire(
        &PathBuf::from(folder),
        count,
        crate::process_pool::discard_parked,
    )
    .map(Some)
}

/// `"16"` gives 16; zero slots would wait forever.
pub(crate) fn parse_count(raw: &str) -> Result<usize, String> {
    let count = raw.parse().ok().filter(|count| *count > 0);
    count.ok_or_else(|| format!("{COUNT}={raw:?}: expected a number of slots above 0"))
}

/// Wait for one of `count` slots. `before_wait` runs only when no slot is free at once.
///
/// Only the owner of the turn looks for a slot. Without the turn, a process that releases a slot
/// takes it again before a process that waits sees it.
pub(crate) fn acquire(
    folder: &Path,
    count: usize,
    before_wait: impl FnOnce(),
) -> Result<MachineSlot, String> {
    std::fs::create_dir_all(folder)
        .map_err(|cause| format!("slot folder {}: {cause}", folder.display()))?;
    let turn = lock_file(&folder.join("turn.lock"))?;
    let is_first = turn.try_lock().is_ok();
    if is_first && let Some(slot) = free_slot(folder, count)? {
        return Ok(slot);
    }
    before_wait();
    if !is_first {
        turn.lock()
            .map_err(|cause| format!("turn of {}: {cause}", folder.display()))?;
    }
    next_free_slot(folder, count)
}

fn next_free_slot(folder: &Path, count: usize) -> Result<MachineSlot, String> {
    loop {
        if let Some(slot) = free_slot(folder, count)? {
            return Ok(slot);
        }
        std::thread::sleep(POLL);
    }
}

/// The first slot that no process holds.
pub(crate) fn free_slot(folder: &Path, count: usize) -> Result<Option<MachineSlot>, String> {
    for index in 0..count {
        let path = folder.join(format!("slot-{index:02}.lock"));
        let lock = lock_file(&path)?;
        match lock.try_lock() {
            Ok(()) => return Ok(Some(MachineSlot { _lock: lock })),
            Err(TryLockError::WouldBlock) => {}
            Err(TryLockError::Error(cause)) => {
                return Err(format!("lock {}: {cause}", path.display()));
            }
        }
    }
    Ok(None)
}

fn lock_file(path: &Path) -> Result<File, String> {
    OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(path)
        .map_err(|cause| format!("open {}: {cause}", path.display()))
}
