// SPDX-License-Identifier: GPL-2.0-only
//! The rules for the panels of an add-in. A panel that the window cannot draw is refused here,
//! thus the add-in hears the reason and the user does not see an empty place (#4411).

use oblikovati_api::{
    Error,
    types::{
        CANVAS2_D_SCALAR_GRID, CANVAS2_D_SCHEMATIC_SVG, COLORMAP_CATEGORICAL, COLORMAP_CIVIDIS,
        COLORMAP_COOL_WARM, COLORMAP_PLASMA, COLORMAP_TURBO, COLORMAP_VIRIDIS, MODAL_NAV_SIDEBAR,
        MODAL_NAV_SINGLE, MODAL_NAV_TABS, MODAL_NAV_WIZARD, ModalNavigationKind, PANEL_CANVAS2_D,
        PANEL_PLOT, PANEL_PROGRESS_BAR, PLOT_SERIES_BAR, PLOT_SERIES_ERROR_BAND, PLOT_SERIES_LINE,
        PLOT_SERIES_SCATTER, PLOT_SERIES_STEP,
    },
    wire::{ModalDialogSpec, PanelCanvas2DSpec, PanelControlSpec, PlotSeriesSpec, TaskPanelSpec},
};

const COLORMAPS: [&str; 6] = [
    COLORMAP_VIRIDIS,
    COLORMAP_CIVIDIS,
    COLORMAP_PLASMA,
    COLORMAP_COOL_WARM,
    COLORMAP_TURBO,
    COLORMAP_CATEGORICAL,
];

/// The contract gives this range for the width of a task panel, in pixels.
pub(super) fn normalize_task_panel(panel: &mut TaskPanelSpec) {
    if panel.width_px != 0 {
        panel.width_px = panel.width_px.clamp(264, 360);
    }
}

/// Refuse a control that the window cannot draw, also in groups, grids, and tabs.
pub(super) fn check_controls(by: &str, controls: Option<&[PanelControlSpec]>) -> Result<(), Error> {
    for control in controls.unwrap_or_default() {
        check_control(control)
            .map_err(|cause| Error(format!("{by}: control {:?}: {cause}", control.id)))?;
        check_controls(by, control.children.as_deref())?;
    }
    Ok(())
}

fn check_control(control: &PanelControlSpec) -> Result<(), String> {
    match control.kind {
        PANEL_PLOT => check_plot(control),
        PANEL_CANVAS2_D => check_canvas(control.canvas.as_deref()),
        // The progress bar is the last kind of this version of the contract.
        kind if kind.0 > PANEL_PROGRESS_BAR.0 => Err(format!(
            "kind {}: expected a kind from 0 to {}",
            kind.0, PANEL_PROGRESS_BAR.0
        )),
        _ => Ok(()),
    }
}

fn check_plot(control: &PanelControlSpec) -> Result<(), String> {
    let Some(plot) = control.plot.as_deref() else {
        // A patch of a plot can change its other fields only.
        return Ok(());
    };
    plot.series.iter().flatten().try_for_each(check_series)
}

fn check_series(series: &PlotSeriesSpec) -> Result<(), String> {
    check_series_kind(series)?;
    series.validate().map_err(|cause| cause.to_string())?;
    check_series_columns(series)
}

fn check_series_kind(series: &PlotSeriesSpec) -> Result<(), String> {
    let kinds = [
        PLOT_SERIES_LINE,
        PLOT_SERIES_SCATTER,
        PLOT_SERIES_STEP,
        PLOT_SERIES_BAR,
        PLOT_SERIES_ERROR_BAND,
    ];
    if !series.kind.0.is_empty() && !kinds.contains(&series.kind) {
        let known = kinds.each_ref().map(|kind| kind.0.as_ref());
        return Err(format!(
            "series {:?}: kind {:?}: expected one of {known:?}",
            series.id, series.kind.0
        ));
    }
    Ok(())
}

fn check_series_columns(series: &PlotSeriesSpec) -> Result<(), String> {
    let count = |values: &Option<Vec<f64>>| values.as_ref().map_or(0, Vec::len);
    let points = count(&series.x);
    let columns = [&series.y, &series.y_low, &series.y_high];
    match columns.map(count).iter().all(|&n| n == points || n == 0) {
        true => Ok(()),
        false => Err(format!(
            "series {:?}: {points} x, {} y: expected the same number",
            series.id,
            count(&series.y)
        )),
    }
}

fn check_canvas(canvas: Option<&PanelCanvas2DSpec>) -> Result<(), String> {
    let Some(canvas) = canvas else {
        return Ok(());
    };
    if canvas.kind == CANVAS2_D_SCHEMATIC_SVG {
        return Ok(());
    }
    if canvas.kind != CANVAS2_D_SCALAR_GRID {
        return Err(format!(
            "canvas kind {:?}: expected {:?} or {:?}",
            canvas.kind.0, CANVAS2_D_SCALAR_GRID.0, CANVAS2_D_SCHEMATIC_SVG.0
        ));
    }
    check_scalar_grid_canvas(canvas)
}

fn check_scalar_grid_canvas(canvas: &PanelCanvas2DSpec) -> Result<(), String> {
    let count = canvas.scalars.as_ref().map_or(0, Vec::len);
    let cells = canvas.width.checked_mul(canvas.height);
    if canvas.width <= 0 || cells != i64::try_from(count).ok() {
        return Err(format!(
            "canvas {} × {} with {count} scalars: expected one scalar for each cell",
            canvas.width, canvas.height
        ));
    }
    let mapper = canvas.mapper_name.as_str();
    match mapper.is_empty() || COLORMAPS.contains(&mapper) {
        true => Ok(()),
        false => Err(format!(
            "canvas mapper {mapper:?}: expected one of {COLORMAPS:?}"
        )),
    }
}

/// Check a modal dialog and select its first page when the add-in selects none.
pub(super) fn check_modal(by: &str, dialog: &mut ModalDialogSpec) -> Result<(), Error> {
    check_navigation(by, &dialog.navigation)?;
    check_controls(by, dialog.controls.as_deref())?;
    let pages = dialog.pages.as_deref().unwrap_or_default();
    for page in pages {
        check_controls(by, page.controls.as_deref())?;
    }
    if dialog.active_page_id.is_empty()
        && let Some(first) = pages.first()
    {
        dialog.active_page_id = first.id.clone();
    }
    match pages.is_empty() || pages.iter().any(|page| page.id == dialog.active_page_id) {
        true => Ok(()),
        false => Err(Error(format!(
            "{by}: activePageId {:?}: expected the ID of a page of the dialog",
            dialog.active_page_id
        ))),
    }
}

fn check_navigation(by: &str, navigation: &ModalNavigationKind) -> Result<(), Error> {
    let kinds = [
        MODAL_NAV_SINGLE,
        MODAL_NAV_SIDEBAR,
        MODAL_NAV_TABS,
        MODAL_NAV_WIZARD,
    ];
    if kinds.contains(navigation) {
        return Ok(());
    }
    let known = kinds.each_ref().map(|kind| kind.0.as_ref());
    Err(Error(format!(
        "{by}: navigation {:?}: expected one of {known:?}",
        navigation.0
    )))
}
