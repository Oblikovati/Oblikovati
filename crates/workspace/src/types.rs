// SPDX-License-Identifier: GPL-2.0-only
//! Workspace value types, sessions, selection engine, camera state, and typed `DomainEvent`s.

use oblikovati_assembly::AssemblyDocument;
use oblikovati_drawing::DrawingDocument;
use oblikovati_foundation::{
    Document, DocumentId, DocumentKind, DomainError, EditHistory, ReferenceKey, Vec3,
};
use oblikovati_part::PartDocument;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Active design project search paths, libraries, and templates.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DesignProject {
    pub name: String,
    pub workspace_root: PathBuf,
    pub library_paths: Vec<PathBuf>,
    pub template_paths: Vec<PathBuf>,
}

impl Default for DesignProject {
    fn default() -> Self {
        Self {
            name: "Default".into(),
            workspace_root: PathBuf::from("."),
            library_paths: Vec::new(),
            template_paths: Vec::new(),
        }
    }
}

/// User-level workspace preferences (theme, UI scale, default length unit, autosave).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct UserPreferences {
    pub active_theme: String,
    pub ui_scale: f32,
    pub default_unit: String,
    pub auto_save_secs: u64,
}

impl Default for UserPreferences {
    fn default() -> Self {
        Self {
            active_theme: "Dark".into(),
            ui_scale: 1.0,
            default_unit: "mm".into(),
            auto_save_secs: 300,
        }
    }
}

/// Headless camera state shared between CLI scripts, add-ins, and viewport hosts.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct CameraState {
    pub eye_cm: Vec3,
    pub target_cm: Vec3,
    pub up: Vec3,
    pub fov_deg: f64,
}

impl Default for CameraState {
    fn default() -> Self {
        Self {
            eye_cm: Vec3::new(10.0, 10.0, 10.0),
            target_cm: Vec3::ZERO,
            up: Vec3::new(0.0, 0.0, 1.0),
            fov_deg: 35.0,
        }
    }
}

/// Ambient and tool-filtered selection engine.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SelectionEngine {
    selected: Vec<ReferenceKey>,
    filter_kind: Option<String>,
}

impl SelectionEngine {
    pub fn set_filter(&mut self, kind: Option<String>) {
        self.filter_kind = kind;
    }

    pub fn select(&mut self, key: ReferenceKey) -> bool {
        if !self.selected.contains(&key) {
            self.selected.push(key);
            return true;
        }
        false
    }

    pub fn clear(&mut self) {
        self.selected.clear();
    }

    pub fn selected(&self) -> &[ReferenceKey] {
        &self.selected
    }

    pub fn filter_kind(&self) -> Option<&str> {
        self.filter_kind.as_deref()
    }
}

/// Typed domain events emitted by `Workspace` on document, selection, and command transitions.
#[derive(Clone, Debug, PartialEq)]
pub enum DomainEvent {
    DocumentOpened {
        id: DocumentId,
        kind: DocumentKind,
    },
    DocumentCommitted {
        id: DocumentId,
        kind: DocumentKind,
        generation: u64,
        label: String,
    },
    DocumentClosed {
        id: DocumentId,
    },
    SelectionChanged {
        count: usize,
    },
    CommandStarted {
        command_id: String,
    },
    CommandEnded {
        command_id: String,
    },
}

/// Session wrapper pairing an encapsulated Document Aggregate Root with transactional `EditHistory`.
#[derive(Clone, Debug)]
pub struct DocumentSession<D: Document + Clone> {
    pub document: D,
    pub history: EditHistory<D>,
    pub path: Option<PathBuf>,
    pub generation: u64,
}

impl<D: Document + Clone> DocumentSession<D> {
    pub fn new(document: D, path: Option<PathBuf>) -> Self {
        let history = EditHistory::new(document.clone()).with_max_depth(128);
        Self {
            document,
            history,
            path,
            generation: 0,
        }
    }

    pub fn commit(&mut self, label: impl Into<String>) -> Result<u64, DomainError> {
        let snapshot = self.document.clone();
        self.history.transact(label, |doc| {
            *doc = snapshot;
            Ok(())
        })?;
        self.generation = self.generation.saturating_add(1);
        Ok(self.generation)
    }

    pub fn undo(&mut self) -> Result<u64, DomainError> {
        self.history.undo()?;
        self.document = self.history.current().clone();
        self.generation = self.generation.saturating_add(1);
        Ok(self.generation)
    }

    pub fn redo(&mut self) -> Result<u64, DomainError> {
        self.history.redo()?;
        self.document = self.history.current().clone();
        self.generation = self.generation.saturating_add(1);
        Ok(self.generation)
    }
}

/// Open document variant held by `Workspace`.
#[derive(Clone, Debug)]
pub enum OpenDocument {
    Part(Box<DocumentSession<PartDocument>>),
    Assembly(Box<DocumentSession<AssemblyDocument>>),
    Drawing(Box<DocumentSession<DrawingDocument>>),
}

impl OpenDocument {
    pub fn kind(&self) -> DocumentKind {
        match self {
            Self::Part(_) => DocumentKind::Part,
            Self::Assembly(_) => DocumentKind::Assembly,
            Self::Drawing(_) => DocumentKind::Drawing,
        }
    }

    pub fn display_name(&self) -> &str {
        match self {
            Self::Part(s) => s.document.base().display_name(),
            Self::Assembly(s) => s.document.base().display_name(),
            Self::Drawing(s) => s.document.base().display_name(),
        }
    }

    pub fn generation(&self) -> u64 {
        match self {
            Self::Part(s) => s.generation,
            Self::Assembly(s) => s.generation,
            Self::Drawing(s) => s.generation,
        }
    }

    pub fn path(&self) -> Option<&Path> {
        match self {
            Self::Part(s) => s.path.as_deref(),
            Self::Assembly(s) => s.path.as_deref(),
            Self::Drawing(s) => s.path.as_deref(),
        }
    }
}
