// SPDX-License-Identifier: GPL-2.0-only
//! Headless coverage for closed-file File Properties panel and details pane.
use super::*;
use crate::application::file_system::NativeFolders;

#[test]
fn file_properties_panel_and_details_render_populated_inspections() {
    let mut ctx = crate::test_context::create();
    ctx.set_ini_filename(None);
    ctx.io_mut().display_size = [1024., 768.];
    ctx.fonts().build_rgba32_texture();

    let mut props = FileProperties::new(Rc::new(NativeFolders));
    let path = "/tmp/sample_part.opd";
    props.request(path);
    assert!(props.is_open());
    assert!(props.is_opening());

    let mut inspections = FileInspections::default();
    inspections.files.insert(
        path.into(),
        GuiInspectedFile {
            path: path.into(),
            design_views: vec!["Master".into(), "Default".into()],
            properties: vec![
                ("Title".into(), "Bracket".into()),
                ("Author".into(), "Engineer".into()),
                ("Part Number".into(), "BRK-001".into()),
                ("CustomKey".into(), "CustomVal".into()),
            ],
            picture: None,
        },
    );

    for _ in 0..2 {
        let ui = ctx.frame();
        props.panel(ui, &inspections);
        ui.window("Details Probe").build(|| {
            details_rows(ui, &props, path, inspections.of(path));
        });
        ctx.render();
    }
    let _ = file_type("/tmp/a.oad");
    let _ = file_type("/tmp/a.odd");
    let _ = file_type("/tmp/a.ord");
    let _ = file_type("/tmp/a.txt");
    props.close();
    assert!(!props.is_open());
}
