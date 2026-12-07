// SPDX-License-Identifier: GPL-2.0-only
//! Decomposed Tier-3 black-box `BddWorld` separating per-context scenario state into focused
//! structs (`ShellBddState`, `SketchBddState`, `PartBddState`, `AssemblyBddState`,
//! `DrawingBddState`) with zero monolithic grab-bag fields and zero white-box crate types.

use crate::{
    driver::{AppProcess, LaunchMode},
    input::{InputChannelProvenance, InputProvenanceLedger},
};
use cucumber::World;
use oblikovati_api::client::Client;
use std::path::PathBuf;
use tempfile::TempDir;

/// Shell & application-level black-box scenario state.
#[derive(Debug, Default)]
pub struct ShellBddState {
    pub active_document_name: Option<String>,
    pub last_document_id: Option<u64>,
    pub last_part_document_id: Option<u64>,
    pub last_search_ids: Vec<String>,
    pub last_command_prompt: Option<String>,
    pub last_capture_path: Option<PathBuf>,
    pub last_capture_dimensions: Option<(u32, u32)>,
}

/// 2D & 3D Sketch black-box scenario state.
#[derive(Debug, Default)]
pub struct SketchBddState {
    pub active_sketch_index: Option<i64>,
    pub entity_count: usize,
    pub last_dof: Option<i64>,
    pub last_status: Option<String>,
}

/// Solid-model / Part black-box scenario state.
#[derive(Debug, Default)]
pub struct PartBddState {
    pub last_feature_id: Option<i64>,
    pub last_volume_cm3: Option<f64>,
    pub last_area_cm2: Option<f64>,
    pub last_face_count: Option<i64>,
    pub reference_key_count: usize,
}

/// Assembly black-box scenario state.
#[derive(Debug, Default)]
pub struct AssemblyBddState {
    pub saved_part_path: Option<PathBuf>,
    pub occurrence_names: Vec<String>,
}

/// Drawing black-box scenario state.
#[derive(Debug, Default)]
pub struct DrawingBddState {
    pub sheet_count: usize,
    pub active_sheet_name: Option<String>,
    pub view_count: usize,
    pub annotation_count: usize,
}

/// Top-level Cucumber [`World`] owning a spawned `oblikovati` process, input provenance ledger,
/// temporary workspace directory, and five focused bounded-context state structs.
#[derive(World)]
#[world(init = Self::new)]
pub struct BddWorld {
    process: Option<AppProcess>,
    temp_dir: Option<TempDir>,
    provenance: InputProvenanceLedger,
    pub shell: ShellBddState,
    pub sketch: SketchBddState,
    pub part: PartBddState,
    pub assembly: AssemblyBddState,
    pub drawing: DrawingBddState,
}

impl std::fmt::Debug for BddWorld {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BddWorld")
            .field("running", &self.process.is_some())
            .field("acceptance_mode", &self.provenance.acceptance_mode())
            .field("recorded_inputs", &self.provenance.entries().len())
            .field("shell", &self.shell)
            .field("sketch", &self.sketch)
            .field("part", &self.part)
            .field("assembly", &self.assembly)
            .field("drawing", &self.drawing)
            .finish()
    }
}

impl BddWorld {
    /// Create a fresh black-box [`BddWorld`] for a Cucumber scenario.
    pub fn new() -> Self {
        Self {
            process: None,
            temp_dir: None,
            provenance: InputProvenanceLedger::from_env(),
            shell: ShellBddState::default(),
            sketch: SketchBddState::default(),
            part: PartBddState::default(),
            assembly: AssemblyBddState::default(),
            drawing: DrawingBddState::default(),
        }
    }

    /// Spawn the real `oblikovati` executable using the configured [`LaunchMode`].
    pub fn launch(&mut self, mode: LaunchMode, documents: &[PathBuf]) -> Result<(), String> {
        self.process = Some(AppProcess::spawn(mode, documents)?);
        self.provenance
            .record("launch(oblikovati)", InputChannelProvenance::PublicWireApi)?;
        Ok(())
    }

    /// Ensure an `oblikovati` process is running, launching with [`LaunchMode::from_env`] if needed.
    pub fn ensure_launched(&mut self) -> Result<&AppProcess, String> {
        if self.process.is_none() {
            self.launch(LaunchMode::from_env(), &[])?;
        }
        self.process
            .as_ref()
            .ok_or_else(|| "oblikovati process not launched".to_owned())
    }

    /// Return the running [`AppProcess`] or fail with a clear diagnostic.
    pub fn app(&self) -> Result<&AppProcess, String> {
        self.process
            .as_ref()
            .ok_or_else(|| "oblikovati process is not running; add a Given launch step".to_owned())
    }

    /// Return a typed [`oblikovati_api::client::Client`] talking to the running `oblikovati` binary.
    pub fn client(&self) -> Result<Client<&crate::driver::WireCaller>, String> {
        Ok(self.app()?.client())
    }

    /// Record an input action into the scenario's provenance ledger (enforcing acceptance rules).
    pub fn record_input(
        &mut self,
        action: impl Into<String>,
        provenance: InputChannelProvenance,
    ) -> Result<(), String> {
        self.provenance.record(action, provenance)
    }

    /// Access the scenario's input provenance ledger.
    pub fn provenance(&self) -> &InputProvenanceLedger {
        &self.provenance
    }

    /// Allocate or return the scenario's isolated scratch directory for `.opd`/`.png` artifacts.
    pub fn scratch_dir(&mut self) -> Result<&std::path::Path, String> {
        if self.temp_dir.is_none() {
            let dir = TempDir::new().map_err(|e| format!("create BDD scenario temp dir: {e}"))?;
            self.temp_dir = Some(dir);
        }
        Ok(self.temp_dir.as_ref().expect("just initialized").path())
    }
}

impl Default for BddWorld {
    fn default() -> Self {
        Self::new()
    }
}
