// SPDX-License-Identifier: GPL-2.0-only
//! Context-aware shortcut scoping and multi-key chord sequence matching.
use oblikovati_foundation::Instant;
use std::time::Duration;

use crate::cmdline::CommandContext;

/// Authoring context used to scope keyboard shortcuts and multi-key chords.
pub type KeymapContext = CommandContext;

/// Result of feeding one key into `ChordSequenceMatcher`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChordMatchOutcome {
    /// No multi-key sequence matched the current key; caller should handle normally.
    NoMatch,
    /// Valid prefix buffered while waiting for the next key (e.g. `"C"` for `"CO"`).
    Prefix(String),
    /// Completed multi-key chord sequence resolved to an action ID.
    Matched { sequence: String, action_id: String },
}

/// Default inactivity timeout before a buffered multi-key chord prefix resets.
pub const DEFAULT_CHORD_TIMEOUT: Duration = Duration::from_millis(1200);

/// Curated multi-key shortcode sequences (e.g. `CO`, `TR`, `EX`, `MI`, `RO`, `SC`).
const CURATED_SEQUENCES: &[(&str, KeymapContext, &str)] = &[
    ("CO", KeymapContext::Sketch2D, "Sketch.Copy"),
    ("CP", KeymapContext::Sketch2D, "Sketch.Copy"),
    ("TR", KeymapContext::Sketch2D, "Sketch.Trim"),
    ("EX", KeymapContext::Sketch2D, "Sketch.Extend"),
    ("MI", KeymapContext::Sketch2D, "Sketch.Mirror"),
    ("RO", KeymapContext::Sketch2D, "Sketch.Rotate"),
    ("SC", KeymapContext::Sketch2D, "Sketch.Scale"),
    ("BR", KeymapContext::Sketch2D, "Sketch.Split"),
    ("PO", KeymapContext::Sketch2D, "Sketch.Point"),
    ("EL", KeymapContext::Sketch2D, "Sketch.Ellipse"),
    ("CHA", KeymapContext::Sketch2D, "Sketch.Chamfer"),
    ("REC", KeymapContext::Sketch2D, "Sketch.Rectangle"),
    ("DIM", KeymapContext::Sketch2D, "Sketch.Dimension"),
    ("EXT", KeymapContext::Part, "Create.Extrude"),
    ("REV", KeymapContext::Part, "Create.Revolve"),
    ("SW", KeymapContext::Part, "Create.Sweep"),
    ("ZE", KeymapContext::Global, "View.ZoomAll"),
];

/// Stateful buffer for multi-key chord sequences with timeout and context precedence.
#[derive(Clone, Debug)]
pub struct ChordSequenceMatcher {
    buffer: String,
    last_input: Option<Instant>,
    timeout: Duration,
}

impl Default for ChordSequenceMatcher {
    fn default() -> Self {
        Self::new(DEFAULT_CHORD_TIMEOUT)
    }
}

impl ChordSequenceMatcher {
    /// Create a sequence matcher with a custom timeout; example: `ChordSequenceMatcher::new(Duration::from_millis(800))`.
    pub fn new(timeout: Duration) -> Self {
        Self {
            buffer: String::new(),
            last_input: None,
            timeout,
        }
    }

    /// Return the currently buffered chord prefix, or `""` when idle.
    pub fn prefix(&self) -> &str {
        &self.buffer
    }

    /// Clear any buffered prefix; example: `matcher.reset()` on Escape or focus loss.
    pub fn reset(&mut self) {
        self.buffer.clear();
        self.last_input = None;
    }

    /// Expire the buffered prefix if `now` is past the timeout; returns true if cleared.
    pub fn expire_if_needed(&mut self, now: Instant) -> bool {
        if let Some(last) = self.last_input
            && now.saturating_duration_since(last) > self.timeout
            && !self.buffer.is_empty()
        {
            self.reset();
            return true;
        }
        false
    }

    /// Push one ASCII alphanumeric key into the sequence matcher under `context`.
    pub fn push_key(
        &mut self,
        key: char,
        context: KeymapContext,
        now: Instant,
    ) -> ChordMatchOutcome {
        self.expire_if_needed(now);
        if !key.is_ascii_alphanumeric() {
            self.reset();
            return ChordMatchOutcome::NoMatch;
        }
        self.buffer.push(key.to_ascii_uppercase());
        self.last_input = Some(now);
        self.evaluate(context)
    }

    fn evaluate(&mut self, context: KeymapContext) -> ChordMatchOutcome {
        let mut exact_context: Option<&str> = None;
        let mut exact_global: Option<&str> = None;
        let mut has_longer_prefix = false;
        for &(seq, seq_ctx, action_id) in CURATED_SEQUENCES {
            if seq_ctx != context && seq_ctx != KeymapContext::Global {
                continue;
            }
            if seq == self.buffer {
                if seq_ctx == context {
                    exact_context = Some(action_id);
                } else {
                    exact_global = Some(action_id);
                }
            } else if seq.starts_with(&self.buffer) {
                has_longer_prefix = true;
            }
        }
        if let Some(action_id) = exact_context.or(exact_global)
            && !has_longer_prefix
        {
            let sequence = std::mem::take(&mut self.buffer);
            self.last_input = None;
            return ChordMatchOutcome::Matched {
                sequence,
                action_id: action_id.to_owned(),
            };
        }
        if has_longer_prefix || exact_context.is_some() || exact_global.is_some() {
            return ChordMatchOutcome::Prefix(self.buffer.clone());
        }
        self.reset();
        ChordMatchOutcome::NoMatch
    }
}
