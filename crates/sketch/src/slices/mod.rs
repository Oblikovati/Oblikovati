// SPDX-License-Identifier: GPL-2.0-only
//! Exhaustive registration and enums for all 45 2D sketch tools and 13 sketch constraints.

mod constraint_meta;
mod constraint_slice;
mod tool_eval;
mod tool_eval_ops;
mod tool_meta;
mod tool_meta_ext;
mod tool_panel;
mod tool_session;
mod tool_slice;

pub use constraint_slice::{SketchConstraintRecipe, SketchConstraintSlice};
pub use tool_eval::{SketchEvalContext, SketchEvalOutput, SketchToolRecipe};
pub use tool_slice::SketchToolSlice;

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
}

impl SketchToolKind {
    /// Complete ordered catalog of all 46 2D sketch tools.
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
    pub fn register_slices(catalog: &mut CommandCatalog) -> Result<(), CommandError> {
        register_sketch_slices(catalog)
    }

    /// Register interactive tool factories for all 45 sketch tools and 13 constraints on [`CommandRepl`].
    pub fn register_tool_factories(repl: &mut CommandRepl) {
        register_sketch_tool_factories(repl);
    }

    /// Register all sketch tool and constraint bindable keyboard operations into [`KeyboardRouter`].
    pub fn register_bindings(router: &mut KeyboardRouter) -> Result<(), BindingError> {
        register_sketch_bindings(router)
    }
}

/// Register all 45 sketch tool slices and 13 constraint slices into a single [`CommandCatalog`].
pub fn register_sketch_slices(catalog: &mut CommandCatalog) -> Result<(), CommandError> {
    for &kind in SketchToolKind::ALL {
        catalog.register_slice(&SketchToolSlice::new(kind))?;
    }
    for &kind in SketchConstraintKind::ALL {
        catalog.register_slice(&SketchConstraintSlice::new(kind))?;
    }
    Ok(())
}

/// Register interactive tool factories for all 45 sketch tools and 13 constraints on [`CommandRepl`].
pub fn register_sketch_tool_factories(repl: &mut CommandRepl) {
    for &kind in SketchToolKind::ALL {
        register_factory(SketchToolSlice::new(kind), repl);
    }
    for &kind in SketchConstraintKind::ALL {
        register_factory(SketchConstraintSlice::new(kind), repl);
    }
}

/// Register all sketch tool and constraint bindable keyboard operations into [`KeyboardRouter`].
pub fn register_sketch_bindings(router: &mut KeyboardRouter) -> Result<(), BindingError> {
    for &kind in SketchToolKind::ALL {
        router.register_slice(&SketchToolSlice::new(kind))?;
    }
    for &kind in SketchConstraintKind::ALL {
        router.register_slice(&SketchConstraintSlice::new(kind))?;
    }
    Ok(())
}

fn register_factory<S: CommandSlice + Copy + 'static>(slice: S, repl: &mut CommandRepl) {
    if let Some(desc) = slice.command_descriptor().into_option() {
        repl.register_tool_factory(desc.id, move || {
            slice
                .start_tool(ToolLaunchMode::Create)
                .into_option()
                .expect("sketch slice provides an InteractiveTool")
        });
    }
}
