// SPDX-License-Identifier: GPL-2.0-only
//! The windows of an import ask the host only for what the user pressed (#4430).

use super::{
    GuiSketchImportAction as Ask, GuiSketchImportPage as Page, GuiSketchImportWindow,
    SketchImportUi,
};
use crate::{GuiCommandState, GuiInputEvent, GuiKey, GuiShellAction};

struct ImportFixture {
    context: crate::test_context::TestContext,
    windows: SketchImportUi,
    state: GuiCommandState,
}

impl ImportFixture {
    fn new(page: Page) -> Self {
        let mut context = crate::test_context::create();
        context.set_ini_filename(None);
        context.fonts().build_rgba32_texture();
        context.io_mut().display_size = [1200., 800.];
        let mut fixture = Self {
            context,
            windows: SketchImportUi::default(),
            state: GuiCommandState::default(),
        };
        fixture.show(page, None);
        fixture
    }

    fn show(&mut self, page: Page, refusal: Option<&str>) {
        let refusal = refusal.map(str::to_owned);
        self.state.sketch_import_window = Some(GuiSketchImportWindow { page, refusal });
        for _ in 0..3 {
            self.frame(&[]);
        }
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
            GuiShellAction::SketchImport(ask) => Some(ask),
            _ => None,
        });
        let asks: Vec<Ask> = asks.collect();
        // The host forgets the refusal before the next frame.
        if asks.contains(&Ask::CloseRefusal)
            && let Some(window) = &mut self.state.sketch_import_window
        {
            window.refusal = None;
        }
        asks
    }

    fn escape(&mut self) -> Vec<Ask> {
        let key = |pressed| GuiInputEvent::Key {
            key: GuiKey::Escape,
            pressed,
        };
        let mut asked = self.frame(&[key(true)]);
        asked.extend(self.frame(&[key(false)]));
        asked
    }
}

#[test]
fn escape_in_each_window_cancels_the_import() {
    for page in [
        Page::Points,
        Page::Drawing,
        Page::SpatialPoints,
        Page::SpatialDrawing,
        Page::DrawingOptions(Some("mm")),
    ] {
        let mut fixture = ImportFixture::new(page);
        assert_eq!(fixture.escape(), [Ask::Cancel], "{page:?}");
    }
}

#[test]
fn escape_in_the_message_keeps_the_window_of_the_file() {
    let mut fixture = ImportFixture::new(Page::Points);
    fixture.show(Page::Points, Some("row 2: expected two numbers"));
    assert_eq!(fixture.escape(), [Ask::CloseRefusal]);
    fixture.show(Page::Points, None);
    assert_eq!(fixture.escape(), [Ask::Cancel]);
}
