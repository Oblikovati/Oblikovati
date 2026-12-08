// SPDX-License-Identifier: GPL-2.0-only

use super::*;

#[test]
fn size_checks_refuse_unrepresentable_payloads_without_allocating_them() {
    assert_eq!(encoded_payload_length(0), Ok(0));
    assert_eq!(encoded_payload_length(1024), Ok(1024));
    assert!(encoded_payload_length(usize::MAX).is_err());
    if let Ok(too_large) = usize::try_from(u64::from(u32::MAX) + 1) {
        assert!(encoded_payload_length(too_large).is_err());
    }
}
