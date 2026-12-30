// SPDX-License-Identifier: GPL-2.0-only
//! Decomposed Cucumber `BddWorld` replacing the monolithic 50+ field `ApplicationWorld`.

pub use crate::world_state::{
    AssemblyBddState, DrawingBddState, PartBddState, ShellBddState, SketchBddState,
};
use crate::{
    driver::{AppProcess, LaunchMode, WireCaller},
    input::{InputChannelProvenance, InputProvenanceLedger},
};
use oblikovati_api::client::Client;
use std::{
    fmt,
    path::{Path, PathBuf},
};

/// Strictly black-box Cucumber world decomposed by bounded context.
#[derive(cucumber::World)]
#[world(init = Self::new)]
pub struct BddWorld {
    pub area: Option<crate::BddArea>,
    pub process: Option<AppProcess>,
    pub checkout_root: PathBuf,
    pub scratch_dir: Option<tempfile::TempDir>,
    pub provenance: InputProvenanceLedger,
    pub shell: ShellBddState,
    pub sketch: SketchBddState,
    pub part: PartBddState,
    pub assembly: AssemblyBddState,
    pub drawing: DrawingBddState,
    /// The permission to load this machine with a live application (#4429).
    pub machine_slot: Option<crate::machine_slots::MachineSlot>,
}

impl fmt::Debug for BddWorld {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BddWorld")
            .field("running", &self.process.is_some())
            .field("checkout_root", &self.checkout_root)
            .field("shell", &self.shell)
            .field("sketch", &self.sketch)
            .field("part", &self.part)
            .field("assembly", &self.assembly)
            .field("drawing", &self.drawing)
            .finish()
    }
}

impl BddWorld {
    /// Construct a fresh world with default live-window acceptance provenance.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_bdd_core::BddWorld;
    /// let _world = BddWorld::new();
    /// ```
    pub fn new() -> Self {
        let checkout_root = crate::snapshot::resolve_verified_root()
            .unwrap_or_else(|e| panic!("pinned MCAD-Scenarios snapshot: {e}"));
        let machine_slot = crate::machine_slots::acquire_from_env()
            .unwrap_or_else(|e| panic!("slot of this machine: {e}"));
        Self {
            area: crate::cucumber_runner::current_active_bdd_area(),
            process: None,
            checkout_root,
            scratch_dir: None,
            provenance: InputProvenanceLedger::from_env(),
            shell: ShellBddState::default(),
            sketch: SketchBddState::default(),
            part: PartBddState::default(),
            assembly: AssemblyBddState::default(),
            drawing: DrawingBddState::default(),
            machine_slot,
        }
    }

    /// Return whether the active scenario belongs to 3D Sketch (`BddArea::Sketch3d`).
    /// # Example
    /// ```no_run
    /// let _ = oblikovati_bdd_core::BddWorld::new().is_sketch3d();
    /// ```
    pub fn is_sketch3d(&self) -> bool {
        self.area == Some(crate::BddArea::Sketch3d) || self.sketch.active_sketch3d_id.is_some()
    }

    /// Require the next `launch_app` call to spawn an isolated `OBK_CONFIG_DIR` process and shut it
    /// down on teardown instead of returning it to the pool.
    /// # Example
    /// ```
    /// let mut world = oblikovati_bdd_core::BddWorld::new();
    /// world.require_fresh_profile();
    /// assert!(world.shell.isolated_profile);
    /// ```
    pub fn require_fresh_profile(&mut self) {
        self.shell.isolated_profile = true;
        self.shutdown_app();
    }

    /// Launch a fresh live native `oblikovati` process (or reuse a cleaned pooled live window).
    /// # Example
    /// ```no_run
    /// oblikovati_bdd_core::BddWorld::new().launch_app(&[]).unwrap();
    /// ```
    pub fn launch_app(&mut self, documents: &[PathBuf]) -> Result<(), String> {
        self.shutdown_app();
        let mode = LaunchMode::from_env();
        if documents.is_empty()
            && !self.shell.isolated_profile
            && let Some((proc, win)) = crate::process_pool::take_reusable(mode)
        {
            self.shell.os_window = win;
            self.process = Some(proc);
            return Ok(());
        }
        // A second window takes the keys: the focus goes to the first window with this title.
        crate::process_pool::discard_parked();
        let proc = AppProcess::spawn(mode, documents)?;
        self.attach_os_window(mode, &proc)?;
        self.process = Some(proc);
        Ok(())
    }

    pub fn attach_os_window(&mut self, mode: LaunchMode, proc: &AppProcess) -> Result<(), String> {
        #[cfg(target_os = "linux")]
        if mode == LaunchMode::LiveWindowTcp {
            self.shell.os_window = Some(proc.wait_for_os_window(150)?);
            self.shell.accessibility_bus_available =
                crate::input::NativeOsInput::probe_accessibility_bus();
        }
        #[cfg(not(target_os = "linux"))]
        if mode == LaunchMode::LiveWindowTcp {
            self.shell.os_window = Some(crate::world_widgets::probe_non_linux_window(proc, 150)?);
            self.shell.accessibility_bus_available = crate::a11y::probe_accessibility_bus();
        }
        Ok(())
    }

    /// Resolve a pinned fixture path inside the verified `MCAD-Scenarios` checkout.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_bdd_core::BddWorld;
    /// let world = BddWorld::new();
    /// let _path = world.pinned_fixture("fixtures/cad/cube.opd");
    /// ```
    pub fn pinned_fixture(&self, relative: &str) -> Result<PathBuf, String> {
        crate::snapshot::pinned_fixture_path(&self.checkout_root, relative)
    }

    /// Copy a pinned fixture (preserving sibling fixture subdir for multi-file assemblies) into a
    /// disposable per-scenario temporary directory.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_bdd_core::BddWorld;
    /// let mut world = BddWorld::new();
    /// let _copy = world.copy_pinned_fixture("fixtures/cad/cube.opd").unwrap();
    /// ```
    pub fn copy_pinned_fixture(&mut self, relative: &str) -> Result<PathBuf, String> {
        let source = self.pinned_fixture(relative)?;
        let fixtures_cad = self.checkout_root.join("fixtures").join("cad");
        let dir = self.ensure_scratch_dir()?;
        if source.is_dir() {
            let dest = join_normalized(dir, relative);
            ensure_copied_dir(&source, &dest)?;
            return Ok(std::fs::canonicalize(&dest).unwrap_or(dest));
        }
        if let Ok(rel) = source.strip_prefix(&fixtures_cad)
            && let Some(staged) = stage_cad_fixture_tree(&source, &fixtures_cad, dir, rel)?
        {
            return Ok(std::fs::canonicalize(&staged).unwrap_or(staged));
        }
        let dest = join_normalized(dir, relative);
        copy_single_fixture(&source, &dest)?;
        Ok(std::fs::canonicalize(&dest).unwrap_or(dest))
    }

    /// Obtain a typed [`oblikovati_api::client::Client`] bound to the live process.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_bdd_core::BddWorld;
    /// let world = BddWorld::new();
    /// let _client = world.client();
    /// ```
    pub fn client(&self) -> Result<Client<&WireCaller>, String> {
        self.app().map(AppProcess::client)
    }

    /// Borrow the active black-box [`AppProcess`].
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_bdd_core::BddWorld;
    /// let world = BddWorld::new();
    /// let _app = world.app();
    /// ```
    pub fn app(&self) -> Result<&AppProcess, String> {
        self.process
            .as_ref()
            .ok_or_else(|| "no active oblikovati process; start the application first".into())
    }

    /// Record an input action into the scenario provenance ledger.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_bdd_core::{BddWorld, InputChannelProvenance};
    /// let mut world = BddWorld::new();
    /// world.record_input("click", InputChannelProvenance::NativeOsX11XTest).unwrap();
    /// ```
    pub fn record_input(
        &mut self,
        action: impl Into<String>,
        provenance: InputChannelProvenance,
    ) -> Result<(), String> {
        self.provenance.record(action, provenance)
    }

    /// Click screen coordinate `[x, y]` via real native OS input.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_bdd_core::BddWorld;
    /// let mut world = BddWorld::new();
    /// let _ = world.click_at([100, 100]);
    /// ```
    pub fn click_at(&mut self, position: [i16; 2]) -> Result<(), String> {
        crate::input_platform::dispatch_pointer_action(
            &mut self.provenance,
            crate::input_platform::PointerAction::Click,
            position,
        )?;
        std::thread::sleep(std::time::Duration::from_millis(25));
        Ok(())
    }

    /// Move the pointer to screen coordinate `[x, y]` via real native OS input, with no click.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_bdd_core::BddWorld;
    /// let mut world = BddWorld::new();
    /// let _ = world.hover_at([100, 100]);
    /// ```
    pub fn hover_at(&mut self, position: [i16; 2]) -> Result<(), String> {
        crate::input_platform::dispatch_pointer_action(
            &mut self.provenance,
            crate::input_platform::PointerAction::Hover,
            position,
        )?;
        std::thread::sleep(std::time::Duration::from_millis(25));
        Ok(())
    }

    /// Double-click screen coordinate `[x, y]` via real native OS input.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_bdd_core::BddWorld;
    /// let mut world = BddWorld::new();
    /// let _ = world.double_click_at([100, 100]);
    /// ```
    pub fn double_click_at(&mut self, position: [i16; 2]) -> Result<(), String> {
        crate::input_platform::dispatch_pointer_action(
            &mut self.provenance,
            crate::input_platform::PointerAction::DoubleClick,
            position,
        )
    }

    /// Right-click screen coordinate `[x, y]` via real native OS input.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_bdd_core::BddWorld;
    /// let mut world = BddWorld::new();
    /// let _ = world.right_click_at([100, 100]);
    /// ```
    pub fn right_click_at(&mut self, position: [i16; 2]) -> Result<(), String> {
        crate::input_platform::dispatch_pointer_action(
            &mut self.provenance,
            crate::input_platform::PointerAction::RightClick,
            position,
        )?;
        std::thread::sleep(std::time::Duration::from_millis(25));
        Ok(())
    }

    /// Drag pointer from `from` to `to` across `steps` via real native OS input.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_bdd_core::BddWorld;
    /// let mut world = BddWorld::new();
    /// let _ = world.drag_between([100, 100], [160, 120], 4);
    /// ```
    pub fn drag_between(
        &mut self,
        from: [i16; 2],
        to: [i16; 2],
        steps: usize,
    ) -> Result<(), String> {
        crate::input_platform::dispatch_drag(&mut self.provenance, from, to, steps)
    }

    /// Tap a named key (`"Return"`, `"Escape"`, `"Tab"`, `"a"`, etc.) via real native OS input.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_bdd_core::BddWorld;
    /// let mut world = BddWorld::new();
    /// let _ = world.tap_key("Escape");
    /// ```
    pub fn tap_key(&mut self, key_name: &str) -> Result<(), String> {
        let sym = crate::input_actions::named_key_keysym(key_name)?;
        crate::input_platform::dispatch_key_combo(&mut self.provenance, &[], sym)?;
        std::thread::sleep(std::time::Duration::from_millis(25));
        Ok(())
    }

    /// Type printable ASCII text into the focused window via real native OS input.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_bdd_core::BddWorld;
    /// let mut world = BddWorld::new();
    /// let _ = world.type_text("10,10");
    /// ```
    pub fn type_text(&mut self, text: &str) -> Result<(), String> {
        crate::input_platform::dispatch_type_text(&mut self.provenance, text)
    }

    /// Return the live child process to the thread-local pool for reuse after closing documents.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_bdd_core::BddWorld;
    /// let mut world = BddWorld::new();
    /// world.recycle_app();
    /// ```
    pub fn recycle_app(&mut self) {
        if self.shell.isolated_profile {
            self.shell.isolated_profile = false;
            self.shutdown_app();
            return;
        }
        if let Some(proc) = self.process.take() {
            let win = self.shell.os_window.take();
            crate::process_pool::park_reusable(proc, win);
        }
    }

    /// Verify acceptance provenance and gracefully shut down the child process.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_bdd_core::BddWorld;
    /// let mut world = BddWorld::new();
    /// world.shutdown_app();
    /// ```
    pub fn shutdown_app(&mut self) {
        if let Some(mut proc) = self.process.take() {
            proc.shutdown();
        }
    }

    pub fn ensure_scratch_dir(&mut self) -> Result<&Path, String> {
        if self.scratch_dir.is_none() {
            let created =
                tempfile::tempdir().map_err(|e| format!("create scenario scratch dir: {e}"))?;
            self.scratch_dir = Some(created);
        }
        self.scratch_dir
            .as_ref()
            .map(tempfile::TempDir::path)
            .ok_or_else(|| "scenario scratch dir: expected initialized tempdir".to_owned())
    }
}

impl Default for BddWorld {
    fn default() -> Self {
        Self::new()
    }
}

fn copy_single_fixture(source: &Path, dest: &Path) -> Result<(), String> {
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("create dir {}: {e}", parent.display()))?;
    }
    std::fs::copy(source, dest).map_err(|e| {
        format!(
            "copy fixture {} -> {}: {e}",
            source.display(),
            dest.display()
        )
    })?;
    Ok(())
}

fn ensure_copied_dir(src: &Path, dst: &Path) -> Result<(), String> {
    if !dst.exists() {
        return copy_dir_recursive(src, dst);
    }
    // An earlier fixture can have staged a part of this folder; a changed file must stay.
    let entries = std::fs::read_dir(src).map_err(|e| format!("read dir {}: {e}", src.display()))?;
    for entry in entries {
        let entry = entry.map_err(|e| format!("dir entry {}: {e}", src.display()))?;
        let (from, to) = (entry.path(), dst.join(entry.file_name()));
        if from.is_dir() {
            ensure_copied_dir(&from, &to)?;
        } else if !to.exists() {
            copy_dir_entry(&from, &to)?;
        }
    }
    Ok(())
}

fn stage_cad_fixture_tree(
    source: &Path,
    fixtures_cad: &Path,
    scratch_dir: &Path,
    rel: &Path,
) -> Result<Option<PathBuf>, String> {
    let ext = source.extension().and_then(|e| e.to_str()).unwrap_or("");
    let cad_dst = scratch_dir.join("fixtures").join("cad");
    if matches!(ext, "oad" | "odd" | "opj") {
        // Assemblies, drawings, and projects under fixtures/cad may reference sibling subdirectories.
        ensure_copied_dir(fixtures_cad, &cad_dst)?;
        return Ok(Some(cad_dst.join(rel)));
    }
    let Some(first_dir) = first_subdir_component(rel) else {
        return Ok(None);
    };
    ensure_copied_dir(&fixtures_cad.join(first_dir), &cad_dst.join(first_dir))?;
    Ok(Some(cad_dst.join(rel)))
}

fn first_subdir_component(rel: &Path) -> Option<std::path::Component<'_>> {
    (rel.components().count() >= 2)
        .then(|| rel.components().next())
        .flatten()
}

pub fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<(), String> {
    std::fs::create_dir_all(dst).map_err(|e| format!("create dir {}: {e}", dst.display()))?;
    let entries = std::fs::read_dir(src).map_err(|e| format!("read dir {}: {e}", src.display()))?;
    for entry in entries {
        let entry = entry.map_err(|e| format!("dir entry {}: {e}", src.display()))?;
        copy_dir_entry(&entry.path(), &dst.join(entry.file_name()))?;
    }
    Ok(())
}

fn copy_dir_entry(src: &Path, target: &Path) -> Result<(), String> {
    if src.is_dir() {
        return copy_dir_recursive(src, target);
    }
    std::fs::copy(src, target)
        .map_err(|e| format!("copy {} -> {}: {e}", src.display(), target.display()))?;
    Ok(())
}

fn join_normalized(root: &Path, relative: &str) -> PathBuf {
    let mut out = root.to_path_buf();
    for segment in relative.split(['/', '\\']).filter(|s| !s.is_empty()) {
        out.push(segment);
    }
    out
}
