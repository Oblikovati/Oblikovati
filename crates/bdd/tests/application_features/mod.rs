// SPDX-License-Identifier: GPL-2.0-only
//! Per-feature black-box `BddArea::Application` test targets for all 44 pinned `application` suites (#4307).

use oblikovati_bdd::{BddArea, run_area_feature_scenarios};

macro_rules! application_feature_test {
    ($fn_name:ident, $feature:literal) => {
        #[test]
        fn $fn_name() {
            run_area_feature_scenarios(BddArea::Application, $feature)
                .expect(concat!("application black-box BDD: ", $feature));
        }
    };
}

application_feature_test!(
    app_appearance_browser,
    "appearance-browser/appearance-browser.feature"
);
application_feature_test!(
    app_appearance_editor,
    "appearance-editor/appearance-editor.feature"
);
application_feature_test!(
    app_closing,
    "application-closing/application-closing.feature"
);
application_feature_test!(
    app_asset_browser_shared,
    "asset-browser-shared/asset-browser-shared.feature"
);
application_feature_test!(
    app_body_properties,
    "body-properties/body-properties.feature"
);
application_feature_test!(app_docking_system, "docking-system/docking-system.feature");
application_feature_test!(
    app_doc_creation_basic,
    "document-creation/document-creation-basic-native.feature"
);
application_feature_test!(
    app_doc_creation_cancel,
    "document-creation/document-creation-cancel.feature"
);
application_feature_test!(
    app_doc_creation_catalog,
    "document-creation/document-creation-catalog-basics.feature"
);
application_feature_test!(
    app_doc_creation_nav,
    "document-creation/document-creation-navigation-native.feature"
);
application_feature_test!(
    app_doc_creation_populated,
    "document-creation/document-creation-populated-layout.feature"
);
application_feature_test!(
    app_doc_creation_project,
    "document-creation/document-creation-project-dialog.feature"
);
application_feature_test!(
    app_doc_creation_template,
    "document-creation/document-creation-template-content.feature"
);
application_feature_test!(
    app_doc_creation_restart,
    "document-creation/document-creation-template-restart.feature"
);
application_feature_test!(
    app_doc_creation,
    "document-creation/document-creation.feature"
);
application_feature_test!(app_doc_opening, "document-opening/document-opening.feature");
application_feature_test!(app_doc_saving, "document-saving/document-saving.feature");
application_feature_test!(app_doc_tabs, "document-tabs/document-tabs.feature");
application_feature_test!(app_file_menu, "file-menu/file-menu.feature");
application_feature_test!(
    app_home_recent,
    "home-recent-documents/home-recent-documents.feature"
);
application_feature_test!(
    app_main_window_frame,
    "main-window-frame/main-window-frame.feature"
);
application_feature_test!(
    app_material_browser,
    "material-browser/material-browser.feature"
);
application_feature_test!(
    app_material_editor,
    "material-editor/material-editor.feature"
);
application_feature_test!(app_model_browser, "model-browser/model-browser.feature");
application_feature_test!(
    app_object_visibility,
    "object-visibility/object-visibility.feature"
);
application_feature_test!(app_project_dialog, "project-dialog/project-dialog.feature");
application_feature_test!(
    app_quick_access_toolbar,
    "quick-access-toolbar/quick-access-toolbar.feature"
);
application_feature_test!(
    app_ribbon_appearance,
    "ribbon-appearance/ribbon-appearance.feature"
);
application_feature_test!(
    app_ribbon_cmd_avail,
    "ribbon-command-availability/ribbon-command-availability.feature"
);
application_feature_test!(
    app_ribbon_customization,
    "ribbon-customization/ribbon-customization.feature"
);
application_feature_test!(app_ribbon_display, "ribbon-display/ribbon-display.feature");
application_feature_test!(app_ribbon_docking, "ribbon-docking/ribbon-docking.feature");
application_feature_test!(
    app_ribbon_kbd_nav,
    "ribbon-keyboard-navigation/ribbon-keyboard-navigation.feature"
);
application_feature_test!(
    app_ribbon_panel_exp,
    "ribbon-panel-expansion/ribbon-panel-expansion.feature"
);
application_feature_test!(
    app_ribbon_panel_vis,
    "ribbon-panel-visibility/ribbon-panel-visibility.feature"
);
application_feature_test!(app_section_view, "section-view/section-view.feature");
application_feature_test!(
    app_view_visibility,
    "view-visibility/view-visibility.feature"
);
application_feature_test!(
    app_viewport_selection,
    "viewport-entity-selection/viewport-entity-selection.feature"
);
application_feature_test!(
    app_viewport_wheel,
    "viewport-navigation-wheel/viewport-navigation-wheel.feature"
);
application_feature_test!(app_viewport_orbit, "viewport-orbit/viewport-orbit.feature");
application_feature_test!(
    app_viewport_orientation,
    "viewport-orientation/viewport-orientation.feature"
);
application_feature_test!(app_viewport_pan, "viewport-pan/viewport-pan.feature");
application_feature_test!(app_viewport_zoom, "viewport-zoom/viewport-zoom.feature");
application_feature_test!(
    app_workspace_layout,
    "workspace-layout/workspace-layout.feature"
);
