// SPDX-License-Identifier: GPL-2.0-only
use super::{Viewport, ViewportScene, next_generation};
use crate::ViewportLook;

impl Viewport {
    /// Show the scene with other faces, edges, or lights; false when nothing changes;
    /// example: `viewport.set_look(Some(&scene), &look)?`.
    pub fn set_look(
        &mut self,
        scene: Option<&ViewportScene>,
        look: &ViewportLook,
    ) -> Result<bool, String> {
        self.live()?;
        if let Some(scene) = scene {
            scene.validate()?;
        }
        let next = next_generation(self.scene)?;
        let render = self.render.as_mut().expect("live view");
        if !render.set_look(scene, look)? {
            return Ok(false);
        }
        self.scene = next;
        self.completed = None;
        Ok(true)
    }
}
