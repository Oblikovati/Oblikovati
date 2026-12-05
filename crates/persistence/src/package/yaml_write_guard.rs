// SPDX-License-Identifier: GPL-2.0-only
//! Transitional strangler re-export of `oblikovati-storage` YAML merge-key write guard.

pub(crate) use oblikovati_storage::{reject_ambiguous_merge_keys, reject_ambiguous_merge_value};
