// SPDX-License-Identifier: GPL-2.0-only
//! Headless rendering coverage for drawing template sheet thumbnails.
use super::*;
use crate::application::document_creation::templates::{
    GuiProjectTemplate, GuiTemplateFolder, GuiTemplateKind, GuiTemplateUnits,
};
use crate::declarative::view_models::drawing::{
    GuiDrawingAnnotationDefinition, GuiDrawingBaseViewDefinition, GuiDrawingGeneralTableDefinition,
    GuiDrawingSheetRecipe,
};
use oblikovati_api::types::{
    BOTTOM_LEFT_TITLE_BLOCK, BOTTOM_RIGHT_TITLE_BLOCK, TOP_LEFT_TITLE_BLOCK, TOP_RIGHT_TITLE_BLOCK,
};
use std::sync::Arc;

#[test]
fn template_previews_render_builtin_and_project_sheets_for_every_title_block() {
    let mut ctx = crate::test_context::create();
    ctx.set_ini_filename(None);
    ctx.io_mut().display_size = [1024., 768.];
    ctx.fonts().build_rgba32_texture();

    for corner in [
        BOTTOM_RIGHT_TITLE_BLOCK,
        BOTTOM_LEFT_TITLE_BLOCK,
        TOP_LEFT_TITLE_BLOCK,
        TOP_RIGHT_TITLE_BLOCK,
    ] {
        let mut recipe = GuiDrawingSheetRecipe::a3_landscape("Sheet:1");
        recipe.border = true;
        recipe.title_block = "ISO".into();
        recipe.title_block_at = corner;
        recipe.views.push(
            GuiDrawingBaseViewDefinition::new("VIEW1", 1.0, [180.0, 140.0]).expect("base view"),
        );
        recipe
            .annotations
            .push(GuiDrawingAnnotationDefinition::GeneralTable(Box::new(
                GuiDrawingGeneralTableDefinition::empty("BOM", [320.0, 220.0], 2, 2),
            )));
        let preview = GuiTemplateSheet::from_recipe(&recipe).expect("valid preview");
        let project = GuiProjectTemplate {
            path: std::path::PathBuf::from("/tmp/a3.odd"),
            title: "ISO A3".into(),
            folder: GuiTemplateFolder::Units(GuiTemplateUnits::Metric),
            kind: GuiTemplateKind::Drawing,
            length_unit: "mm",
            size: 1024,
            material: None,
            sheet_preview: Some(Arc::new(preview)),
        };
        let mut selection = SheetChoice::Sheet;
        let ui = ctx.frame();
        ui.window("Template Previews").build(|| {
            show(ui, &TemplateChoice::Project(project), &mut selection);
            show(
                ui,
                &TemplateChoice::BuiltIn(super::super::templates::GuiDocumentTemplate {
                    kind: GuiTemplateKind::Drawing,
                    units: GuiTemplateUnits::Metric,
                }),
                &mut selection,
            );
        });
        ctx.render();
    }
}

#[test]
fn a_layout_asks_for_its_component_and_a_sheet_does_not() {
    let project = GuiProjectTemplate {
        path: "/tmp/layout.odd".into(),
        title: "Layout".into(),
        folder: GuiTemplateFolder::Root,
        kind: GuiTemplateKind::Drawing,
        length_unit: "in",
        size: 1024,
        material: None,
        sheet_preview: None,
    };
    let choice = TemplateChoice::Project(project.clone());
    assert_eq!(
        choice.create_action(SheetChoice::Layout),
        crate::GuiShellAction::ChooseLayoutComponent(project.clone())
    );
    assert_eq!(
        choice.create_action(SheetChoice::Sheet),
        crate::GuiShellAction::CreateProjectTemplate(project)
    );
}
