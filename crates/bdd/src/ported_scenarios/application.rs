// SPDX-License-Identifier: GPL-2.0-only
//! Ported pinned `MCAD-Scenarios` for the `application` area (#4307).

use crate::areas::PortedScenario;

pub const SCENARIOS: &[PortedScenario] = &[
    PortedScenario {
        feature_rel: "appearance-browser/appearance-browser.feature",
        scenario_name: "Show appearance assets as thumbnails",
    },
    PortedScenario {
        feature_rel: "appearance-editor/appearance-editor.feature",
        scenario_name: "Create a generic appearance",
    },
    PortedScenario {
        feature_rel: "application-closing/application-closing.feature",
        scenario_name: "Cancel closing the application when a document has unsaved changes",
    },
    PortedScenario {
        feature_rel: "asset-browser-shared/asset-browser-shared.feature",
        scenario_name: "Inspect the shared browser structure",
    },
    PortedScenario {
        feature_rel: "body-properties/body-properties.feature",
        scenario_name: "Update unavailable physical properties for a solid body",
    },
    PortedScenario {
        feature_rel: "docking-system/docking-system.feature",
        scenario_name: "Dock a floating panel to an edge with a visible target preview",
    },
    PortedScenario {
        feature_rel: "document-creation/document-creation-basic-native.feature",
        scenario_name: "Create a standard metric part",
    },
    PortedScenario {
        feature_rel: "document-creation/document-creation-cancel.feature",
        scenario_name: "Cancel the template chooser",
    },
    PortedScenario {
        feature_rel: "document-creation/document-creation-catalog-basics.feature",
        scenario_name: "Inspect metric and inch part templates",
    },
    PortedScenario {
        feature_rel: "document-creation/document-creation-navigation-native.feature",
        scenario_name: "Reverse the template name order in grouped Details view",
    },
    PortedScenario {
        feature_rel: "document-creation/document-creation-populated-layout.feature",
        scenario_name: "Cancel component selection for a drawing layout",
    },
    PortedScenario {
        feature_rel: "document-creation/document-creation-project-dialog.feature",
        scenario_name: "Inspect projects from the template chooser",
    },
    PortedScenario {
        feature_rel: "document-creation/document-creation-template-content.feature",
        scenario_name: "Preserve the selected part template's geometry in the new document",
    },
    PortedScenario {
        feature_rel: "document-creation/document-creation-template-restart.feature",
        scenario_name: "Retain the last selected template after an application restart",
    },
    PortedScenario {
        feature_rel: "document-creation/document-creation.feature",
        scenario_name: "Navigate to template group endpoints with Home and End",
    },
    PortedScenario {
        feature_rel: "document-opening/document-opening.feature",
        scenario_name: "Open a saved document from Home",
    },
    PortedScenario {
        feature_rel: "document-saving/document-saving.feature",
        scenario_name: "Open and cancel the first save",
    },
    PortedScenario {
        feature_rel: "document-tabs/document-tabs.feature",
        scenario_name: "Switch between open parts",
    },
    PortedScenario {
        feature_rel: "file-menu/file-menu.feature",
        scenario_name: "Open the file menu while a part is active",
    },
    PortedScenario {
        feature_rel: "home-recent-documents/home-recent-documents.feature",
        scenario_name: "Show Home navigation beside the recent document list",
    },
    PortedScenario {
        feature_rel: "main-window-frame/main-window-frame.feature",
        scenario_name: "Keep the ribbon below the application bar",
    },
    PortedScenario {
        feature_rel: "material-browser/material-browser.feature",
        scenario_name: "Inspect material lists",
    },
    PortedScenario {
        feature_rel: "material-editor/material-editor.feature",
        scenario_name: "Open a document material for editing",
    },
    PortedScenario {
        feature_rel: "model-browser/model-browser.feature",
        scenario_name: "Collapse and expands the origin branch",
    },
    PortedScenario {
        feature_rel: "object-visibility/object-visibility.feature",
        scenario_name: "Open the object visibility checklist",
    },
    PortedScenario {
        feature_rel: "project-dialog/project-dialog.feature",
        scenario_name: "Inspect project information from the template chooser",
    },
    PortedScenario {
        feature_rel: "quick-access-toolbar/quick-access-toolbar.feature",
        scenario_name: "Add and remove a quick access command",
    },
    PortedScenario {
        feature_rel: "ribbon-appearance/ribbon-appearance.feature",
        scenario_name: "Inspect the appearance menu",
    },
    PortedScenario {
        feature_rel: "ribbon-command-availability/ribbon-command-availability.feature",
        scenario_name: "Inspect Sketch commands outside sketch edit",
    },
    PortedScenario {
        feature_rel: "ribbon-customization/ribbon-customization.feature",
        scenario_name: "Open ribbon customization from a panel",
    },
    PortedScenario {
        feature_rel: "ribbon-display/ribbon-display.feature",
        scenario_name: "Reduce the full ribbon to compact group buttons",
    },
    PortedScenario {
        feature_rel: "ribbon-docking/ribbon-docking.feature",
        scenario_name: "Open the ribbon context menu",
    },
    PortedScenario {
        feature_rel: "ribbon-keyboard-navigation/ribbon-keyboard-navigation.feature",
        scenario_name: "Select the 3D Model tab with its key tip",
    },
    PortedScenario {
        feature_rel: "ribbon-panel-expansion/ribbon-panel-expansion.feature",
        scenario_name: "Open the Sketch Create panel expansion",
    },
    PortedScenario {
        feature_rel: "ribbon-panel-visibility/ribbon-panel-visibility.feature",
        scenario_name: "Show and hides a ribbon panel",
    },
    PortedScenario {
        feature_rel: "section-view/section-view.feature",
        scenario_name: "Discover section-view modes before a section exists",
    },
    PortedScenario {
        feature_rel: "view-visibility/view-visibility.feature",
        scenario_name: "Visibility panel commands are grouped together",
    },
    PortedScenario {
        feature_rel: "viewport-entity-selection/viewport-entity-selection.feature",
        scenario_name: "Select and clear an entity in the model viewport",
    },
    PortedScenario {
        feature_rel: "viewport-navigation-wheel/viewport-navigation-wheel.feature",
        scenario_name: "Open the full navigation wheel and close it from its menu",
    },
    PortedScenario {
        feature_rel: "viewport-orbit/viewport-orbit.feature",
        scenario_name: "Open and exit the free-rotation mode",
    },
    PortedScenario {
        feature_rel: "viewport-orientation/viewport-orientation.feature",
        scenario_name: "Animate a change between orientation-control views",
    },
    PortedScenario {
        feature_rel: "viewport-pan/viewport-pan.feature",
        scenario_name: "Activate and cancel viewport pan",
    },
    PortedScenario {
        feature_rel: "viewport-zoom/viewport-zoom.feature",
        scenario_name: "Change magnification with the mouse wheel",
    },
    PortedScenario {
        feature_rel: "workspace-layout/workspace-layout.feature",
        scenario_name: "Show the main regions of an active part workspace",
    },
];
