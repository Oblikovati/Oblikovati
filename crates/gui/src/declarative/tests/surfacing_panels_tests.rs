// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for declarative Class-A Surfacing `PropertyPanelSpec` builders (#4248, #4249).

use super::*;
use oblikovati_command_core::ToolLaunchMode;
use oblikovati_foundation::FeatureId;

#[test]
fn all_surfacing_panel_kinds_round_trip_and_render_in_generic_panel() {
    assert!(SurfacingPanelKind::ALL.len() >= 12);
    let mut panel = GenericPropertyPanel::default();
    let mut ctx = crate::test_context::create();
    ctx.set_ini_filename(None);
    ctx.io_mut().display_size = [1024.0, 768.0];
    ctx.fonts().build_rgba32_texture();

    for &kind in SurfacingPanelKind::ALL {
        assert_eq!(
            SurfacingPanelKind::from_command_id(kind.command_id()),
            Some(kind)
        );
        assert!(!kind.title().is_empty());
        assert!(!kind.prompt().is_empty());
        let create_spec = kind.panel_spec(ToolLaunchMode::Create);
        assert_eq!(create_spec.command_id, kind.command_id());
        assert_eq!(create_spec.title, kind.title());
        assert!(!create_spec.sections.is_empty());

        let edit_spec = kind.panel_spec(ToolLaunchMode::Edit {
            target_id: FeatureId::new(7).expect("non-zero feature id"),
        });
        assert!(edit_spec.title.starts_with("Edit "));

        panel.open(create_spec);
        assert!(panel.is_open());
        let mut events = Vec::new();
        {
            let ui = ctx.frame();
            panel.draw(ui, None, &mut events);
        }
        let _ = ctx.render();
    }
    assert_eq!(
        SurfacingPanelKind::from_command_id("Surfacing.Unknown"),
        None
    );
}
