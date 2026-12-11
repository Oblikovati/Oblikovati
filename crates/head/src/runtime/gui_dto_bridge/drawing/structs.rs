// SPDX-License-Identifier: GPL-2.0-only
//! Bidirectional conversions for Drawing specs, dimensions, tables, and text notes (#4308).

use crate::runtime::gui_dto_bridge::{FromGui, ToGui};
use oblikovati_gui::declarative::view_models::drawing as gui;
use oblikovati_model::drawing as model;

impl ToGui<gui::GuiDrawingBreakSpec> for model::DrawingBreakSpec {
    fn to_gui(self) -> gui::GuiDrawingBreakSpec {
        gui::GuiDrawingBreakSpec {
            name: self.name,
            style: self.style.to_gui(),
            orientation: self.orientation.to_gui(),
            start_offset_mm: self.start_offset_mm,
            end_offset_mm: self.end_offset_mm,
            gap_mm: self.gap_mm,
            display_amplitude: self.display_amplitude,
            symbols: self.symbols,
            propagate_to_parent: self.propagate_to_parent,
        }
    }
}

impl ToGui<gui::GuiDrawingCropBoundary> for model::DrawingCropBoundary {
    fn to_gui(self) -> gui::GuiDrawingCropBoundary {
        match self {
            Self::Rectangular { min_mm, max_mm } => {
                gui::GuiDrawingCropBoundary::Rectangular { min_mm, max_mm }
            }
            Self::Circular {
                center_mm,
                radius_mm,
            } => gui::GuiDrawingCropBoundary::Circular {
                center_mm,
                radius_mm,
            },
        }
    }
}
impl FromGui<model::DrawingCropBoundary> for gui::GuiDrawingCropBoundary {
    fn from_gui(self) -> model::DrawingCropBoundary {
        match self {
            Self::Rectangular { min_mm, max_mm } => {
                model::DrawingCropBoundary::Rectangular { min_mm, max_mm }
            }
            Self::Circular {
                center_mm,
                radius_mm,
            } => model::DrawingCropBoundary::Circular {
                center_mm,
                radius_mm,
            },
        }
    }
}

impl ToGui<gui::GuiDrawingCropSpec> for model::DrawingCropSpec {
    fn to_gui(self) -> gui::GuiDrawingCropSpec {
        gui::GuiDrawingCropSpec {
            name: self.name,
            boundary: self.boundary.to_gui(),
            source_sketch: self.source_sketch,
            display_cut_lines: self.display_cut_lines,
        }
    }
}

impl ToGui<gui::GuiDrawingBreakOutSpec> for model::DrawingBreakOutSpec {
    fn to_gui(self) -> gui::GuiDrawingBreakOutSpec {
        gui::GuiDrawingBreakOutSpec {
            name: self.name,
            boundary: self.boundary.to_gui(),
            source_sketch: self.source_sketch,
            depth_mode: self.depth_mode.to_gui(),
            depth_mm: self.depth_mm,
            depth_point_mm: self.depth_point_mm,
            target_part: self.target_part,
            section_all_parts: self.section_all_parts,
            components_within_section_cut: self.components_within_section_cut,
        }
    }
}

impl ToGui<gui::GuiDrawingViewSketchEntity> for model::DrawingViewSketchEntity {
    fn to_gui(self) -> gui::GuiDrawingViewSketchEntity {
        match self {
            Self::Line { start_mm, end_mm } => {
                gui::GuiDrawingViewSketchEntity::Line { start_mm, end_mm }
            }
            Self::Circle {
                center_mm,
                radius_mm,
            } => gui::GuiDrawingViewSketchEntity::Circle {
                center_mm,
                radius_mm,
            },
            Self::Rectangle { min_mm, max_mm } => {
                gui::GuiDrawingViewSketchEntity::Rectangle { min_mm, max_mm }
            }
        }
    }
}
impl FromGui<model::DrawingViewSketchEntity> for gui::GuiDrawingViewSketchEntity {
    fn from_gui(self) -> model::DrawingViewSketchEntity {
        match self {
            Self::Line { start_mm, end_mm } => {
                model::DrawingViewSketchEntity::Line { start_mm, end_mm }
            }
            Self::Circle {
                center_mm,
                radius_mm,
            } => model::DrawingViewSketchEntity::Circle {
                center_mm,
                radius_mm,
            },
            Self::Rectangle { min_mm, max_mm } => {
                model::DrawingViewSketchEntity::Rectangle { min_mm, max_mm }
            }
        }
    }
}

impl ToGui<gui::GuiDrawingViewSketchSpec> for model::DrawingViewSketchSpec {
    fn to_gui(self) -> gui::GuiDrawingViewSketchSpec {
        gui::GuiDrawingViewSketchSpec {
            name: self.name,
            entities: self.entities.to_gui(),
        }
    }
}

impl ToGui<gui::GuiDrawingDetailSpec> for model::DrawingDetailSpec {
    fn to_gui(self) -> gui::GuiDrawingDetailSpec {
        gui::GuiDrawingDetailSpec {
            identifier: self.identifier,
            fence_shape: self.fence_shape.to_gui(),
            cutout_shape: self.cutout_shape.to_gui(),
            fence_center_mm: self.fence_center_mm,
            fence_extents_mm: self.fence_extents_mm,
            attach_fence: self.attach_fence,
            full_boundary: self.full_boundary,
            connection_line: self.connection_line,
            scale_from_base: self.scale_from_base,
        }
    }
}

impl ToGui<gui::GuiDrawingSectionSpec> for model::DrawingSectionSpec {
    fn to_gui(self) -> gui::GuiDrawingSectionSpec {
        gui::GuiDrawingSectionSpec {
            identifier: self.identifier,
            sketch_name: self.sketch_name,
            line_points_mm: self.line_points_mm,
            reversed: self.reversed,
            show_entire_line: self.show_entire_line,
            depth_mode: self.depth_mode.to_gui(),
            depth_distance_mm: self.depth_distance_mm,
            include_slice: self.include_slice,
            slice_whole_part: self.slice_whole_part,
            method: self.method.to_gui(),
            cut_edges: self.cut_edges.to_gui(),
            view_projection: self.view_projection.to_gui(),
            first_arrowhead: self.first_arrowhead.to_gui(),
            second_arrowhead: self.second_arrowhead.to_gui(),
            scale_from_base: self.scale_from_base,
        }
    }
}

impl ToGui<gui::GuiDrawingSliceSpec> for model::DrawingSliceSpec {
    fn to_gui(self) -> gui::GuiDrawingSliceSpec {
        gui::GuiDrawingSliceSpec {
            name: self.name,
            source_view: self.source_view,
            source_sketch: self.source_sketch,
            slice_line_mm: self.slice_line_mm,
            slice_whole_part: self.slice_whole_part,
        }
    }
}

impl ToGui<gui::GuiDrawingOverlaySpec> for model::DrawingOverlaySpec {
    fn to_gui(self) -> gui::GuiDrawingOverlaySpec {
        gui::GuiDrawingOverlaySpec {
            name: self.name,
            model_state: self.model_state,
            design_view: self.design_view,
            tangent_edges: self.tangent_edges,
            foreshortened: self.foreshortened,
            user_work_features: self.user_work_features,
            show_label: self.show_label,
            label_format: self.label_format,
            style: self.style,
            layer: self.layer.to_gui(),
        }
    }
}

use crate::runtime::gui_dto_bridge::feature::bridge_struct;

bridge_struct!(model::DrawingDimensionStyle => gui::GuiDrawingDimensionStyle {
    copy: [
        name, is_standard, decimal_marker, linear_precision, angular_precision, unit_string,
        leading_zeros, trailing_zeros, alternate_units_enabled, text_height_mm, arrow_size_mm,
        prefix, suffix,
    ],
    map: [linear_unit, tolerance_method, arrowhead_style],
});

bridge_struct!(model::DrawingDimensionDefinition => gui::GuiDrawingDimensionDefinition {
    copy: [
        name, view_name, anchor_start_mm, anchor_end_mm, text_position_mm, model_value_mm,
        precision, override_displayed_value, displayed_value_override, hide_dimension_value,
        text_template, upper_tolerance, lower_tolerance, tolerance_precision, hole_fit, shaft_fit,
        inspection_enabled, inspection_label, inspection_rate, first_arrowhead_inside,
        second_arrowhead_inside, leader, style_name, baseline_set_id, wire_type, value_deg,
        prefix, suffix, dual_unit, retrieved_from,
    ],
    map: [
        kind, text_alignment, tolerance_method, inspection_shape, first_arrowhead_style,
        second_arrowhead_style,
    ],
});

bridge_struct!(model::DrawingOrdinateOrigin => gui::GuiDrawingOrdinateOrigin {
    copy: [name, view_name, origin_mm, indicator_visible],
    map: [],
});

bridge_struct!(model::DrawingOrdinateSetOptions => gui::GuiDrawingOrdinateSetOptions {
    copy: [
        allow_broken_leaders, positive_both_directions, reverse_direction, continuous_running,
        align_members, show_direction, use_origin_indicator,
    ],
    map: [],
});

bridge_struct!(model::DrawingOrdinateDimension => gui::GuiDrawingOrdinateDimension {
    copy: [
        name, view_name, origin_name, target_mm, text_position_mm, model_value_mm, precision,
        style_name, text_template, ordinate_set_id, signed_delta_mm,
    ],
    map: [axis, set_options],
});
