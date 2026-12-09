// SPDX-License-Identifier: GPL-2.0-only
//! Standalone sandbox-safe Linux thumbnailer binary (`oblikovati-thumbnailer --size <px> <in> <out>`).
#![forbid(unsafe_code)]
#![allow(unused_crate_dependencies)]

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    std::process::exit(oblikovati_thumbnailer::run_cli(&args));
}
