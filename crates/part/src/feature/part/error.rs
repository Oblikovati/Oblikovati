// SPDX-License-Identifier: GPL-2.0-only
use crate::feature::{
    FeatureId, FeatureReplayError, FeatureSequenceError, sketch_prism::SketchPrismError,
};
use std::{error::Error, fmt};
#[derive(Clone, Debug, PartialEq)]
pub enum PartFeatureProgramError {
    Cancelled {
        completed: usize,
    },
    Prism {
        feature: FeatureId,
        cause: SketchPrismError,
    },
    Sweep {
        feature: FeatureId,
        cause: Box<crate::feature::sketch_sweep::SketchSweepError>,
    },
    Loft {
        feature: FeatureId,
        cause: String,
    },
    Revolve {
        feature: FeatureId,
        cause: Box<crate::feature::sketch_revolve::SketchRevolveError>,
    },
    Coil {
        feature: FeatureId,
        cause: String,
    },
    Emboss {
        feature: FeatureId,
        cause: String,
    },
    Rib {
        feature: FeatureId,
        cause: String,
    },
    Decal {
        feature: FeatureId,
        cause: String,
    },
    Mark {
        feature: FeatureId,
        cause: String,
    },
    Sequence(FeatureSequenceError),
    Reads(FeatureReplayError),
}
impl fmt::Display for PartFeatureProgramError {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some((kind, feature, cause)) = self.string_cause() {
            return write!(output, "part {kind} {feature:?}: {cause}");
        }
        match self {
            Self::Cancelled { completed } => write!(
                output,
                "part replay cancelled after {completed} entries: expected a complete current generation"
            ),
            Self::Prism { feature, cause } => write!(output, "part feature {feature:?}: {cause}"),
            Self::Sweep { feature, cause } => write!(output, "part feature {feature:?}: {cause}"),
            Self::Revolve { feature, cause } => write!(output, "part Revolve {feature:?}: {cause}"),
            Self::Sequence(cause) => cause.fmt(output),
            Self::Reads(cause) => cause.fmt(output),
            _ => unreachable!("handled by string_cause"),
        }
    }
}

impl PartFeatureProgramError {
    fn string_cause(&self) -> Option<(&'static str, FeatureId, &str)> {
        match self {
            Self::Loft { feature, cause } => Some(("Loft", *feature, cause)),
            Self::Coil { feature, cause } => Some(("Coil", *feature, cause)),
            Self::Emboss { feature, cause } => Some(("Emboss", *feature, cause)),
            Self::Mark { feature, cause } => Some(("Mark", *feature, cause)),
            Self::Rib { feature, cause } => Some(("Rib", *feature, cause)),
            Self::Decal { feature, cause } => Some(("Decal", *feature, cause)),
            _ => None,
        }
    }
}
impl Error for PartFeatureProgramError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Cancelled { .. }
            | Self::Loft { .. }
            | Self::Coil { .. }
            | Self::Emboss { .. }
            | Self::Rib { .. }
            | Self::Decal { .. }
            | Self::Mark { .. } => None,
            Self::Prism { cause, .. } => Some(cause),
            Self::Sweep { cause, .. } => Some(cause.as_ref()),
            Self::Revolve { cause, .. } => Some(cause.as_ref()),
            Self::Sequence(cause) => Some(cause),
            Self::Reads(cause) => Some(cause),
        }
    }
}
