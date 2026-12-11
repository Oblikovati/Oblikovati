// SPDX-License-Identifier: GPL-2.0-only
//! Bidirectional conversions for Drawing documents, sheets, tables, and text notes (#4308).

use crate::runtime::gui_dto_bridge::{FromGui, ToGui, feature::bridge_struct};
use oblikovati_gui::declarative::view_models::drawing as gui;
use oblikovati_model::drawing as model;

impl ToGui<gui::GuiDrawingTablePresentation> for model::DrawingTablePresentation {
    fn to_gui(self) -> gui::GuiDrawingTablePresentation {
        gui::GuiDrawingTablePresentation {
            lines: self
                .lines
                .into_iter()
                .map(|l| gui::GuiDrawingTableLine {
                    start: l.start,
                    end: l.end,
                })
                .collect(),
            labels: self
                .labels
                .into_iter()
                .map(|l| gui::GuiDrawingTableLabel {
                    text: l.text,
                    center: l.center,
                    cell_size: l.cell_size,
                })
                .collect(),
            row_count: self.row_count,
        }
    }
}

bridge_struct!(model::TableColumnUnitFormat => gui::GuiTableColumnUnitFormat {
    copy: [precision, unit_string, fractional_text_scale],
    map: [unit_type, format, units, decimal_marker],
});

bridge_struct!(model::TableColumnDefinition => gui::GuiTableColumnDefinition {
    copy: [id, heading, width_mm, use_default_formatting],
    map: [heading_justification, value_justification, unit_format],
});

bridge_struct!(model::TableRowDefinition => gui::GuiTableRowDefinition {
    copy: [cells, visible, wrap_at_row, source_derived, source_key, static_value],
    map: [],
});

impl ToGui<gui::GuiTableDataSource> for model::TableDataSource {
    fn to_gui(self) -> gui::GuiTableDataSource {
        match self {
            Self::Empty => gui::GuiTableDataSource::Empty,
            Self::Csv {
                path,
                use_first_row_as_headers,
                last_snapshot,
            } => gui::GuiTableDataSource::Csv {
                path,
                use_first_row_as_headers,
                last_snapshot,
            },
        }
    }
}
impl FromGui<model::TableDataSource> for gui::GuiTableDataSource {
    fn from_gui(self) -> model::TableDataSource {
        match self {
            Self::Empty => model::TableDataSource::Empty,
            Self::Csv {
                path,
                use_first_row_as_headers,
                last_snapshot,
            } => model::TableDataSource::Csv {
                path,
                use_first_row_as_headers,
                last_snapshot,
            },
        }
    }
}

bridge_struct!(model::DrawingGeneralTableDefinition => gui::GuiDrawingGeneralTableDefinition {
    copy: [
        name, origin_mm, title, show_title, title_text_style, header_text_style, data_text_style,
        line_spacing, auto_wrap_enabled, auto_wrap_count, rotation_deg,
    ],
    map: [direction, heading_placement, wrap_direction, auto_wrap_mode, source, columns, rows],
});

bridge_struct!(model::DrawingLeaderUnitAttributes => gui::GuiDrawingLeaderUnitAttributes {
    copy: [
        use_standards_notation, primary_linear_units, primary_decimal_marker, primary_unit_string,
        primary_leading_zeros, primary_trailing_zeros, alternate_units_enabled,
        alternate_linear_units, alternate_decimal_marker, alternate_unit_string,
        alternate_leading_zeros, alternate_trailing_zeros, alternate_display_style,
        alternate_precision,
    ],
    map: [],
});

bridge_struct!(model::DrawingLeaderTextDefinition => gui::GuiDrawingLeaderTextDefinition {
    copy: [name, view_name, points_mm, text, attached_to_leader],
    map: [arrowhead_style, unit_attributes],
});

bridge_struct!(model::DrawingTextStyleRun => gui::GuiDrawingTextStyleRun {
    copy: [text, bold, italic, underline],
    map: [],
});

bridge_struct!(model::DrawingTextNoteDefinition => gui::GuiDrawingTextNoteDefinition {
    copy: [name, position_mm, box_corner_mm, text, rotation_deg, font_name, text_height_label, style_name],
    map: [runs, alignment, unit_attributes],
});
