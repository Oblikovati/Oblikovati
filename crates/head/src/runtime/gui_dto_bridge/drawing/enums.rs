// SPDX-License-Identifier: GPL-2.0-only
//! Bidirectional conversions for unit-variant Drawing view-model enums (#4308).

use crate::runtime::gui_dto_bridge::feature::bridge_enum;
use oblikovati_gui::declarative::view_models::drawing as gui;
use oblikovati_model::drawing as model;

bridge_enum!(model::DrawingArrowheadStyle => gui::GuiDrawingArrowheadStyle {
    ByStyle, Open, Blank, Closed, Filled, FilledHalf1, FilledHalf2,
    Flared, FlaredHalf1, FlaredHalf2, Circle, None, SmallDot, LargeDot,
    Oblique, Origin, ThickLine, Datum60Blank, Datum60Filled, Datum45Blank, Datum45Filled,
});
bridge_enum!(model::DrawingBreakStyle => gui::GuiDrawingBreakStyle { Rectangular, Structural });
bridge_enum!(model::DrawingBreakOrientation => gui::GuiDrawingBreakOrientation { Horizontal, Vertical });
bridge_enum!(model::DrawingBreakOutDepthMode => gui::GuiDrawingBreakOutDepthMode { FromPoint, ToSketch, ToHole, ThroughPart });
bridge_enum!(model::DetailFenceShape => gui::GuiDetailFenceShape { Circular, Rectangular });
bridge_enum!(model::DetailCutoutShape => gui::GuiDetailCutoutShape { Irregular, Smooth });
bridge_enum!(model::SectionDepthMode => gui::GuiSectionDepthMode { Full, Distance });
bridge_enum!(model::SectionMethod => gui::GuiSectionMethod { Projected, Aligned });
bridge_enum!(model::SectionCutEdges => gui::GuiSectionCutEdges { Smooth, Jagged });
bridge_enum!(model::SectionArrowheadStyle => gui::GuiSectionArrowheadStyle { ByStyle, Open, Closed, Filled, Circle, None });
bridge_enum!(model::DrawingOverlayLayer => gui::GuiDrawingOverlayLayer { AsOverlay, AsParts });
bridge_enum!(model::DrawingDimensionKind => gui::GuiDrawingDimensionKind {
    LinearHorizontal, LinearVertical, LinearAligned, LinearRotated, Radius,
});
bridge_enum!(model::DrawingTextAlignment => gui::GuiDrawingTextAlignment { Left, Center, Right });
bridge_enum!(model::DrawingToleranceMethod => gui::GuiDrawingToleranceMethod {
    Default, Basic, Reference, Symmetric, Deviation, LimitsStacked, LimitsLinear,
    Max, Min, LimitsFitsStacked, LimitsFitsLinear, LimitsFitsShowSize, LimitsFitsShowTolerance,
});
bridge_enum!(model::DrawingInspectionShape => gui::GuiDrawingInspectionShape { None, Rounded, Angular });
bridge_enum!(model::DrawingLinearUnit => gui::GuiDrawingLinearUnit { Millimeters, Inches, Centimeters, Meters });
bridge_enum!(model::DrawingOrdinateAxis => gui::GuiDrawingOrdinateAxis { Vertical, Horizontal });
bridge_enum!(model::TableDirection => gui::GuiTableDirection { TopDown, BottomUp });
bridge_enum!(model::TableHeadingPlacement => gui::GuiTableHeadingPlacement { Top, Bottom, None });
bridge_enum!(model::TableWrapDirection => gui::GuiTableWrapDirection { Left, Right });
bridge_enum!(model::TableAutoWrapMode => gui::GuiTableAutoWrapMode { MaximumRows, NumberOfSections });
bridge_enum!(model::TableJustification => gui::GuiTableJustification { Left, Center, Right });
bridge_enum!(model::TableUnitType => gui::GuiTableUnitType { Length, Angularity, Volume, Mass, Unitless });
bridge_enum!(model::TableNumberFormat => gui::GuiTableNumberFormat {
    FractionNotStacked, FractionHorizontal, FractionDiagonal, Decimal,
});
bridge_enum!(model::TableLengthUnit => gui::GuiTableLengthUnit {
    Inches, Millimeters, Centimeters, Meters, Feet, Yards, Miles, Microns,
});
bridge_enum!(model::TableDecimalMarker => gui::GuiTableDecimalMarker { Period, Comma });
