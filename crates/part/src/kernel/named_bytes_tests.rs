// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use martensite_tkernel::osd::{default_file_system, read_file_bytes};

fn kernel_reads(name: &str) -> Option<Vec<u8>> {
    read_file_bytes(&*default_file_system(), &name.into())
}

#[test]
fn each_name_gives_its_own_bytes_and_ends_with_the_reader() {
    let outer = with_named_bytes(b"outer", |outer| {
        with_named_bytes(b"inner", |inner| {
            assert_eq!(kernel_reads(inner).as_deref(), Some(b"inner".as_slice()));
        });
        assert_eq!(kernel_reads(outer).as_deref(), Some(b"outer".as_slice()));
        outer.to_owned()
    });
    assert_eq!(kernel_reads(&outer), None);
}
