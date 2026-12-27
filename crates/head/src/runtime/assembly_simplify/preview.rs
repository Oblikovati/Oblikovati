// SPDX-License-Identifier: GPL-2.0-only
//! The green envelopes in the view, with the lengths of their edges.

use super::{SimplifyWindow, SourcePart};
use crate::runtime::DesktopRuntime;
use oblikovati_gui::{GuiCommandState, GuiEnvelopeScope, GuiEnvelopeShape};
use oblikovati_workspace::DocumentFiles;

const GREEN: [f32; 4] = [0.2, 0.8, 0.3, 1.0];
pub(super) const MM: f64 = 10.0;

/// One envelope in the assembly, in centimeters.
pub(super) struct Envelope {
    sizes: [f64; 3],
    volume: f64,
    outline: Vec<[[f64; 3]; 2]>,
}

/// The word of the Simplify feature for a shape.
pub(super) const fn shape_word(shape: GuiEnvelopeShape) -> &'static str {
    match shape {
        GuiEnvelopeShape::OrthogonalBox => "orthogonalBox",
        GuiEnvelopeShape::OrientedBox => "orientedBox",
        GuiEnvelopeShape::OrientedCylinder => "orientedCylinder",
    }
}

/// The parts that each envelope goes around.
fn enveloped(window: &SimplifyWindow) -> Vec<Vec<&SourcePart>> {
    let kept = window.kept_parts();
    match window.draft.envelope {
        GuiEnvelopeScope::None => Vec::new(),
        _ if kept.is_empty() => Vec::new(),
        GuiEnvelopeScope::All => vec![kept],
        GuiEnvelopeScope::Parts => kept.into_iter().map(|part| vec![part]).collect(),
        GuiEnvelopeScope::Top => by_component(&kept),
    }
}

/// The parts of each component at the top; the parts of one component follow each other.
pub(super) fn by_component<'a>(parts: &[&'a SourcePart]) -> Vec<Vec<&'a SourcePart>> {
    let groups = parts.chunk_by(|a, b| a.path[0] == b.path[0]);
    groups.map(<[_]>::to_vec).collect()
}

impl SimplifyWindow {
    /// Only one envelope around all parts has sizes in the window.
    fn sized_envelope(&self) -> Option<&Envelope> {
        let is_one = self.draft.envelope == GuiEnvelopeScope::All;
        self.envelopes.first().filter(|_| is_one)
    }

    fn is_round(&self) -> bool {
        self.draft.shape == GuiEnvelopeShape::OrientedCylinder
    }

    pub(super) fn envelope_sizes(&self) -> Vec<(&'static str, String)> {
        let Some(one) = self.sized_envelope() else {
            return Vec::new();
        };
        let [a, b, c] = one.sizes.map(millimeters);
        let mut rows = match self.is_round() {
            true => vec![("Diameter", a), ("Height", c)],
            false => vec![("Edge A", a), ("Edge B", b), ("Edge C", c)],
        };
        rows.push(("Volume", format!("{:.3} mm^3", one.volume * MM.powi(3))));
        rows
    }
}

fn millimeters(length: f64) -> String {
    format!("{:.3} mm", length * MM)
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn envelopes_of(
        &mut self,
        window: &SimplifyWindow,
    ) -> Result<Vec<Envelope>, String> {
        let word = shape_word(window.draft.shape);
        let around = |group: Vec<&SourcePart>| {
            let paths: Vec<_> = group.iter().map(|part| part.path.as_slice()).collect();
            let found = self
                .workspace
                .envelope_around(window.assembly, &paths, word);
            let (sizes, volume, outline) = found.map_err(|cause| cause.to_string())?;
            Ok(Envelope {
                sizes,
                volume,
                outline,
            })
        };
        enveloped(window).into_iter().map(around).collect()
    }

    pub(super) fn draw_envelopes(&self, window: &SimplifyWindow, commands: &mut GuiCommandState) {
        for envelope in &window.envelopes {
            self.draw_lines(commands, GREEN, &envelope.outline);
        }
        if let Some(one) = window.sized_envelope().filter(|_| !window.is_round()) {
            self.label_edges(one, commands);
        }
    }

    /// One edge along each axis has its length beside it.
    fn label_edges(&self, envelope: &Envelope, commands: &mut GuiCommandState) {
        let extent = self.frame.pick.extent.unwrap_or_default();
        for (size, edge) in envelope.sizes.iter().zip(&envelope.outline) {
            let middle = std::array::from_fn(|i| 0.5 * (edge[0][i] + edge[1][i]));
            let pixel = self.current_camera.model_pixel(middle, extent);
            if let Ok(Some(pixel)) = pixel {
                let label = millimeters(*size);
                commands
                    .gizmo_lines
                    .push((vec![pixel, pixel], GREEN, label));
            }
        }
    }
}
