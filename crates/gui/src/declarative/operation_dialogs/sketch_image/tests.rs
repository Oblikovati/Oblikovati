// SPDX-License-Identifier: GPL-2.0-only
//! The windows of the sketch images ask the host only for what the user pressed.

use super::{
    GuiImageProperties, GuiMissingImage, GuiSketchImageAction as Ask, GuiSketchImageWindow,
    SketchImageUi,
};
use crate::{GuiCommandState, GuiInputEvent, GuiShellAction};

const DISPLAY: [f32; 2] = [1200., 800.];

struct ImageFixture {
    context: crate::test_context::TestContext,
    windows: SketchImageUi,
    state: GuiCommandState,
}

impl ImageFixture {
    fn new(window: GuiSketchImageWindow) -> Self {
        let mut context = crate::test_context::create();
        context.set_ini_filename(None);
        context.fonts().build_rgba32_texture();
        context.io_mut().display_size = DISPLAY;
        let state = GuiCommandState {
            sketch_image_window: Some(window),
            ..Default::default()
        };
        let mut fixture = Self {
            context,
            windows: SketchImageUi::default(),
            state,
        };
        for _ in 0..3 {
            fixture.frame(&[]);
        }
        fixture
    }

    fn frame(&mut self, events: &[GuiInputEvent]) -> Vec<Ask> {
        self.context.io_mut().delta_time = 1. / 60.;
        for event in events {
            crate::input::apply_input(self.context.io_mut(), event, [1.; 2]);
        }
        let mut actions = Vec::new();
        let ui = self.context.frame();
        self.windows.draw(ui, &self.state, &mut actions);
        self.context.render();
        let asks = actions.into_iter().filter_map(|action| match action {
            GuiShellAction::SketchImage(ask) => Some(ask),
            _ => None,
        });
        asks.collect()
    }

    fn escape(&mut self) -> Vec<Ask> {
        let key = |pressed| GuiInputEvent::Key {
            key: crate::GuiKey::Escape,
            pressed,
        };
        let mut asked = self.frame(&[key(true)]);
        asked.extend(self.frame(&[key(false)]));
        asked
    }
}

#[test]
fn escape_in_the_chooser_cancels_the_file() {
    let mut fixture = ImageFixture::new(GuiSketchImageWindow::File);
    assert_eq!(fixture.escape(), [Ask::CancelFile]);
}

#[test]
fn escape_in_the_properties_only_closes_them() {
    let shown = GuiImageProperties {
        id: 4,
        name: "Image1".into(),
        use_mask: true,
        key: [240, 180, 40],
    };
    let mut fixture = ImageFixture::new(GuiSketchImageWindow::Properties(shown));
    assert_eq!(fixture.escape(), [Ask::CloseProperties]);
}

#[test]
fn escape_in_the_missing_file_window_skips_all_files() {
    let missing = GuiMissingImage {
        file: "/pictures/i.bmp".into(),
        document: "/parts/a.opd".into(),
    };
    let mut fixture = ImageFixture::new(GuiSketchImageWindow::Missing(missing));
    assert_eq!(fixture.escape(), [Ask::SkipAllLinks]);
}
