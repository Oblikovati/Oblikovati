// SPDX-License-Identifier: GPL-2.0-only
//! Wave 8D-5 unit tests for document metadata, lifecycle, file references, clients, HUD,
//! interference, CAD exchange, and `transaction.jumpTo` on [`crate::WorkspaceHost`].

mod lifecycle;

use crate::{MemoryDocumentFiles, Workspace, WorkspaceHost};
use oblikovati_api::{
    client::Caller,
    types::{
        ATTACHMENT_EMBEDDED, ATTACHMENT_GENERIC, ATTACHMENT_LINKED, DocumentInterestRecord,
        INTERESTED, Variant, VariantValue,
    },
    wire::*,
};
use oblikovati_foundation::SystemGuidSource;
use serde::{Serialize, de::DeserializeOwned};
use serde_json::json;

pub(super) fn call_ok<F: crate::DocumentFiles, Req: Serialize, Resp: DeserializeOwned>(
    host: &WorkspaceHost<'_, F>,
    method: &str,
    req: &Req,
) -> Resp {
    let raw = serde_json::to_vec(req).unwrap();
    let out = host
        .call(method, &raw)
        .unwrap_or_else(|e| panic!("{method} failed: {e}"));
    serde_json::from_slice(&out).unwrap_or_else(|e| {
        panic!(
            "{method} decode failed: {e} ({})",
            String::from_utf8_lossy(&out)
        )
    })
}

pub(super) fn temp_file(name: &str, contents: &[u8]) -> String {
    let path = std::env::temp_dir().join(format!("oblikovati_w8d5_{}_{name}", std::process::id()));
    std::fs::write(&path, contents).unwrap();
    path.to_string_lossy().into_owned()
}

#[test]
fn wave8d5_properties_interests_attachments_attributes_and_jump_to() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SystemGuidSource;
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.1.0");
    let doc: DocumentInfo = call_ok(
        &host,
        METHOD_DOCUMENTS_CREATE,
        &json!({"type": "part", "name": "MetaPart"}),
    );

    // Properties: set, get, list, missing error.
    let prop: PropertyResult = call_ok(
        &host,
        METHOD_DOCUMENTS_SET_PROPERTY,
        &SetPropertyArgs {
            document: doc.id,
            set: "User Defined Properties".into(),
            name: "MaterialCode".into(),
            value: Variant {
                value: VariantValue::String("AL6061".into()),
                unit: String::new(),
            },
        },
    );
    assert_eq!(prop.property.name, "MaterialCode");
    let got: PropertyResult = call_ok(
        &host,
        METHOD_DOCUMENTS_GET_PROPERTY,
        &GetPropertyArgs {
            document: doc.id,
            set: "User Defined Properties".into(),
            name: "MaterialCode".into(),
        },
    );
    assert_eq!(
        got.property.value.value,
        VariantValue::String("AL6061".into())
    );
    let listed: ListPropertiesResult = call_ok(
        &host,
        METHOD_DOCUMENTS_LIST_PROPERTIES,
        &ListPropertiesArgs { document: doc.id },
    );
    assert_eq!(listed.properties.unwrap().len(), 1);
    assert!(
        host.call(
            METHOD_DOCUMENTS_GET_PROPERTY,
            br#"{"set":"User Defined Properties","name":"Missing"}"#,
        )
        .is_err()
    );

    // Interests: add, has, list, remove, missing remove error.
    let _: OKResult = call_ok(
        &host,
        METHOD_DOCUMENTS_ADD_INTEREST,
        &AddDocumentInterestArgs {
            document: doc.id,
            interest: DocumentInterestRecord {
                client_id: "cam-addin".into(),
                name: "toolpaths".into(),
                interest_type: INTERESTED,
                data_version: 1,
                client_data: String::new(),
            },
        },
    );
    let has: HasDocumentInterestResult = call_ok(
        &host,
        METHOD_DOCUMENTS_HAS_INTEREST,
        &HasDocumentInterestArgs {
            document: doc.id,
            client: "cam-addin".into(),
        },
    );
    assert!(has.has_interest);
    let ints: ListDocumentInterestsResult = call_ok(
        &host,
        METHOD_DOCUMENTS_LIST_INTERESTS,
        &ListDocumentInterestsArgs { document: doc.id },
    );
    assert_eq!(ints.interests.unwrap().len(), 1);
    let _: OKResult = call_ok(
        &host,
        METHOD_DOCUMENTS_REMOVE_INTEREST,
        &RemoveDocumentInterestArgs {
            document: doc.id,
            client_id: "cam-addin".into(),
            name: "toolpaths".into(),
        },
    );
    assert!(
        host.call(
            METHOD_DOCUMENTS_REMOVE_INTEREST,
            br#"{"clientId":"cam-addin","name":"toolpaths"}"#,
        )
        .is_err()
    );

    // Attachments: generic, linked, embedded, list, remove.
    let src_path = temp_file("loads.csv", b"load,10\n");
    for (name, kind) in [
        ("notes", ATTACHMENT_GENERIC),
        ("linked", ATTACHMENT_LINKED),
        ("embedded", ATTACHMENT_EMBEDDED),
    ] {
        let info: AttachmentInfo = call_ok(
            &host,
            METHOD_DOCUMENTS_ADD_ATTACHMENT,
            &AddAttachmentArgs {
                document: doc.id,
                name: name.into(),
                kind,
                full_file_name: src_path.clone(),
            },
        );
        if kind == ATTACHMENT_EMBEDDED {
            assert!(!info.resource.is_empty());
        }
    }
    let atts: ListAttachmentsResult = call_ok(
        &host,
        METHOD_DOCUMENTS_LIST_ATTACHMENTS,
        &ListAttachmentsArgs { document: doc.id },
    );
    assert_eq!(atts.attachments.unwrap().len(), 3);
    let _: OKResult = call_ok(
        &host,
        METHOD_DOCUMENTS_REMOVE_ATTACHMENT,
        &RemoveAttachmentArgs {
            document: doc.id,
            name: "notes".into(),
        },
    );
    assert!(
        host.call(METHOD_DOCUMENTS_REMOVE_ATTACHMENT, br#"{"name":"missing"}"#)
            .is_err()
    );

    // Attributes: set (doc + target), get, list, listSets, find, delete single & set.
    let _: AttributeResult = call_ok(
        &host,
        METHOD_ATTRIBUTES_SET,
        &SetAttributeArgs {
            document: doc.id,
            set: "CAM".into(),
            name: "op".into(),
            target: String::new(),
            value: Variant {
                value: VariantValue::String("pocket".into()),
                unit: String::new(),
            },
        },
    );
    let _: AttributeResult = call_ok(
        &host,
        METHOD_ATTRIBUTES_SET,
        &SetAttributeArgs {
            document: doc.id,
            set: "CAM".into(),
            name: "finish".into(),
            target: "face:1".into(),
            value: Variant {
                value: VariantValue::Boolean(true),
                unit: String::new(),
            },
        },
    );
    let got_attr: AttributeResult = call_ok(
        &host,
        METHOD_ATTRIBUTES_GET,
        &GetAttributeArgs {
            document: doc.id,
            set: "CAM".into(),
            name: "op".into(),
            target: String::new(),
        },
    );
    assert!(got_attr.found);
    let sets: ListAttributeSetsResult = call_ok(
        &host,
        METHOD_ATTRIBUTES_LIST_SETS,
        &ListAttributeSetsArgs { document: doc.id },
    );
    assert_eq!(sets.sets.unwrap(), vec!["CAM".to_owned()]);
    let all_attrs: ListAttributesResult = call_ok(
        &host,
        METHOD_ATTRIBUTES_LIST,
        &ListAttributesArgs {
            document: doc.id,
            set: String::new(),
            target: String::new(),
            all_targets: true,
        },
    );
    assert_eq!(all_attrs.attributes.unwrap().len(), 2);
    let found: FindByAttributeResult = call_ok(
        &host,
        METHOD_ATTRIBUTES_FIND,
        &FindByAttributeArgs {
            set: "CAM".into(),
            name: String::new(),
        },
    );
    assert_eq!(found.matches.unwrap().len(), 2);
    assert!(host.call(METHOD_ATTRIBUTES_FIND, br#"{"set":""}"#).is_err());
    let del1: DeleteAttributeResult = call_ok(
        &host,
        METHOD_ATTRIBUTES_DELETE,
        &DeleteAttributeArgs {
            document: doc.id,
            set: "CAM".into(),
            name: "op".into(),
            target: String::new(),
        },
    );
    assert_eq!(del1.removed, 1);
    let del_set: DeleteAttributeResult = call_ok(
        &host,
        METHOD_ATTRIBUTES_DELETE,
        &DeleteAttributeArgs {
            document: doc.id,
            set: "CAM".into(),
            name: String::new(),
            target: "face:1".into(),
        },
    );
    assert_eq!(del_set.removed, 1);

    // transaction.jumpTo: jump back to 0, then forward to 2, then invalid position.
    let start: TransactionHistory = call_ok(
        &host,
        METHOD_TRANSACTION_JUMP_TO,
        &TransactionJumpToArgs {
            document: doc.id,
            position: 0,
        },
    );
    let steps = start.entries.unwrap().len();
    assert!(start.position == 0 && steps >= 2, "{steps} steps to redo");
    let second: TransactionHistory = call_ok(
        &host,
        METHOD_TRANSACTION_JUMP_TO,
        &TransactionJumpToArgs {
            document: doc.id,
            position: 2,
        },
    );
    assert_eq!(second.position, 2);
    assert!(
        host.call(METHOD_TRANSACTION_JUMP_TO, br#"{"position":999}"#)
            .is_err()
    );
}
