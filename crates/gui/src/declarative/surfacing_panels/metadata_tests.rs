// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for surfacing panel metadata lookup tables.

use super::*;

#[test]
fn metadata_tables_match_enum_discriminant_order_and_entry_builder() {
    for &kind in K::ALL {
        let row = lookup_row(kind);
        assert_eq!(row.kind, kind);
        let built = entry(row.kind, row.command_id, row.title, row.prompt);
        assert_eq!(built.command_id, row.command_id);
        assert_eq!(built.title, row.title);
        assert_eq!(built.prompt, row.prompt);
    }
}
