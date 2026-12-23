// SPDX-License-Identifier: GPL-2.0-only
//! The command line uses the parameters of the live part, and a panel value keeps its kind.

use crate::panel_values::{choice_value, text_value};
use crate::{MemoryDocumentFiles, Workspace};
use oblikovati_command_core::PanelValue;

#[derive(Default)]
struct ReplTestGuids(u64);

impl oblikovati_foundation::GuidSource for ReplTestGuids {
    fn generate(
        &mut self,
    ) -> Result<oblikovati_foundation::DocumentGuid, oblikovati_foundation::IdentityTransitionError>
    {
        self.0 += 1;
        let hex = format!("00000000-0000-4000-8000-{:012x}", self.0);
        let guid = hex.parse().unwrap();
        Ok(guid)
    }
}

#[test]
fn workspace_repl_mut_refreshes_live_part_tool_factories() {
    use oblikovati_api::wire::SubmitCommandLineArgs;
    use oblikovati_foundation::DocumentKind;
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = ReplTestGuids::default();
    let doc_id = ws
        .create_document(DocumentKind::Part, "ReplPart", "0.170.0", &mut guids)
        .unwrap();
    ws.edit_part(doc_id, "AddParam", |doc| {
        doc.add_user_parameter("my_depth", "25 mm")?;
        Ok(())
    })
    .unwrap();
    let res = ws.repl_mut().submit(&SubmitCommandLineArgs {
        line: "EXTRUDE".into(),
    });
    assert!(res.error.is_empty(), "{res:?}");
    let edit = ws.edit_active_tool_field("distance", PanelValue::Expression("my_depth".into()));
    assert!(edit.error.is_empty(), "{edit:?}");
}

#[test]
fn a_value_of_another_kind_is_not_read() {
    let fields = std::collections::BTreeMap::from([
        ("mode".to_owned(), PanelValue::Choice("Join".into())),
        ("name".to_owned(), PanelValue::Text("Lid".into())),
    ]);
    assert_eq!(choice_value(&fields, "mode"), Some("Join"));
    assert_eq!(text_value(&fields, "name").as_deref(), Some("Lid"));
    assert_eq!(choice_value(&fields, "name"), None);
    assert_eq!(text_value(&fields, "missing"), None);
}
