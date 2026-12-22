// SPDX-License-Identifier: GPL-2.0-only
//! Shared Oblikovati foundation: typed IDs, document identity, quantities, units,
//! document metadata collections, diagnostics, and polymorphic `Document` / `EditHistory<D>`.

mod allocation;
mod application_prompts;
mod attachment;
mod attribute;
mod clock;
mod datum_ref;
mod datum_refs;
mod dependency;
mod diagnostic_shader;
mod diagnostics;
mod document;
mod enclosure;
mod evaluation;
mod exact_bindings;
mod fits;
mod guid;
mod identity;
mod ids;
mod interest;
mod metadata_value;
mod named_view;
mod property;
mod quantity;
mod resource;
mod tolerance_format;
#[cfg(test)]
mod tolerance_format_tests;
mod tolerances;
mod ui_scale;
mod units;
mod vec3;

#[cfg(test)]
mod application_prompts_tests;
#[cfg(test)]
mod datum_ref_tests;
#[cfg(test)]
mod document_tests;
#[cfg(test)]
mod ids_tests;
#[cfg(test)]
mod ui_scale_tests;

pub use allocation::{RecipeIdAllocator, RecipeIdError};
pub use application_prompts::{ApplicationPrompt, PromptFrequency, PromptPreferences};
pub use attachment::{
    AttachmentContents, AttachmentError, AttachmentStatus, DocumentAttachments,
    ExternalAttachmentFiles, FileAttachment, ResolvedAttachmentSource,
};
pub use attribute::{
    AttributeAnchor, AttributeError, AttributeMatch, AttributeTarget, DocumentAttributes,
    ObjectAttribute, ObjectAttributeSet,
};
pub use clock::{Instant, system_time_now};
pub use datum_ref::{DATUM_REF_V2_PREFIX, DatumReference};
pub use datum_refs::{
    DatumFeatureId, DocumentSketchId, FeatureReadFootprint, FeatureReadKey, SharedCause,
    SketchConstraintId, SketchLocalEntityId, WorkAxisReference, WorkPlaneFaceReference,
    WorkPlaneOrigin, WorkPlaneReference, WorkPointReference,
};
pub use dependency::{DependencyError, DependencyGraph};
pub use diagnostic_shader::{
    ClayAoConfig, CurvatureColorConfig, DiagnosticShader, DiagnosticShaderMode, DraftAngleConfig,
    DraftAngleSample, DraftClassification, IsophoteConfig, LightTunnelConfig, OrientationConfig,
    ZebraColorScheme, ZebraDirection, ZebraShaderConfig,
};
pub use diagnostics::{Defect, Diagnostic, DomainError, Severity};
pub use document::{
    CheckpointId, Document, DocumentBase, DocumentKind, DocumentMetadata, EditHistory,
};
pub use enclosure::Enclosure;
pub use evaluation::{
    EvaluationScope, EvaluationTransition, HasEvaluationScope, PreparedCandidateSeal,
    PreparedChoice, PreparedMapped, PreparedPublication, PreparedValue, PublicationToken,
    SealedCandidate,
};
pub use exact_bindings::{ExactReferenceBindings, PreparedExactReferenceBindings};
pub use fits::{FitBand, FitError};
pub use guid::{DocumentGuid, DocumentGuidError, SketchReferenceUuid};
pub use identity::{
    DerivedReferenceName, DocumentIdentityIndex, DocumentSaveError, DocumentSaveTarget,
    FileIdentity, FileIdentityRecord, GuidSource, IdentityRecordError, IdentityRegistration,
    IdentityRegistrationError, IdentityTransitionError, OCCURRENCE_REF_V1_PREFIX, OccurrencePath,
    OccurrenceReference, RecipeDigest, ReferenceEnvelope, ReferenceEnvelopeError, ReferenceScheme,
    SemanticReferenceName, SystemGuidSource, topology_reference_document,
};
pub use ids::{
    BodyKey, DocumentId, EdgeKey, FaceKey, FeatureId, OccurrenceId, ParameterId, ProvenanceRecord,
    ReferenceKey, SketchEntityId, SketchId, VertexKey,
};
pub use interest::{DocumentInterests, InterestError};
pub use metadata_value::{
    normalize as normalize_metadata_value, same as same_metadata_value,
    validate as validate_metadata_value,
};
pub use named_view::{NamedViewCamera, NamedViews};
pub use property::{
    DESIGN_TRACKING, DOCUMENT_SUMMARY, DocumentProperties, DocumentProperty, DocumentPropertySet,
    PropertyError, SUMMARY_INFORMATION, USER_DEFINED,
};
pub use quantity::{Dimension, Quantity, QuantityError};
pub use resource::{DocumentResource, ResourceContents};
pub use tolerance_format::{StandardToleranceRow, ToleranceFormat};
pub use tolerances::{ANGULAR_TOLERANCE_RAD, LENGTH_TOLERANCE_CM};
pub use ui_scale::UiScaleOptions;
pub use units::{
    AngleFormat, DisplayOptions, UnitError, UnitsOfMeasure, angle_ticks, category_name,
    convert_value, format_fixed_decimal, format_fraction, format_with_unit, numeric_prefix_len,
    parse_category, unit_category,
};
pub use vec3::Vec3;
