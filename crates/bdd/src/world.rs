// SPDX-License-Identifier: GPL-2.0-only
//! Decomposed per-context black-box `BddWorld` state structs, input provenance guard,
//! and bounded `pump_until` synchronization helper (T11 #4274).

use cucumber::World;
use std::path::PathBuf;

/// Explicit input-channel provenance recorded for every black-box BDD gesture.
/// Acceptance runs refuse `InputProvenance::Synthetic`!
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum InputProvenance {
    #[default]
    NativeOs,
    CliBlackBox,
    Synthetic,
}

impl InputProvenance {
    pub fn assert_acceptance_allowed(self) -> Result<(), String> {
        match self {
            Self::NativeOs | Self::CliBlackBox => Ok(()),
            Self::Synthetic => Err(
                "BDD acceptance refused: synthetic UI event injection is prohibited; use native OS input or public CLI/API boundaries".into(),
            ),
        }
    }
}

/// Focused state for Shell / Application chrome scenarios.
#[derive(Clone, Debug, Default)]
pub struct ShellBddState {
    pub provenance: InputProvenance,
    pub work_dir: Option<PathBuf>,
    pub cli_binary: Option<PathBuf>,
    pub desktop_binary: Option<PathBuf>,
    pub last_stdout: String,
    pub last_capture_png: Option<PathBuf>,
    pub frames_pumped: usize,
}

/// Focused state for 2D/3D Sketch scenarios.
#[derive(Clone, Debug, Default)]
pub struct SketchBddState {
    pub active_sketch_id: Option<u64>,
    pub entity_count: usize,
    pub solved_profile_count: usize,
}

/// Focused state for Part solid-model scenarios.
#[derive(Clone, Debug, Default)]
pub struct PartBddState {
    pub saved_document: Option<PathBuf>,
    pub feature_count: usize,
    pub body_count: usize,
}

/// Focused state for Assembly scenarios.
#[derive(Clone, Debug, Default)]
pub struct AssemblyBddState {
    pub occurrence_count: usize,
    pub express_mode: bool,
}

/// Focused state for Drawing scenarios.
#[derive(Clone, Debug, Default)]
pub struct DrawingBddState {
    pub sheet_count: usize,
    pub projected_visible_segments: usize,
}

/// Decomposed black-box Cucumber World (replacing the 50+ field `ApplicationWorld` god-struct).
#[derive(Debug, Default, World)]
pub struct BddWorld {
    pub shell: ShellBddState,
    pub sketch: SketchBddState,
    pub part: PartBddState,
    pub assembly: AssemblyBddState,
    pub drawing: DrawingBddState,
}

impl BddWorld {
    pub fn ensure_work_dir(&mut self) -> Result<PathBuf, String> {
        if let Some(dir) = &self.shell.work_dir {
            return Ok(dir.clone());
        }
        let dir = tempfile::tempdir()
            .map_err(|e| format!("tempdir: {e}"))?
            .keep();
        self.shell.work_dir = Some(dir.clone());
        Ok(dir)
    }

    pub fn resolve_binary(&self, name: &str) -> Result<PathBuf, String> {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let target_debug = exe
            .parent()
            .and_then(|p| p.parent())
            .ok_or_else(|| format!("cannot resolve target dir from {}", exe.display()))?;
        let candidate = target_debug.join(name);
        if candidate.exists() {
            return Ok(candidate);
        }
        Err(format!(
            "black-box binary `{name}` not found at {}; build it before running BDD",
            candidate.display()
        ))
    }
}

/// Bounded frame synchronization helper replacing blind `pump() x N` loops (T11 #4274).
pub fn pump_until<S, P>(max_frames: usize, mut step: S, mut predicate: P) -> Result<usize, String>
where
    S: FnMut(usize),
    P: FnMut() -> bool,
{
    for frame in 1..=max_frames.max(1) {
        step(frame);
        if predicate() {
            return Ok(frame);
        }
    }
    Err(format!(
        "pump_until timed out after {max_frames} frame(s) without satisfying predicate"
    ))
}
