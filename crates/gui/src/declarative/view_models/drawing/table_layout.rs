// SPDX-License-Identifier: GPL-2.0-only
//! Sheet-space layout geometry, multi-section wrapping, rotation, and perimeter handles for general tables (#4308).

use super::table_types::{
    GuiDrawingGeneralTableDefinition, GuiDrawingTableLabel, GuiDrawingTableLine,
    GuiTableAutoWrapMode, GuiTableDirection, GuiTableHeadingPlacement, GuiTableRowDefinition,
    GuiTableWrapDirection,
};

const ROW_HEIGHT_MM: f64 = 7.0;
const SECTION_GAP_MM: f64 = 8.0;

/// Derived sheet-space geometry of one rendered section of a general table.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiGeneralTableSectionLayout {
    pub lines: Vec<GuiDrawingTableLine>,
    pub labels: Vec<GuiDrawingTableLabel>,
    pub title_rect: Option<[[f64; 2]; 2]>,
    pub bounds_mm: [[f64; 2]; 2],
}

/// Complete derived sheet-space geometry of a general table including multi-section wrapping and rotation.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiGeneralTableLayout {
    pub sections: Vec<GuiGeneralTableSectionLayout>,
    pub bounds_mm: [[f64; 2]; 2],
    pub perimeter_handles_mm: [[f64; 2]; 8],
    pub title_center_mm: Option<[f64; 2]>,
}

impl GuiDrawingGeneralTableDefinition {
    /// Compute sheet-space sections, lines, labels, bounding box, and 8 perimeter handles.
    pub fn layout(&self) -> GuiGeneralTableLayout {
        let row_h = ROW_HEIGHT_MM * self.line_spacing.clamp(0.5, 3.0);
        let widths: Vec<f64> = self.columns.iter().map(|c| c.width_mm.max(8.0)).collect();
        let total_w: f64 = widths.iter().sum();

        let visible_rows: Vec<&GuiTableRowDefinition> = match self.direction {
            GuiTableDirection::TopDown => self.rows.iter().filter(|r| r.visible).collect(),
            GuiTableDirection::BottomUp => self.rows.iter().rev().filter(|r| r.visible).collect(),
        };

        let row_groups = split_into_sections(&visible_rows, self);
        let mut sections = Vec::with_capacity(row_groups.len());
        let mut overall_min = [f64::INFINITY, f64::INFINITY];
        let mut overall_max = [f64::NEG_INFINITY, f64::NEG_INFINITY];
        let mut first_title_center = None;

        for (sec_idx, group) in row_groups.iter().enumerate() {
            let x_offset = match self.wrap_direction {
                GuiTableWrapDirection::Right => sec_idx as f64 * (total_w + SECTION_GAP_MM),
                GuiTableWrapDirection::Left => -(sec_idx as f64) * (total_w + SECTION_GAP_MM),
            };
            let sec_origin = [self.origin_mm[0] + x_offset, self.origin_mm[1]];
            let sec = build_section(self, sec_origin, &widths, total_w, row_h, group);
            let rotated = rotate_section(sec, self.origin_mm, self.rotation_deg);
            if first_title_center.is_none()
                && let Some([tmin, tmax]) = rotated.title_rect
            {
                first_title_center = Some([(tmin[0] + tmax[0]) * 0.5, (tmin[1] + tmax[1]) * 0.5]);
            }
            overall_min[0] = overall_min[0].min(rotated.bounds_mm[0][0]);
            overall_min[1] = overall_min[1].min(rotated.bounds_mm[0][1]);
            overall_max[0] = overall_max[0].max(rotated.bounds_mm[1][0]);
            overall_max[1] = overall_max[1].max(rotated.bounds_mm[1][1]);
            sections.push(rotated);
        }

        if !overall_min[0].is_finite() {
            overall_min = self.origin_mm;
            overall_max = [self.origin_mm[0] + total_w, self.origin_mm[1] - row_h];
        }
        let mid_x = (overall_min[0] + overall_max[0]) * 0.5;
        let mid_y = (overall_min[1] + overall_max[1]) * 0.5;
        let perimeter_handles_mm = [
            [overall_min[0], overall_max[1]],
            [mid_x, overall_max[1]],
            [overall_max[0], overall_max[1]],
            [overall_max[0], mid_y],
            [overall_max[0], overall_min[1]],
            [mid_x, overall_min[1]],
            [overall_min[0], overall_min[1]],
            [overall_min[0], mid_y],
        ];
        GuiGeneralTableLayout {
            sections,
            bounds_mm: [overall_min, overall_max],
            perimeter_handles_mm,
            title_center_mm: first_title_center,
        }
    }
}

fn split_into_sections<'a>(
    rows: &[&'a GuiTableRowDefinition],
    table: &GuiDrawingGeneralTableDefinition,
) -> Vec<Vec<&'a GuiTableRowDefinition>> {
    if rows.is_empty() {
        return vec![Vec::new()];
    }
    let has_manual_wrap = rows.iter().skip(1).any(|r| r.wrap_at_row);
    if has_manual_wrap {
        let mut groups: Vec<Vec<&'a GuiTableRowDefinition>> = Vec::new();
        let mut current = Vec::new();
        for (idx, &row) in rows.iter().enumerate() {
            if idx > 0 && row.wrap_at_row && !current.is_empty() {
                groups.push(current);
                current = Vec::new();
            }
            current.push(row);
        }
        if !current.is_empty() {
            groups.push(current);
        }
        return groups;
    }
    if table.auto_wrap_enabled && table.auto_wrap_count > 0 {
        let chunk_size = match table.auto_wrap_mode {
            GuiTableAutoWrapMode::MaximumRows => (table.auto_wrap_count as usize).max(1),
            GuiTableAutoWrapMode::NumberOfSections => {
                let secs = (table.auto_wrap_count as usize).max(1);
                rows.len().div_ceil(secs).max(1)
            }
        };
        return rows.chunks(chunk_size).map(|c| c.to_vec()).collect();
    }
    vec![rows.to_vec()]
}

fn build_section(
    table: &GuiDrawingGeneralTableDefinition,
    origin: [f64; 2],
    widths: &[f64],
    total_w: f64,
    row_h: f64,
    rows: &[&GuiTableRowDefinition],
) -> GuiGeneralTableSectionLayout {
    let mut lines = Vec::new();
    let mut labels = Vec::new();
    let left = origin[0];
    let right = left + total_w;
    let mut cursor_y = origin[1];
    let mut title_rect = None;

    let push_title = |y: &mut f64,
                      lines: &mut Vec<GuiDrawingTableLine>,
                      labels: &mut Vec<GuiDrawingTableLabel>,
                      title_rect: &mut Option<[[f64; 2]; 2]>| {
        if !table.show_title {
            return;
        }
        let top = *y;
        let bottom = top - row_h;
        for (start, end) in [
            ([left, top], [right, top]),
            ([left, bottom], [right, bottom]),
            ([left, top], [left, bottom]),
            ([right, top], [right, bottom]),
        ] {
            lines.push(GuiDrawingTableLine { start, end });
        }
        labels.push(GuiDrawingTableLabel {
            text: table.title.clone(),
            center: [(left + right) * 0.5, (top + bottom) * 0.5],
            cell_size: [total_w, row_h],
        });
        *title_rect = Some([[left, bottom], [right, top]]);
        *y = bottom;
    };

    let push_band = |y: &mut f64,
                     values: &[String],
                     lines: &mut Vec<GuiDrawingTableLine>,
                     labels: &mut Vec<GuiDrawingTableLabel>| {
        let top = *y;
        let bottom = top - row_h;
        lines.push(GuiDrawingTableLine {
            start: [left, top],
            end: [right, top],
        });
        lines.push(GuiDrawingTableLine {
            start: [left, bottom],
            end: [right, bottom],
        });
        let mut x = left;
        for (idx, &w) in widths.iter().enumerate() {
            lines.push(GuiDrawingTableLine {
                start: [x, top],
                end: [x, bottom],
            });
            labels.push(GuiDrawingTableLabel {
                text: values.get(idx).cloned().unwrap_or_default(),
                center: [x + w * 0.5, (top + bottom) * 0.5],
                cell_size: [w, row_h],
            });
            x += w;
        }
        lines.push(GuiDrawingTableLine {
            start: [right, top],
            end: [right, bottom],
        });
        *y = bottom;
    };

    let headers: Vec<String> = table.columns.iter().map(|c| c.heading.clone()).collect();
    match table.heading_placement {
        GuiTableHeadingPlacement::Top => {
            push_title(&mut cursor_y, &mut lines, &mut labels, &mut title_rect);
            push_band(&mut cursor_y, &headers, &mut lines, &mut labels);
            for row in rows {
                push_band(&mut cursor_y, &row.cells, &mut lines, &mut labels);
            }
        }
        GuiTableHeadingPlacement::None => {
            push_title(&mut cursor_y, &mut lines, &mut labels, &mut title_rect);
            for row in rows {
                push_band(&mut cursor_y, &row.cells, &mut lines, &mut labels);
            }
        }
        GuiTableHeadingPlacement::Bottom => {
            for row in rows {
                push_band(&mut cursor_y, &row.cells, &mut lines, &mut labels);
            }
            push_band(&mut cursor_y, &headers, &mut lines, &mut labels);
            push_title(&mut cursor_y, &mut lines, &mut labels, &mut title_rect);
        }
    }

    GuiGeneralTableSectionLayout {
        lines,
        labels,
        title_rect,
        bounds_mm: [[left, cursor_y], [right, origin[1]]],
    }
}

fn rotate_point(p: [f64; 2], pivot: [f64; 2], deg_cw: i32) -> [f64; 2] {
    let dx = p[0] - pivot[0];
    let dy = p[1] - pivot[1];
    match deg_cw.rem_euclid(360) {
        90 => [pivot[0] + dy, pivot[1] - dx],
        180 => [pivot[0] - dx, pivot[1] - dy],
        270 => [pivot[0] - dy, pivot[1] + dx],
        _ => p,
    }
}

fn rotate_section(
    mut sec: GuiGeneralTableSectionLayout,
    pivot: [f64; 2],
    deg_cw: i32,
) -> GuiGeneralTableSectionLayout {
    if deg_cw.rem_euclid(360) == 0 {
        return sec;
    }
    let mut min_pt = [f64::INFINITY, f64::INFINITY];
    let mut max_pt = [f64::NEG_INFINITY, f64::NEG_INFINITY];
    let mut include = |p: [f64; 2]| {
        min_pt[0] = min_pt[0].min(p[0]);
        min_pt[1] = min_pt[1].min(p[1]);
        max_pt[0] = max_pt[0].max(p[0]);
        max_pt[1] = max_pt[1].max(p[1]);
    };
    for line in &mut sec.lines {
        line.start = rotate_point(line.start, pivot, deg_cw);
        line.end = rotate_point(line.end, pivot, deg_cw);
        include(line.start);
        include(line.end);
    }
    let swap_wh = matches!(deg_cw.rem_euclid(360), 90 | 270);
    for label in &mut sec.labels {
        label.center = rotate_point(label.center, pivot, deg_cw);
        if swap_wh {
            label.cell_size = [label.cell_size[1], label.cell_size[0]];
        }
    }
    if let Some([a, b]) = sec.title_rect {
        let ra = rotate_point(a, pivot, deg_cw);
        let rb = rotate_point(b, pivot, deg_cw);
        sec.title_rect = Some([
            [ra[0].min(rb[0]), ra[1].min(rb[1])],
            [ra[0].max(rb[0]), ra[1].max(rb[1])],
        ]);
    }
    if min_pt[0].is_finite() {
        sec.bounds_mm = [min_pt, max_pt];
    }
    sec
}

fn parse_csv_grid(content: &str) -> Vec<Vec<String>> {
    content
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|l| l.split(',').map(|c| c.trim().to_owned()).collect())
        .collect()
}

impl GuiDrawingGeneralTableDefinition {
    pub fn from_csv(
        name: impl Into<String>,
        origin_mm: [f64; 2],
        path: impl Into<String>,
        content: &str,
        use_first_row_as_headers: bool,
    ) -> Result<Self, String> {
        let parsed = parse_csv_grid(content);
        let Some(first) = parsed.first() else {
            return Err("CSV table source: file is empty".into());
        };
        let cols = parsed.iter().map(Vec::len).max().unwrap_or(1).max(1);
        let mut table = Self::empty(name, origin_mm, cols, 0);
        for (i, col) in table.columns.iter_mut().enumerate() {
            col.heading = if use_first_row_as_headers {
                first.get(i).cloned().unwrap_or_default()
            } else {
                String::new()
            };
        }
        let data: Vec<Vec<String>> = parsed
            .into_iter()
            .skip(1)
            .map(|mut r| {
                r.resize(cols, String::new());
                r
            })
            .collect();
        table.rows = data
            .iter()
            .enumerate()
            .map(|(k, cells)| GuiTableRowDefinition {
                cells: cells.clone(),
                visible: true,
                wrap_at_row: false,
                source_derived: true,
                source_key: Some(k),
                static_value: false,
            })
            .collect();
        table.source = super::GuiTableDataSource::Csv {
            path: path.into(),
            use_first_row_as_headers,
            last_snapshot: data,
        };
        Ok(table)
    }

    pub fn is_csv_out_of_date(&self) -> bool {
        let super::GuiTableDataSource::Csv {
            path,
            last_snapshot,
            ..
        } = &self.source
        else {
            return false;
        };
        let Ok(content) = std::fs::read_to_string(path) else {
            return false;
        };
        let cols = self.columns.len().max(1);
        let current: Vec<Vec<String>> = parse_csv_grid(&content)
            .into_iter()
            .skip(1)
            .map(|mut r| {
                r.resize(cols, String::new());
                r
            })
            .collect();
        current != *last_snapshot
    }
}
