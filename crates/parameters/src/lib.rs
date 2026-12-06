// SPDX-License-Identifier: GPL-2.0-only
//! Oblikovati Parameters Bounded Context: `ParameterSheet` aggregate root, expressions,
//! ISO fits, private `.opd` parameter/unit section codec, wire handlers, and `Manage.Parameters` slice.

mod codec;
mod expression;
mod fits;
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
pub use fits::{FitBand, FitError, fit_band};
pub use parameter::{
    CollectionSettings, CustomPropertyFormat, DerivedTable, DerivedTableHealth,
    DimensionExpressionContext, ParameterAnnotations, ParameterBatchError, ParameterCollection,
    ParameterError, ParameterFailure, ParameterGroup, ParameterHealth, ParameterReads,
    ParameterState, ParameterValue, StandardToleranceRow,
};
pub use slice::ManageParametersSlice;
pub use vocabulary::ParameterVocabulary;
pub use wire::ParameterWireService;
