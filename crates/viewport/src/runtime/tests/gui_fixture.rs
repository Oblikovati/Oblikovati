// SPDX-License-Identifier: GPL-2.0-only
use crate::{GuiAtlas, GuiBatch, GuiFrame, GuiTextureKey, GuiTextureResources, GuiVertex};
use std::sync::Arc;

pub(super) fn atlas() -> GuiAtlas {
    GuiAtlas {
        extent: [1, 1],
        rgba: Arc::new(vec![[255; 4]]),
    }
}

pub(super) fn frame(extent: [u32; 2], color: [u8; 4], clip_rect: [f32; 4]) -> GuiFrame {
    let [width, height] = extent.map(|v| v as f32);
    let quad = [[0., 0.], [width, 0.], [width, height], [0., height]].map(|position| GuiVertex {
        position,
        uv: [0.5; 2],
        srgb: color,
    });
    GuiFrame {
        resources: GuiTextureResources::new(atlas(), []).unwrap(),
        extent,
        batches: vec![GuiBatch {
            texture: GuiTextureKey::FONT,
            vertices: quad.into(),
            indices: vec![0, 1, 2, 0, 2, 3],
            clip_rect,
        }],
    }
}
