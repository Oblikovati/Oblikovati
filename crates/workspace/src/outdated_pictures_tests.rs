// SPDX-License-Identifier: GPL-2.0-only
//! The state of a linked image comes from the content of its file (#4405).

use super::PictureFileState::{self, Current, Missing, Outdated};
use crate::{MemoryDocumentFiles, Workspace, WorkspaceHost};
use oblikovati_api::client::Caller;
use oblikovati_foundation::{DocumentGuid, GuidSource, IdentityTransitionError};
use oblikovati_storage::{AtomicFiles, DocumentFiles, PackageFileReader};
use serde_json::{Value, json};
use std::{
    io,
    path::{Path, PathBuf},
};

const PATH: &str = "/pictures/side.bmp";

/// Files in the memory. It counts the reads, and it can refuse them.
#[derive(Default)]
struct WatchedPictureFiles {
    stored: MemoryDocumentFiles,
    reads: usize,
    refuses: bool,
}

impl PackageFileReader for WatchedPictureFiles {
    fn read(&mut self, path: &Path) -> io::Result<Vec<u8>> {
        self.reads += 1;
        if self.refuses {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        self.stored.read(path)
    }
}

impl AtomicFiles for WatchedPictureFiles {
    type Stage = <MemoryDocumentFiles as AtomicFiles>::Stage;
    fn stage(&mut self, destination: &Path) -> io::Result<Self::Stage> {
        self.stored.stage(destination)
    }
}

impl DocumentFiles for WatchedPictureFiles {
    fn save_path(&mut self, requested: &Path) -> io::Result<PathBuf> {
        self.stored.save_path(requested)
    }
    fn canonical_path(&mut self, requested: &Path) -> io::Result<PathBuf> {
        self.stored.canonical_path(requested)
    }
    fn keep_old_version(&mut self, file: &Path, count: usize) -> io::Result<()> {
        self.stored.keep_old_version(file, count)
    }
    fn files_in(&mut self, folder: &Path) -> io::Result<Vec<PathBuf>> {
        self.stored.files_in(folder)
    }
    fn make_folder(&mut self, folder: &Path) -> io::Result<()> {
        self.stored.make_folder(folder)
    }
    fn delete_file(&mut self, file: &Path) -> io::Result<()> {
        self.stored.delete_file(file)
    }
}

struct CanvasTestGuids;

impl GuidSource for CanvasTestGuids {
    fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
        let guid = "4f424c4b-5654-4000-8000-000000000001".parse();
        guid.map_err(|cause| IdentityTransitionError::Randomness(format!("{cause}")))
    }
}

type Files = Workspace<WatchedPictureFiles>;

fn call(ws: &mut Files, method: &str, args: Value) {
    let mut guids = CanvasTestGuids;
    let host = WorkspaceHost::new(ws, &mut guids, "0.170.0");
    let reply = host.call(method, args.to_string().as_bytes());
    reply.unwrap_or_else(|cause| panic!("{method}: {cause:?}"));
}

/// A bitmap of one pixel with a shade of blue.
fn pixel(blue: u8) -> Vec<u8> {
    let mut bytes = b"BM".to_vec();
    let header: [u32; 13] = [58, 0, 54, 40, 1, 1, 0x0018_0001, 0, 4, 100, 100, 0, 0];
    bytes.extend(header.iter().flat_map(|part| part.to_le_bytes()));
    bytes.extend([blue, 0, 0, 0]);
    bytes
}

/// An open sketch with one picture two times.
fn with_pictures(linked: bool) -> Files {
    let mut ws = Workspace::new(WatchedPictureFiles::default());
    ws.files_mut().stored.insert(PATH, pixel(10)).unwrap();
    let part = json!({"type": "part", "name": "Canvas"});
    call(&mut ws, "documents.create", part);
    call(&mut ws, "sketch.create", json!({"plane": "xy"}));
    call(&mut ws, "sketch.edit", json!({"sketchIndex": 0}));
    for x in [0.0, 5.0] {
        let placed = ws.insert_sketch_image(Path::new(PATH), linked, [x, 0.0]);
        placed.unwrap();
    }
    ws
}

fn states(ws: &mut Files) -> Vec<PictureFileState> {
    let states = ws.linked_picture_states().unwrap();
    states.into_iter().map(|(_, state)| state).collect()
}

#[test]
fn only_a_different_content_is_outdated() {
    let mut ws = with_pictures(true);
    assert_eq!(states(&mut ws), [Current; 2]);
    ws.files_mut().stored.insert(PATH, pixel(10)).unwrap();
    assert_eq!(states(&mut ws), [Current; 2], "the same content again");
    ws.files_mut().stored.insert(PATH, pixel(200)).unwrap();
    assert_eq!(states(&mut ws), [Outdated; 2]);
    assert!(Outdated.is_outdated() && !Outdated.is_missing());
    assert!(Missing.is_missing() && !Missing.is_outdated());
}

#[test]
fn a_file_that_is_away_or_refused_is_missing_and_not_outdated() {
    let mut ws = with_pictures(true);
    ws.files_mut().refuses = true;
    assert_eq!(states(&mut ws), [Missing; 2]);
    ws.files_mut().refuses = false;
    ws.files_mut().stored.remove(PATH);
    assert_eq!(states(&mut ws), [Missing; 2]);
}

#[test]
fn each_call_reads_a_file_one_time_and_only_for_a_linked_image() {
    let mut ws = with_pictures(true);
    ws.files_mut().reads = 0;
    states(&mut ws);
    assert_eq!(ws.files_mut().reads, 1);
    let mut kept = with_pictures(false);
    kept.files_mut().reads = 0;
    assert!(states(&mut kept).is_empty());
    assert_eq!(kept.files_mut().reads, 0);
}
