// SPDX-License-Identifier: GPL-2.0-only
//! The views of the document windows that share the document area (#4422).
//!
//! The live view of the native window shows only the window in front. Each other model is rendered
//! at the full size of the native window and cut to its tile. Thus the model has the same place
//! and size there when its window comes to the front.

use super::{DesktopRuntime, scene_upload};
use oblikovati_api::types::DisplayModeEnum;
use oblikovati_gui::{GuiAtlas, GuiFrameOutput, GuiWindowTile};
use oblikovati_viewport::{
    Viewport, ViewportBackground, ViewportCapture, ViewportLook, ViewportRuntime,
};
use oblikovati_workspace::{CameraState, DocumentFiles, WorkspaceDisplaySnapshot};
use std::{collections::BTreeMap, sync::Arc};

/// The tiles of the last frame, and what the GUI has for each window behind the front one.
#[derive(Default)]
pub(super) struct TiledWindows {
    tiles: Vec<GuiWindowTile>,
    pictures: BTreeMap<u64, PictureState>,
}

/// All that a picture depends on: an equal state needs no new picture.
#[derive(Clone, PartialEq)]
pub(super) struct PictureState {
    pub(super) camera: CameraState,
    mode: DisplayModeEnum,
    revision: Vec<(u64, u64)>,
    region: [u32; 4],
    extent: [u32; 2],
    background: Option<ViewportBackground>,
    look: ViewportLook,
}

impl TiledWindows {
    /// The documents in view, which include drawings that are not in front.
    pub(super) fn documents(&self) -> impl Iterator<Item = u64> + '_ {
        self.tiles.iter().map(|tile| tile.document)
    }

    fn regions(&self) -> BTreeMap<u64, [u32; 4]> {
        let tiles = self.tiles.iter();
        tiles.map(|tile| (tile.window, tile.region)).collect()
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Keep the tiles of this frame, and move each view with its window.
    pub(super) fn follow_window_tiles(&mut self, output: &GuiFrameOutput) {
        let whole = self.frame.navigation.document_area;
        let before = self.frame.tiled_windows.regions();
        self.frame
            .tiled_windows
            .tiles
            .clone_from(&output.window_tiles);
        let after = self.frame.tiled_windows.regions();
        if before == after {
            return;
        }
        // One window alone has the whole document area before or after its time as a tile.
        let place = |tiles: &BTreeMap<u64, [u32; 4]>, window: u64, alone: Option<[u32; 4]>| {
            let own = tiles.get(&window).copied();
            own.or(alone.filter(|_| tiles.is_empty()))
        };
        let windows: Vec<u64> = before.keys().chain(after.keys()).copied().collect();
        for window in windows
            .into_iter()
            .collect::<std::collections::BTreeSet<_>>()
        {
            let from = place(&before, window, whole);
            let to = place(&after, window, output.document_area);
            if let Some((from, to)) = from.zip(to) {
                self.move_window_view(window, from, to);
            }
        }
        self.sync_camera_from_workspace();
    }

    /// A window that closed in this frame has no view to move.
    fn move_window_view(&mut self, window: u64, from: [u32; 4], to: [u32; 4]) {
        let Ok((camera, _, _)) = self.workspace.window_view(window) else {
            return;
        };
        let moved = self.view_in_area(&camera, from, to);
        if let Err(cause) = self.workspace.set_window_camera(window, &moved) {
            self.status_message = cause.to_string();
        }
    }

    /// Render the windows behind the front one whose picture is not up to date.
    ///
    /// Example: `desktop.draw_window_tiles(&renderer)` after the frame of the GUI.
    pub(super) fn draw_window_tiles(&mut self, renderer: &ViewportRuntime) {
        let tiles = self.frame.tiled_windows.tiles.clone();
        let wanted: Vec<_> = tiles.iter().filter(|tile| tile.needs_picture).collect();
        let shown = &mut self.frame.tiled_windows.pictures;
        shown.retain(|window, _| wanted.iter().any(|tile| tile.window == *window));
        for tile in wanted {
            if let Err(cause) = self.draw_window_tile(renderer, tile) {
                self.status_message = format!("View of window {}: {cause}", tile.window);
            }
        }
    }

    fn draw_window_tile(
        &mut self,
        renderer: &ViewportRuntime,
        tile: &GuiWindowTile,
    ) -> Result<(), String> {
        let state = self.picture_state(tile)?;
        let pictures = &mut self.frame.tiled_windows.pictures;
        if pictures.get(&tile.window) == Some(&state) {
            return Ok(());
        }
        // Kept before the render: the user sees the cause of a failure one time.
        pictures.insert(tile.window, state.clone());
        let picture = self.render_window(renderer, tile.window, &state)?;
        self.shell.receive_window_picture(tile.window, picture);
        Ok(())
    }

    pub(super) fn picture_state(&mut self, tile: &GuiWindowTile) -> Result<PictureState, String> {
        let view = self.workspace.window_view(tile.window);
        let (camera, mode, revision) = view.map_err(|cause| cause.to_string())?;
        Ok(PictureState {
            camera,
            mode,
            revision,
            region: tile.region,
            extent: self.view_extent(),
            background: self.viewport_background(),
            look: self.look_for(mode),
        })
    }

    pub(super) fn render_window(
        &mut self,
        renderer: &ViewportRuntime,
        window: u64,
        state: &PictureState,
    ) -> Result<GuiAtlas, String> {
        let shown = self.workspace.window_display_snapshot(window);
        let shown = shown.map_err(|cause| cause.to_string())?;
        let mut view = renderer.open_offscreen(state.extent)?;
        let capture = self.capture_window(&mut view, &shown, state);
        view.close();
        cut_to_region(&capture?, state.region)
    }

    fn capture_window(
        &self,
        view: &mut Viewport,
        shown: &WorkspaceDisplaySnapshot,
        state: &PictureState,
    ) -> Result<ViewportCapture, String> {
        if let Some(background) = state.background {
            view.set_background(background)?;
        }
        view.set_look(None, &state.look)?;
        view.submit(&scene_upload::build_viewport_scene(shown))?;
        view.set_camera(scene_upload::build_viewport_camera(&state.camera))?;
        if self.workspace.object_visibility().sketches {
            view.set_sketch_overlay_source(super::sketch_overlay::strokes_of(shown))?;
        }
        view.redraw()
    }
}

/// Copy the rows of `[left, top, right, bottom]` out of the picture of the full window.
fn cut_to_region(capture: &ViewportCapture, region: [u32; 4]) -> Result<GuiAtlas, String> {
    let [left, top, right, bottom] = region.map(|edge| edge as usize);
    let [width, height] = capture.extent.map(|side| side as usize);
    if left >= right || top >= bottom || right > width || bottom > height {
        let extent = capture.extent;
        return Err(format!(
            "picture region {region:?}: expected a part of the picture {extent:?}"
        ));
    }
    let pixels = capture.rgba.as_chunks::<4>().0;
    let rows = pixels.chunks(width).take(bottom).skip(top);
    let rgba = rows.flat_map(|row| &row[left..right]).copied().collect();
    Ok(GuiAtlas {
        extent: [region[2] - region[0], region[3] - region[1]],
        rgba: Arc::new(rgba),
    })
}
