// SPDX-License-Identifier: GPL-2.0-only
//! Headless Command Bar / Command Window engine (ADR-0037).
mod parser;
mod scrollback;
mod state;
mod vocab_env;
mod vocab_part;
mod vocab_sketch;
mod vocab_surfacing;
mod vocabulary;
mod working_frame;

pub use parser::{
    CommandCoord, CommandToken, match_keyword, parse_coord, parse_distance, tokenize_line,
};
pub use scrollback::{CommandLineEntry, CommandScrollback, CommandSeverity};
pub use state::CommandWindowState;
pub use vocabulary::{CommandCategory, CommandContext, CommandSpec, CommandVocabulary};
pub(crate) use working_frame::WorkingFrame;

#[cfg(test)]
mod tests;
