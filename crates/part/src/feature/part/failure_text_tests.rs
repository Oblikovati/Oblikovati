// SPDX-License-Identifier: GPL-2.0-only
use super::PartFeatureFailure as Failure;

/// The debug text put the name of a variant and escaped quotation marks in front of the user.
#[test]
fn a_failure_shows_only_its_message() {
    let message = r#"edge "7": expected a straight edge"#;
    let kernel: Failure<String> = Failure::Kernel(message.into());
    assert_eq!(kernel.to_string(), message);
    let input: Failure<String> = Failure::DraftInput(message.into());
    assert_eq!(input.to_string(), message);
}
