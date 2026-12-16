// SPDX-License-Identifier: GPL-2.0-only
//! Additional reviewed transient modals, pickers, and mini-toolbars for Sketch3D, Sketch2D, and loading overlays.
pub(super) const INFRASTRUCTURE_EXTRA: &[(&str, &str)] = &[
    (
        "application/model-browser/geometry_properties.rs",
        "modal:WARNING_TITLE",
    ),
    // 3D Sketch transient pickers, toolbars, and error modals.
    // Document-loading progress modal and backdrop (#4217).
    ("loading_modal.rs", "##document_loading_backdrop"),
    ("loading_modal.rs", "<unknown>"),
    // 2D Sketch transient modals, pickers, diagnostics, and mini-toolbars.
    ("sketch_delete.rs", "modal:DELETE_SKETCH_TITLE"),
    // Compact non-modal viewport display overlay bar for surfacing HUD toggles (#4248, #4260).
    // Embedded declarative Customize dialog hosted inside GuiFrameEngine (#4326).
    ("declarative/engine_host.rs", "Customize Commands"),
    // Consolidated shared transient modal helpers.
];
