//! The screen: collections sidebar, document table, JSON document editor —
//! the Compass layout for a docslite database file.

use rune::{El, ScrollSpec, col, el, row, text};
use rune_kit::shell::{SidebarRow, SidebarSection};
use rune_kit::{
    Button, ButtonVariant, Cell, CodeEditor, ControlSize, Dialog, Kit, Table, TableColumn,
    TextInput,
};
use serde_json::Value;

use crate::model;
use crate::state::State;

/// Small pane/sidebar heading.
fn pane_label(label: &'static str, k: &Kit) -> El {
    text(label).font(k.ty.small_medium).color(k.c.text_muted)
}

fn top_bar(s: &State, k: &Kit) -> El {
    let db_name = s
        .db_path
        .as_ref()
        .and_then(|p| p.file_name())
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "No database".to_string());
    let subtitle = s
        .db_path
        .as_ref()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| "Open a .docslite or .json file".to_string());

    let small = |label: &'static str| {
        Button::new(label)
            .variant(ButtonVariant::Ghost)
            .control_size(ControlSize::Small)
            .build(k)
    };

    row()
        .w_full()
        .items_center()
        .gap(8.0)
        .child(
            Button::new(if s.sidebar_open { "‹" } else { "›" })
                .variant(ButtonVariant::Ghost)
                .control_size(ControlSize::Small)
                .on_press(|s: &mut State| s.toggle_sidebar())
                .build(k)
                .key("sidebar-toggle"),
        )
        .child(
            col()
                .gap(1.0)
                .child(
                    text("Docslite Desktop")
                        .font(k.ty.body_medium)
                        .color(k.c.text_base),
                )
                .child(text(subtitle).font(k.ty.caption()).color(k.c.text_muted)),
        )
        .child(el().grow(1.0))
        .child(text(db_name).font(k.ty.caption()).color(k.c.text_faint))
        .child(
            Button::new(s.theme.label())
                .variant(ButtonVariant::Ghost)
                .control_size(ControlSize::Small)
                .on_press(|s: &mut State| s.theme = s.theme.cycle())
                .build(k)
                .key("tb-theme"),
        )
        .child(
            small("Open…")
                .on_press(|s: &mut State| s.open_prompting())
                .key("tb-open"),
        )
        .child(
            small("New DB…")
                .on_press(|s: &mut State| s.new_db_prompting())
                .key("tb-newdb"),
        )
        .child(
            Button::new("Refresh")
                .variant(ButtonVariant::Ghost)
                .control_size(ControlSize::Small)
                .on_press(|s: &mut State| s.reload_collections())
                .build(k)
                .key("tb-refresh"),
        )
}

fn collection_row(s: &State, i: usize, k: &Kit) -> El {
    let (name, count) = s.collections[i].clone();
    let key = format!("coll-{name}");
    SidebarRow::new(name.clone())
        .detail(count.to_string())
        .selected(s.current_collection.as_deref() == Some(name.as_str()))
        .on_select(move |s: &mut State, _| {
            let name = name.clone();
            s.select_collection(&name);
        })
        .build(k)
        .key(key)
}

fn sidebar(s: &State, k: &Kit) -> El {
    let mut sections = Vec::new();

    // DATABASE section: file facts.
    let db_rows: Vec<El> = {
        let mut v = Vec::new();
        if let Some(path) = &s.db_path {
            v.push(
                text(path.display().to_string())
                    .font(k.ty.caption())
                    .color(k.c.text_faint)
                    .px(8.0),
            );
        }
        let total: usize = s.collections.iter().map(|(_, c)| c).sum();
        v.push(
            text(format!(
                "{} collections · {} documents",
                s.collections.len(),
                total
            ))
            .font(k.ty.caption())
            .color(k.c.text_faint)
            .px(8.0),
        );
        v
    };
    sections.push(SidebarSection::new("Database").rows(db_rows).build(k));

    // COLLECTIONS section.
    if s.collections.is_empty() {
        sections.push(
            SidebarSection::new("Collections")
                .row(
                    text(if s.db.is_some() {
                        "No collections yet — insert a document."
                    } else {
                        "Open a database to see collections."
                    })
                    .font(k.ty.caption())
                    .color(k.c.text_faint)
                    .px(8.0),
                )
                .build(k),
        );
    } else {
        let rows: Vec<El> = (0..s.collections.len())
            .map(|i| collection_row(s, i, k))
            .collect();
        sections.push(
            SidebarSection::new("Collections")
                .count(s.collections.len())
                .rows(rows)
                .build(k),
        );
    }

    col()
        .w(230.0)
        .h_full()
        .min_h(0.0)
        .gap(8.0)
        .child(
            row()
                .w_full()
                .items_center()
                .child(pane_label("DATABASE", k))
                .child(el().grow(1.0))
                .child(
                    Button::new("New doc")
                        .variant(ButtonVariant::Ghost)
                        .control_size(ControlSize::Small)
                        .on_press(|s: &mut State| s.new_doc())
                        .build(k)
                        .key("new-doc"),
                ),
        )
        .child(
            el().grow(1.0)
                .min_h(0.0)
                .w_full()
                .scroll(ScrollSpec::default())
                .gap(10.0)
                .children(sections),
        )
}

/// Query bar: filter JSON + result count.
fn query_bar(s: &State, k: &Kit) -> El {
    let input = TextInput::new(&s.query)
        .placeholder("Filter JSON — {} matches all, e.g. {\"age\": {\"$gt\": 30}}")
        .clear_button()
        .width(None)
        .on_edit(|s: &mut State| &mut s.query)
        .build(k);
    row()
        .w_full()
        .items_center()
        .gap(8.0)
        .child(el().grow(1.0).min_w(0.0).child(input))
        .child(
            Button::new("Find")
                .variant(ButtonVariant::Neutral)
                .control_size(ControlSize::Small)
                .on_press(|s: &mut State| s.run_query())
                .build(k)
                .key("find"),
        )
        .child(
            text(format!("{} docs", s.docs.len()))
                .font(k.ty.caption())
                .color(k.c.text_faint),
        )
}

fn documents_pane(s: &State, k: &Kit) -> El {
    // Columns are dynamic (union of top-level keys); TableState persists
    // widths/sort/selection by column id across rebuilds.
    let mut table = Table::new(
        |s: &State| &s.table,
        |s: &mut State| &mut s.table,
        |s: &State| s.docs.len(),
        |s: &State, i: usize| s.row_id(i),
    );
    for col in &s.columns {
        let title = if col == model::ID_COLUMN {
            "_id".to_string()
        } else {
            col.clone()
        };
        let mut c = TableColumn::new(col.clone(), title)
            .flex(1.0)
            .min(80.0)
            .sortable();
        if col == model::ID_COLUMN {
            c = c.width(180.0).flex(0.0);
        }
        table = table.column(c);
    }
    let table = table
        .cell(|s: &State, i: usize, col: &str| {
            Cell::text(model::cell_text(s.docs.get(i).unwrap_or(&Value::Null), col))
        })
        .on_select(|s: &mut State, id: &str, _| s.select_doc(id))
        .on_open(|s: &mut State, id: &str, _| s.select_doc(id))
        .on_sort(|s: &mut State, col: &str, dir, _| s.sort_docs(col, dir))
        .build(s, k);

    col()
        .grow(1.0)
        .flex_basis(0.0)
        .min_w(0.0)
        .h_full()
        .fill(k.c.layer_01)
        .border(1.0, k.c.border_muted)
        .radius(10.0)
        .px(10.0)
        .pt(10.0)
        .pb(10.0)
        .gap(8.0)
        .child(
            row()
                .w_full()
                .items_center()
                .child(pane_label("DOCUMENTS", k))
                .child(el().grow(1.0))
                .child(
                    text(s.current_collection.clone().unwrap_or_else(|| "—".into()))
                        .font(k.ty.caption())
                        .color(k.c.text_faint),
                ),
        )
        .child(el().grow(1.0).min_h(0.0).w_full().child(table))
}

fn editor_pane(s: &State, k: &Kit) -> El {
    let editor = CodeEditor::new(&s.editor)
        .label("Document JSON")
        .language("json")
        .wrap(false)
        .placeholder(if s.selected_id.is_some() {
            ""
        } else {
            "Select a document"
        })
        .on_edit(|s: &mut State| &mut s.editor)
        .on_change(|s: &mut State, _tx| s.editor_changed())
        .width(None)
        .height(s.editor_h)
        .build(k);

    let doc_label = s
        .selected_id
        .clone()
        .map(|id| format!("_id: {id}"))
        .unwrap_or_else(|| "No document selected".to_string());

    col()
        .w(430.0)
        .h_full()
        .min_h(0.0)
        .fill(k.c.layer_01)
        .border(1.0, k.c.border_muted)
        .radius(10.0)
        .px(12.0)
        .pt(10.0)
        .pb(12.0)
        .gap(8.0)
        .child(
            row()
                .w_full()
                .items_center()
                .child(pane_label("DOCUMENT", k))
                .child(el().grow(1.0))
                .child(
                    text(if s.dirty { "unsaved" } else { "saved" })
                        .font(k.ty.small)
                        .color(if s.dirty {
                            k.c.text_accent
                        } else {
                            k.c.text_faint
                        }),
                ),
        )
        .child(
            text(doc_label)
                .font(k.ty.caption())
                .color(k.c.text_muted)
                .w_full()
                .min_w(0.0),
        )
        .child(
            row()
                .w_full()
                .gap(6.0)
                .child(
                    Button::new("Save")
                        .variant(ButtonVariant::Submit)
                        .control_size(ControlSize::Small)
                        .on_press(|s: &mut State| s.save_doc())
                        .build(k)
                        .key("save-doc"),
                )
                .child(
                    Button::new("Delete")
                        .variant(ButtonVariant::Danger)
                        .control_size(ControlSize::Small)
                        .on_press(|s: &mut State| s.request_delete())
                        .build(k)
                        .key("delete-doc"),
                ),
        )
        .child(
            el().grow(1.0)
                .min_h(0.0)
                .w_full()
                .on_layout(|s: &mut State, rect: [f32; 4]| s.set_editor_height(rect[3]))
                .child(editor),
        )
}

fn welcome(_s: &State, k: &Kit) -> El {
    col()
        .grow(1.0)
        .h_full()
        .items_center()
        .justify_center()
        .gap(12.0)
        .child(
            text("Docslite Desktop")
                .font(k.ty.ui_medium)
                .color(k.c.text_base),
        )
        .child(
            text("Browse, query and edit documents in a docslite database — the native companion to `docslite studio`.")
                .font(k.ty.body)
                .color(k.c.text_muted),
        )
        .child(
            row()
                .gap(8.0)
                .child(
                    Button::new("Open database…")
                        .variant(ButtonVariant::Submit)
                        .control_size(ControlSize::Regular)
                        .on_press(|s: &mut State| s.open_prompting())
                        .build(k)
                        .key("welcome-open"),
                )
                .child(
                    Button::new("New database…")
                        .variant(ButtonVariant::Neutral)
                        .control_size(ControlSize::Regular)
                        .on_press(|s: &mut State| s.new_db_prompting())
                        .build(k)
                        .key("welcome-new"),
                ),
        )
        .child(el().grow(1.0))
}

fn status_line(s: &State, k: &Kit) -> El {
    let mut parts: Vec<String> = Vec::new();
    if let Some(coll) = &s.current_collection {
        parts.push(coll.clone());
    }
    if s.dirty {
        parts.push("unsaved changes".to_string());
    }
    let status_text = if let Some(err) = &s.error {
        err.clone()
    } else if let Some((msg, _)) = &s.notice {
        msg.clone()
    } else {
        parts.join(" · ")
    };
    let color = if s.error.is_some() {
        k.c.danger.fg
    } else {
        k.c.text_faint
    };
    row()
        .w_full()
        .items_center()
        .child(text(status_text).font(k.ty.caption()).color(color))
}

fn delete_dialog(s: &State, k: &Kit, layer: &mut Vec<El>) {
    let id = s.delete_id.clone().unwrap_or_default();
    let footer = row()
        .w_full()
        .justify_end()
        .gap(8.0)
        .child(
            Button::new("Cancel")
                .variant(ButtonVariant::Ghost)
                .control_size(ControlSize::Small)
                .on_press(|s: &mut State| s.cancel_delete())
                .build(k)
                .key("delete-cancel"),
        )
        .child(
            Button::new("Delete")
                .variant(ButtonVariant::Danger)
                .control_size(ControlSize::Small)
                .on_press(|s: &mut State| s.confirm_delete())
                .build(k)
                .key("delete-confirm"),
        );
    Dialog::new("delete-doc", "Delete document")
        .open(s.delete_id.is_some())
        .width(420.0)
        .fit()
        .description(format!("Delete document \"{id}\"? This cannot be undone."))
        .on_close(|s: &mut State| s.cancel_delete())
        .footer(footer)
        .build(k, layer);
}

pub fn view(s: &State, k: &Kit) -> El {
    let mut layer = Vec::new();
    delete_dialog(s, k, &mut layer);

    let body = if s.db.is_none() {
        welcome(s, k)
    } else {
        let mut panes = row().w_full().grow(1.0).min_h(0.0).gap(14.0);
        if s.sidebar_open {
            panes = panes
                .child(sidebar(s, k))
                .child(el().w(1.0).h_full().fill(k.c.border_muted));
        }
        panes
            .child(
                col()
                    .grow(1.0)
                    .flex_basis(0.0)
                    .min_w(0.0)
                    .h_full()
                    .gap(10.0)
                    .child(query_bar(s, k))
                    .child(documents_pane(s, k)),
            )
            .child(el().w(1.0).h_full().fill(k.c.border_muted))
            .child(editor_pane(s, k))
    };

    rune_kit::root(
        col()
            .w_full()
            .h_full()
            .fill(k.c.page)
            .px(20.0)
            .py(16.0)
            .gap(12.0)
            // Clears the macOS traffic lights; harmless on other platforms.
            .child(el().h(14.0))
            .child(top_bar(s, k))
            .child(body)
            .child(status_line(s, k)),
        layer,
    )
}
