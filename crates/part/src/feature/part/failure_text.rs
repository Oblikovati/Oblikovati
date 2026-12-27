// SPDX-License-Identifier: GPL-2.0-only
//! The text of a failed feature, as the browser and the panels show it.
use super::PartFeatureFailure;
use std::fmt;

impl<Failure: fmt::Display> fmt::Display for PartFeatureFailure<Failure> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Datum(cause) | Self::Metadata(cause) => write!(f, "{cause}"),
            Self::Inputs(cause) => write!(f, "{cause}"),
            Self::SweepInput(cause) => write!(f, "{cause}"),
            Self::RevolveInput(cause) => write!(f, "{cause}"),
            Self::Kernel(cause) => write!(f, "{cause}"),
            Self::CoilInput(text)
            | Self::EmbossInput(text)
            | Self::RibInput(text)
            | Self::DecalInput(text)
            | Self::DerivedPartInput(text)
            | Self::ImportedModelInput(text)
            | Self::UnwrapInput(text)
            | Self::LoftInput(text)
            | Self::BodyReference(text)
            | Self::FilletInput(text)
            | Self::ChamferInput(text)
            | Self::HoleInput(text)
            | Self::DraftInput(text)
            | Self::ThreadInput(text)
            | Self::DeleteFaceInput(text)
            | Self::ReplaceFaceInput(text)
            | Self::DirectEditInput(text)
            | Self::SplitInput(text)
            | Self::StitchInput(text)
            | Self::SculptInput(text)
            | Self::SurfaceTrimInput(text)
            | Self::MarkInput(text)
            | Self::FinishInput(text)
            | Self::IMateInput(text)
            | Self::RuledSurfaceInput(text)
            | Self::ShellInput(text)
            | Self::SimplifyInput(text)
            | Self::MoveBodyInput(text)
            | Self::Unsupported(text) => f.write_str(text),
        }
    }
}

#[cfg(test)]
#[path = "failure_text_tests.rs"]
mod tests;
