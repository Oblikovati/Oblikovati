// SPDX-License-Identifier: GPL-2.0-only
//! Oblikovati Parameters Bounded Context: `ParameterSheet` aggregate root, expressions,
//! ISO fits, private `.opd` parameter/unit section codec, wire handlers, and `Manage.Parameters` slice.

mod codec;
mod expression;
mod parameter;
mod slice;
mod vocabulary;
mod wire;

/// Document-owned parameter aggregate keyed by allocated recipe `u64` IDs.
pub type ParameterSheet = parameter::ParameterCollection<u64>;

pub use codec::{ParameterCodec, RestoredParameters};
pub use expression::{
    BoundExpression, ConditionalValue, Expression, ExpressionError, conditional_expression,
};
pub use oblikovati_foundation::{FitBand, FitError};

/// Resolve a supported ISO 286 fit band in millimetres.
pub fn fit_band(nominal_mm: f64, class: &str) -> Result<FitBand, FitError> {
    oblikovati_foundation::ToleranceFormat::fit_band(nominal_mm, class)
}
pub use parameter::{
    CollectionSettings, CustomPropertyFormat, DerivedTable, DerivedTableHealth,
    DimensionExpressionContext, ParameterAnnotations, ParameterBatchError, ParameterCollection,
    ParameterError, ParameterFailure, ParameterGroup, ParameterHealth, ParameterReads,
    ParameterState, ParameterValue, StandardToleranceRow,
};
pub use slice::ManageParametersSlice;
pub use vocabulary::ParameterVocabulary;
pub use wire::ParameterWireService;
