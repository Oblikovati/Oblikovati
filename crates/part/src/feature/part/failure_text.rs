// SPDX-License-Identifier: GPL-2.0-only
//! The text of a failed feature, as the browser and the panels show it.
use super::PartFeatureFailure;
use std::fmt;

impl<Failure: fmt::Display> fmt::Display for PartFeatureFailure<Failure> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(text) = self.text_message() {
            return f.write_str(text);
        }
        match self {
            Self::Datum(cause) | Self::Metadata(cause) => write!(f, "{cause}"),
            Self::Inputs(cause) => write!(f, "{cause}"),
            Self::SweepInput(cause) => write!(f, "{cause}"),
            Self::RevolveInput(cause) => write!(f, "{cause}"),
            Self::Kernel(cause) => write!(f, "{cause}"),
            _ => unreachable!("handled by text_message"),
        }
    }
}

impl<Failure> PartFeatureFailure<Failure> {
    fn text_message(&self) -> Option<&str> {
        self.sketch_or_body_text()
            .or_else(|| self.modify_or_surface_text())
    }

    fn sketch_or_body_text(&self) -> Option<&str> {
        match self {
            Self::CoilInput(t)
            | Self::EmbossInput(t)
            | Self::RibInput(t)
            | Self::DecalInput(t)
            | Self::DerivedPartInput(t)
            | Self::ImportedModelInput(t)
            | Self::UnwrapInput(t)
            | Self::LoftInput(t)
            | Self::BodyReference(t)
            | Self::FilletInput(t)
            | Self::ChamferInput(t)
            | Self::HoleInput(t)
            | Self::DraftInput(t)
            | Self::ThreadInput(t) => Some(t),
            _ => None,
        }
    }

    fn modify_or_surface_text(&self) -> Option<&str> {
        match self {
            Self::DeleteFaceInput(t)
            | Self::ReplaceFaceInput(t)
            | Self::DirectEditInput(t)
            | Self::SplitInput(t)
            | Self::StitchInput(t)
            | Self::SculptInput(t)
            | Self::SurfaceTrimInput(t)
            | Self::MarkInput(t)
            | Self::FinishInput(t)
            | Self::IMateInput(t)
            | Self::RuledSurfaceInput(t)
            | Self::ShellInput(t)
            | Self::SimplifyInput(t)
            | Self::MoveBodyInput(t)
            | Self::Unsupported(t) => Some(t),
            _ => None,
        }
    }
}

#[cfg(test)]
#[path = "failure_text_tests.rs"]
mod tests;
