// SPDX-License-Identifier: GPL-2.0-only
//! Member table grid and row menu for iPart Author.
use crate::declarative::view_models::ipart::{
    GuiIpartColumnKind as IpartColumnKind, GuiIpartFactory as IpartFactory, IPART_COMPUTE,
    IPART_SUPPRESS,
};
use imgui::{MouseButton, TableColumnFlags, TableFlags, Ui};

pub(super) fn draw_member_table(ui: &Ui, draft: &mut IpartFactory) {
    let column_count = 2 + draft.columns.len();
    let flags =
        TableFlags::BORDERS | TableFlags::ROW_BG | TableFlags::SCROLL_X | TableFlags::SCROLL_Y;
    let Some(_table) =
        ui.begin_table_with_sizing("##ipart-member-table", column_count, flags, [0., 180.], 0.)
    else {
        return;
    };
    ui.table_setup_column_with(imgui::TableColumnSetup {
        name: "Member",
        flags: TableColumnFlags::WIDTH_FIXED,
        init_width_or_weight: 160.,
        user_id: Default::default(),
    });
    ui.table_setup_column_with(imgui::TableColumnSetup {
        name: "Part Number",
        flags: TableColumnFlags::WIDTH_FIXED,
        init_width_or_weight: 160.,
        user_id: Default::default(),
    });
    for col in &draft.columns {
        ui.table_setup_column_with(imgui::TableColumnSetup {
            name: col.header.as_str(),
            flags: TableColumnFlags::WIDTH_FIXED,
            init_width_or_weight: 120.,
            user_id: Default::default(),
        });
    }
    ui.table_headers_row();

    let mut insert_after: Option<u64> = None;
    let mut delete_id: Option<u64> = None;
    let member_count = draft.members.len();
    let columns = draft.columns.clone();

    for member in &mut draft.members {
        ui.table_next_row();
        ui.table_next_column();
        let _row_id = ui.push_id(format!("row-{}", member.id));
        let popup_id = format!("##ipart-row-menu-{}", member.id);
        let row_label = format!("{}##member-row-{}", member.member_name, member.id);
        ui.selectable_config(&row_label)
            .selected(member.id == draft.active_member)
            .build();
        if ui.is_item_hovered() && ui.is_mouse_clicked(MouseButton::Right) {
            ui.open_popup(&popup_id);
        }
        if let Some(_popup) = ui.begin_popup(&popup_id) {
            if ui.menu_item("Insert Row") {
                insert_after = Some(member.id);
            }
            if member_count > 1 && ui.menu_item("Delete Row") {
                delete_id = Some(member.id);
            }
        }

        ui.table_next_column();
        ui.text(&member.part_number);

        for col in &columns {
            ui.table_next_column();
            let _col_id = ui.push_id(&col.id);
            match &col.kind {
                IpartColumnKind::Suppression { .. } => {
                    let current = member
                        .values
                        .get(&col.id)
                        .cloned()
                        .unwrap_or_else(|| IPART_COMPUTE.to_owned());
                    ui.set_next_item_width(-1.);
                    if let Some(_combo) = ui.begin_combo("##sup-cell", &current) {
                        for state in [IPART_COMPUTE, IPART_SUPPRESS] {
                            if ui
                                .selectable_config(state)
                                .selected(current == state)
                                .build()
                            {
                                member.values.insert(col.id.clone(), state.to_owned());
                            }
                        }
                    }
                }
                IpartColumnKind::Parameter { .. }
                | IpartColumnKind::Property { .. }
                | IpartColumnKind::Other { .. } => {
                    let entry = member.values.entry(col.id.clone()).or_default();
                    ui.set_next_item_width(-1.);
                    ui.input_text("##val-cell", entry).build();
                }
            }
        }
    }

    if let Some(source_id) = insert_after {
        draft.insert_row(Some(source_id));
    }
    if let Some(id) = delete_id {
        draft.delete_row(id);
    }
}
