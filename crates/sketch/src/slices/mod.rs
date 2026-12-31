// SPDX-License-Identifier: GPL-2.0-only
//! Exhaustive registration and enums for all 52 2D sketch tools and 13 sketch constraints.

#[cfg(test)]
mod arc_slot_edit_tests;
mod auto_dimension_tool;
mod block_stage;
#[cfg(test)]
mod block_stage_tests;
mod chamfer_links;
mod chamfer_shape;
mod click_preview;
mod constraint_meta;
mod constraint_session;
mod constraint_slice;
mod curve_picks;
#[cfg(test)]
mod dimension_axis_tests;
#[cfg(test)]
mod dimension_edit_tests;
mod dimension_measure;
mod dimension_operands;
mod doctor;
mod drawing_file;
mod drawing_insert;
mod equation_shape;
mod fillet_memory;
mod line_inference;
mod line_midpoint;
mod move_preview;
mod new_curve_format;
mod offset_shape;
mod offset_stage;
mod overlapping_curve;
mod pattern_circular;
mod pattern_face;
mod pattern_panel;
mod pattern_picks;
mod pattern_rectangular;
mod pattern_region;
mod pattern_shape;
mod pattern_span;
mod pattern_stage;
mod pick_check;
mod placed_lines;
mod polygon_shape;
mod relation_edit;
#[cfg(test)]
mod relation_edit_tests;
mod relation_operands;
mod relation_preserve;
mod repeated_pair;
mod sketch3d_meta;
mod sketch3d_slice;
#[cfg(test)]
mod sketch3d_tool_tests;
mod sketch3d_wire;
mod split_places;
mod status_sizes;
#[cfg(test)]
mod status_sizes_tests;
#[cfg(test)]
pub(crate) mod test_pattern_support;
mod text_markup;
mod tool_arc;
#[cfg(test)]
mod tool_arc_tests;
mod tool_cartesian;
#[cfg(test)]
mod tool_cartesian_tests;
#[cfg(test)]
mod tool_chamfer_arc_tests;
mod tool_close_loop;
mod tool_direction;
mod tool_eval;
mod tool_fields;
#[cfg(test)]
mod tool_fillet_mirror_tests;
mod tool_format;
mod tool_frame;
mod tool_measures;
mod tool_meta;
mod tool_meta_ext;
mod tool_meta_inspect;
mod tool_modify;
mod tool_panel;
mod tool_place;
#[cfg(test)]
mod tool_point_tests;
mod tool_prompts;
mod tool_recipe;
mod tool_request;
mod tool_rotate;
mod tool_session;
mod tool_sizes;
mod tool_slice;
mod tool_spline_insert;
mod tool_steps;
mod tool_stretch;
mod transform_policy;
mod transform_stage;
mod wire;

pub use constraint_slice::SketchConstraintSlice;
pub use sketch3d_wire::SpatialHostGeometry;
pub use tool_eval::{SketchEvalContext, SketchEvalOutput};
pub use tool_recipe::SketchToolRecipe;
pub use tool_slice::SketchToolSlice;
pub use wire::SketchWireSession;

use oblikovati_command_core::{
    BindingError, CommandCatalog, CommandError, CommandRepl, CommandSlice, KeyboardRouter,
    ToolLaunchMode,
};
use serde::{Deserialize, Serialize};

/// Every user-facing 2D sketch geometry, modify, format, block, pattern, and project tool.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum SketchToolKind {
    Line,
    MidpointLine,
    Rectangle,
    CenterRectangle,
    ThreePointRectangle,
    ThreePointCenterRectangle,
    Circle,
    ThreePointCircle,
    TangentCircle,
    ThreePointArc,
    CenterPointArc,
    TangentArc,
    Point,
    Ellipse,
    Fillet,
    Chamfer,
    Trim,
    Extend,
    Split,
    Offset,
    Mirror,
    Move,
    Copy,
    Rotate,
    Scale,
    Stretch,
    Polygon,
    StraightSlot,
    SlotOverall,
    SlotCenterPoint,
    ArcSlot,
    SlotCenterPointArc,
    Spline,
    SplineControlVertex,
    BridgeCurve,
    Text,
    ProjectGeometry,
    AutoDimension,
    Centerline,
    Construction,
    CreateBlock,
    PlaceBlock,
    ExplodeBlock,
    RectangularPattern,
    CircularPattern,
    EquationCurve,
    Format,
    RegionProperties,
    Doctor,
    EditCoordinateSystem,
    SplineInsertPoint,
    CloseLoop,
}

impl SketchToolKind {
    /// Complete ordered catalog of all 52 2D sketch tools.
    pub const ALL: &'static [Self] = &[
        Self::Line,
        Self::MidpointLine,
        Self::Rectangle,
        Self::CenterRectangle,
        Self::ThreePointRectangle,
        Self::ThreePointCenterRectangle,
        Self::Circle,
        Self::ThreePointCircle,
        Self::TangentCircle,
        Self::ThreePointArc,
        Self::CenterPointArc,
        Self::TangentArc,
        Self::Point,
        Self::Ellipse,
        Self::Fillet,
        Self::Chamfer,
        Self::Trim,
        Self::Extend,
        Self::Split,
        Self::Offset,
        Self::Mirror,
        Self::Move,
        Self::Copy,
        Self::Rotate,
        Self::Scale,
        Self::Stretch,
        Self::Polygon,
        Self::StraightSlot,
        Self::SlotOverall,
        Self::SlotCenterPoint,
        Self::ArcSlot,
        Self::SlotCenterPointArc,
        Self::Spline,
        Self::SplineControlVertex,
        Self::BridgeCurve,
        Self::Text,
        Self::ProjectGeometry,
        Self::AutoDimension,
        Self::Centerline,
        Self::Construction,
        Self::CreateBlock,
        Self::PlaceBlock,
        Self::ExplodeBlock,
        Self::RectangularPattern,
        Self::CircularPattern,
        Self::EquationCurve,
        Self::Format,
        Self::RegionProperties,
        Self::Doctor,
        Self::EditCoordinateSystem,
        Self::SplineInsertPoint,
        Self::CloseLoop,
    ];
}

/// Every geometric and dimensional sketch constraint vertical slice.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum SketchConstraintKind {
    Coincident,
    Collinear,
    Concentric,
    Equal,
    Fix,
    Horizontal,
    Vertical,
    Parallel,
    Perpendicular,
    Tangent,
    Symmetric,
    Smooth,
    GeneralDimension,
}

impl SketchConstraintKind {
    /// Complete ordered catalog of all 13 sketch constraints and `GeneralDimension`.
    pub const ALL: &'static [Self] = &[
        Self::Coincident,
        Self::Collinear,
        Self::Concentric,
        Self::Equal,
        Self::Fix,
        Self::Horizontal,
        Self::Vertical,
        Self::Parallel,
        Self::Perpendicular,
        Self::Tangent,
        Self::Symmetric,
        Self::Smooth,
        Self::GeneralDimension,
    ];
}

impl SketchToolSlice {
    /// Register all 45 sketch tool slices and 13 constraint slices into a single [`CommandCatalog`].
    ///
    /// # Example
    /// ```no_run
    /// let mut catalog = oblikovati_command_core::CommandCatalog::default(); oblikovati_sketch::SketchToolSlice::register_slices(&mut catalog).unwrap();
    /// ```
    pub fn register_slices(catalog: &mut CommandCatalog) -> Result<(), CommandError> {
        register_sketch_slices(catalog)
    }

    /// Register interactive tool factories for all 45 sketch tools and 13 constraints on [`CommandRepl`].
    ///
    /// # Example
    /// ```no_run
    /// let mut repl = oblikovati_command_core::CommandRepl::new(oblikovati_command_core::CommandCatalog::default()); oblikovati_sketch::SketchToolSlice::register_tool_factories(&mut repl);
    /// ```
    pub fn register_tool_factories(repl: &mut CommandRepl) {
        register_sketch_tool_factories(repl);
    }

    /// Register all sketch tool and constraint bindable keyboard operations into [`KeyboardRouter`].
    ///
    /// # Example
    /// ```no_run
    /// let mut router = oblikovati_command_core::KeyboardRouter::default(); oblikovati_sketch::SketchToolSlice::register_bindings(&mut router).unwrap();
    /// ```
    pub fn register_bindings(router: &mut KeyboardRouter) -> Result<(), BindingError> {
        register_sketch_bindings(router)
    }

    /// Start an interactive 3D Sketch tool by canonical command ID or alias, if matched.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::ToolLaunchMode;
    /// use oblikovati_sketch::SketchToolSlice;
    /// assert!(SketchToolSlice::start_sketch3d_tool("LINE3D", ToolLaunchMode::Create).is_some());
    /// ```
    pub fn start_sketch3d_tool(
        command_id: &str,
        mode: ToolLaunchMode,
    ) -> Option<Box<dyn oblikovati_command_core::InteractiveTool>> {
        let trimmed = command_id.trim();
        for &kind in sketch3d_slice::Sketch3DCommandKind::ALL {
            let meta = sketch3d_meta::SKETCH3D_META[kind as usize];
            let matched = meta.id.eq_ignore_ascii_case(trimmed)
                || meta.alias.eq_ignore_ascii_case(trimmed)
                || meta
                    .keywords
                    .iter()
                    .any(|k| k.eq_ignore_ascii_case(trimmed));
            if matched {
                return Some(sketch3d_slice::Sketch3DCommandSlice::new_tool(kind, mode));
            }
        }
        None
    }
}

/// Register all 45 sketch tool slices and 13 constraint slices into a single [`CommandCatalog`].
///
/// # Example
/// ```no_run
/// let mut catalog = oblikovati_command_core::CommandCatalog::default(); oblikovati_sketch::SketchToolSlice::register_slices(&mut catalog).unwrap();
/// ```
pub fn register_sketch_slices(catalog: &mut CommandCatalog) -> Result<(), CommandError> {
    for &kind in SketchToolKind::ALL {
        catalog.register_slice(&SketchToolSlice::new(kind))?;
    }
    for &kind in SketchConstraintKind::ALL {
        catalog.register_slice(&SketchConstraintSlice::new(kind))?;
    }
    sketch3d_slice::Sketch3DCommandSlice::register_slices(catalog)?;
    Ok(())
}

/// Register interactive tool factories for all 45 sketch tools and 13 constraints on [`CommandRepl`].
///
/// # Example
/// ```no_run
/// # use oblikovati_command_core::{CommandCatalog, CommandRepl};
/// let mut repl = CommandRepl::new(CommandCatalog::new());
/// oblikovati_sketch::SketchToolSlice::register_tool_factories(&mut repl);
/// ```
pub fn register_sketch_tool_factories(repl: &mut CommandRepl) {
    for &kind in SketchToolKind::ALL {
        let slice = SketchToolSlice::new(kind);
        register_factory(slice, repl, move || {
            tool_slice::create_sketch_tool(kind, ToolLaunchMode::Create)
        });
    }
    for &kind in SketchConstraintKind::ALL {
        let slice = SketchConstraintSlice::new(kind);
        register_factory(slice, repl, move || {
            constraint_session::create_constraint_tool(kind, ToolLaunchMode::Create)
        });
    }
    sketch3d_slice::Sketch3DCommandSlice::register_tool_factories(repl);
}

/// Register all sketch tool and constraint bindable keyboard operations into [`KeyboardRouter`].
///
/// # Example
/// ```no_run
/// # use oblikovati_command_core::KeyboardRouter;
/// let mut router = KeyboardRouter::new();
/// let _ = oblikovati_sketch::SketchToolSlice::register_bindings(&mut router);
/// ```
pub fn register_sketch_bindings(router: &mut KeyboardRouter) -> Result<(), BindingError> {
    for &kind in SketchToolKind::ALL {
        router.register_slice(&SketchToolSlice::new(kind))?;
    }
    for &kind in SketchConstraintKind::ALL {
        router.register_slice(&SketchConstraintSlice::new(kind))?;
    }
    sketch3d_slice::Sketch3DCommandSlice::register_bindings(router)?;
    Ok(())
}

fn register_factory<S, F>(slice: S, repl: &mut CommandRepl, build: F)
where
    S: CommandSlice,
    F: Fn() -> Box<dyn oblikovati_command_core::InteractiveTool> + Send + Sync + 'static,
{
    if let Some(desc) = slice.command_descriptor().into_option() {
        repl.register_tool_factory(desc.id, build);
    }
}

// Names that only the tests use.
#[cfg(test)]
pub(crate) use constraint_slice::SketchConstraintRecipe;
