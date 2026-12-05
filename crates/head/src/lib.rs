// SPDX-License-Identifier: GPL-2.0-only
//! Thin desktop composition root (`oblikovati-head`): zero modeling logic, zero `martensite-*`
//! imports, zero `DesktopOwner` god-object (T10 #4273).

mod accessibility;
mod arguments;
mod display_host;

pub use accessibility::build_accessibility_tree;
pub use arguments::{HeadCommand, HeadOptions, parse_arguments};
pub use display_host::DesktopHost;
