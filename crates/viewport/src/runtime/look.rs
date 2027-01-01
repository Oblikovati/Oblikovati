// SPDX-License-Identifier: GPL-2.0-only
use super::{Viewport, ViewportScene, next_generation};
use crate::ViewportLook;
use martensite_tkservice::graphic3d::{Graphic3dGraphicDriver, Graphic3dTypeOfLimit};

impl Viewport {
    /// The largest number of samples for each pixel that the graphics card has, or 0 without
    /// anti-alias; example: `viewport.most_samples()` is 8 on a usual card.
    pub fn most_samples(&self) -> i32 {
        let driver = &self._runtime.driver;
        driver.inquire_limit(Graphic3dTypeOfLimit::MaxMsaa)
    }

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
        if !self.live_mut()?.set_look(scene, look)? {
            return Ok(false);
        }
        self.scene = next;
        self.completed = None;
        Ok(true)
    }
}
