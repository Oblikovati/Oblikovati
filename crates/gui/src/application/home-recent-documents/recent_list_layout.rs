// SPDX-License-Identifier: GPL-2.0-only
//! Keep filenames readable as the recent list resizes.
use super::super::recent_view::column_width;
use super::{ACTION_GAP, CHECK_COLUMN, KIND_COLUMN, SortField, Ui};

const MINIMUM_NAME_WIDTH: f32 = 160.;
type RecentColumnWidths = [(SortField, f32); SortField::MENU.len()];

#[derive(Clone, Copy)]
pub(super) struct RecentListLayout {
    widths: RecentColumnWidths,
    pub(super) spacing: f32,
    pub(super) frame_padding: f32,
}

impl RecentListLayout {
    pub(super) fn for_columns(ui: &Ui, columns: &[SortField]) -> Self {
        let style = ui.clone_style();
        let (spacing, frame_padding) = (style.item_spacing[0], 2. * style.frame_padding[0]);
        let actions = ui.calc_text_size("...")[0] + frame_padding + spacing + ACTION_GAP;
        let available = ui.content_region_avail()[0] - CHECK_COLUMN - KIND_COLUMN - actions;
        let minimum = measure_minimum_widths(ui, spacing, frame_padding);
        Self {
            widths: fit_recent_columns(minimum, columns, available),
            spacing,
            frame_padding,
        }
    }

    pub(super) fn width(self, column: SortField) -> f32 {
        self.widths
            .iter()
            .find(|(field, _)| *field == column)
            .unwrap_or_else(|| panic!("recent column {column:?}: expected a measured width"))
            .1
    }

    pub(super) fn metadata_width(self, column: SortField) -> f32 {
        self.width(column) - self.spacing.max(12.)
    }
}

fn measure_minimum_widths(ui: &Ui, spacing: f32, frame_padding: f32) -> RecentColumnWidths {
    let marks = ui.calc_text_size(" v")[0].max(ui.calc_text_size(" ^")[0]);
    let date_min = ui.calc_text_size("0000-00-00")[0] + spacing.max(12.);
    SortField::MENU.map(|field| {
        let base = ui.calc_text_size(field.label())[0] + marks + spacing + frame_padding;
        let width = if matches!(field, SortField::Modified | SortField::Opened) {
            base.max(date_min)
        } else {
            base
        };
        (field, width)
    })
}

fn fit_recent_columns(
    minima: RecentColumnWidths,
    shown: &[SortField],
    available: f32,
) -> RecentColumnWidths {
    let minima = visible_recent_headings(minima, shown, available);
    let (minimum, extra) = total_minima_and_extra(&minima);
    let heading_scale = (available / minimum).clamp(0., 1.);
    let (name_extra, extra_scale) = column_growth_factors(minima[0].1, available, minimum, extra);
    minima.map(|(f, w)| {
        (
            f,
            heading_scale * w + column_growth(f, w, name_extra, extra_scale),
        )
    })
}

fn column_growth_factors(name_min: f32, available: f32, minimum: f32, extra: f32) -> (f32, f32) {
    let name_target = if extra > 0. {
        (available * 0.36).max(240.)
    } else {
        available
    };
    let name_extra = (name_target - name_min).clamp(0., (available - minimum).max(0.));
    let extra_scale = if extra > 0. {
        ((available - minimum - name_extra) / extra).clamp(0., 1.)
    } else {
        0.
    };
    (name_extra, extra_scale)
}

fn total_minima_and_extra(minima: &RecentColumnWidths) -> (f32, f32) {
    minima.iter().filter(|(_, width)| *width > 0.).fold(
        (0., 0.),
        |(min_sum, extra), &(field, width)| {
            (
                min_sum + width,
                extra + extra_recent_column_width(field, width),
            )
        },
    )
}

fn column_growth(field: SortField, width: f32, name_extra: f32, extra_scale: f32) -> f32 {
    if width == 0. {
        0.
    } else if field == SortField::Name {
        name_extra
    } else {
        extra_scale * extra_recent_column_width(field, width)
    }
}

const DROPPABLE_COLUMNS: [SortField; 4] = [
    SortField::Size,
    SortField::Modified,
    SortField::Opened,
    SortField::Location,
];

fn visible_recent_headings(
    mut minima: RecentColumnWidths,
    shown: &[SortField],
    available: f32,
) -> RecentColumnWidths {
    for (field, width) in &mut minima {
        if *field != SortField::Name && !shown.contains(field) {
            *width = 0.;
        }
    }
    let pad = (MINIMUM_NAME_WIDTH - minima[0].1).max(0.);
    let mut needed = minima.iter().map(|(_, w)| w).sum::<f32>() + pad;
    drop_overflow_columns(&mut minima, &mut needed, available);
    minima
}

fn drop_overflow_columns(minima: &mut RecentColumnWidths, needed: &mut f32, available: f32) {
    for field in DROPPABLE_COLUMNS {
        if *needed > available
            && let Some((_, w)) = minima.iter_mut().find(|(c, _)| *c == field)
        {
            *needed -= std::mem::take(w);
        }
    }
}

fn extra_recent_column_width(field: SortField, minimum: f32) -> f32 {
    if field == SortField::Name {
        return 0.;
    }
    (column_width(field) - minimum).max(0.)
}

#[cfg(test)]
#[test]
fn one_wide_timestamp_selects_dates_for_the_whole_list() {
    use super::{GuiRecentDocument, list_dates_need_short_format};
    let mut regular = GuiRecentDocument::of_file("regular.opd", 0, false, std::time::UNIX_EPOCH);
    regular.modified_text = "2025-02-03 07:07:00 UTC".into();
    regular.opened_text = regular.modified_text.clone();
    let mut wide = regular.clone();
    wide.modified_text = "2025-02-03 08:08:00 UTC".into();
    let mut layout = RecentListLayout {
        widths: SortField::MENU.map(|field| (field, 36.)),
        spacing: 8.,
        frame_padding: 8.,
    };
    let measure = |text: &str| text.len() as f32 + if text.contains("08:08") { 4. } else { 0. };
    assert!(!list_dates_need_short_format(layout, &[&regular], measure));
    assert!(list_dates_need_short_format(
        layout,
        &[&regular, &wide],
        measure
    ));
    layout
        .widths
        .iter_mut()
        .find(|(field, _)| *field == SortField::Modified)
        .unwrap()
        .1 = 0.;
    assert!(!list_dates_need_short_format(
        layout,
        &[&regular, &wide],
        measure
    ));
}

#[cfg(test)]
#[test]
fn compact_recent_columns_keep_width_for_size_and_its_sort_mark() {
    let shown = &super::super::recent_view::ADJUSTABLE;
    let minimum =
        SortField::MENU.map(|field| (field, if field == SortField::Size { 62. } else { 108. }));
    let wide = fit_recent_columns(minimum, shown, 900.);
    assert!((wide[0].1 - 324.).abs() < 0.01);
    let widths = fit_recent_columns(minimum, shown, 560.);
    let size = widths
        .into_iter()
        .find(|(field, _)| *field == SortField::Size)
        .unwrap()
        .1;
    assert!(size >= 62.);
    let compact = fit_recent_columns(minimum, shown, 320.);
    assert_eq!(compact[0].0, SortField::Name);
    assert!(compact[0].1 >= MINIMUM_NAME_WIDTH);
    assert!(
        compact
            .iter()
            .any(|&(field, width)| field == SortField::Size && width == 0.)
    );
    for width in [560., 320.] {
        let widths = fit_recent_columns(minimum, shown, width);
        let visible = widths
            .iter()
            .filter(|(field, _)| *field == SortField::Name || shown.contains(field));
        assert!((visible.map(|(_, width)| width).sum::<f32>() - width).abs() < 0.01);
    }
}
