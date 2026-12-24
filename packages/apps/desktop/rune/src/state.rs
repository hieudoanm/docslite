//! Application state: the open `Db`, collection list, query result docs,
//! table state, JSON editor, and dialog/notice plumbing.

use std::borrow::Cow;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use docslite::{Db, FindOpts};
use rune::{KeyEvent, TextEdit, Tx};
use rune_kit::{SortDir, TableState};
use serde_json::{Value, json};

use crate::model;

/// How long a status notice stays visible.
const NOTICE_TTL: Duration = Duration::from_secs(4);
/// Fallback editor height (points) before `El::on_layout` reports the pane.
const DEFAULT_EDITOR_H: f32 = 420.0;
/// Cap on docs pulled into the browser per query.
const MAX_DOCS: usize = 500;

pub struct State {
    /// Open database handle; `None` until a file is opened/created.
    pub db: Option<Db>,
    pub db_path: Option<PathBuf>,

    /// `(name, document count)` for every collection, sorted by name.
    pub collections: Vec<(String, usize)>,
    pub current_collection: Option<String>,

    /// Current query result (capped at [`MAX_DOCS`]) and derived columns.
    pub docs: Vec<Value>,
    pub columns: Vec<String>,
    pub table: TableState,

    /// Filter bar JSON text and the document editor's JSON text.
    pub query: TextEdit,
    pub editor: TextEdit,
    /// Editor pane height measured via `El::on_layout`.
    pub editor_h: f32,

    /// `_id` of the document loaded into the editor.
    pub selected_id: Option<String>,
    /// Editor text differs from the stored document.
    pub dirty: bool,

    /// Transient status (`Some((message, shown_at))`).
    pub notice: Option<(String, Instant)>,
    /// Last error string, shown in the status area until the next action.
    pub error: Option<String>,
    /// `_id` pending delete confirmation.
    pub delete_id: Option<String>,

    pub sidebar_open: bool,

    /// Light/dark override; `System` follows the OS appearance.
    pub theme: ThemeMode,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeMode {
    System,
    Light,
    Dark,
}

impl ThemeMode {
    /// `RUNE_THEME=light|dark|system` overrides the OS appearance (used by e2e).
    pub fn from_env() -> Self {
        match std::env::var("RUNE_THEME").as_deref() {
            Ok("light") => Self::Light,
            Ok("dark") => Self::Dark,
            _ => Self::System,
        }
    }

    pub fn effective(self, system_dark: bool) -> bool {
        match self {
            Self::System => system_dark,
            Self::Light => false,
            Self::Dark => true,
        }
    }

    pub fn cycle(self) -> Self {
        match self {
            Self::System => Self::Light,
            Self::Light => Self::Dark,
            Self::Dark => Self::System,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::System => "Auto",
            Self::Light => "Light",
            Self::Dark => "Dark",
        }
    }
}

impl State {
    pub fn new() -> Self {
        Self {
            db: None,
            db_path: None,
            collections: Vec::new(),
            current_collection: None,
            docs: Vec::new(),
            columns: Vec::new(),
            table: TableState::new().key("docs-table"),
            query: TextEdit::default(),
            editor: TextEdit::default(),
            editor_h: DEFAULT_EDITOR_H,
            selected_id: None,
            dirty: false,
            notice: None,
            error: None,
            delete_id: None,
            sidebar_open: true,
            theme: ThemeMode::from_env(),
        }
    }

    // ----- notices / errors -------------------------------------------------

    fn notify(&mut self, message: impl Into<String>) {
        self.notice = Some((message.into(), Instant::now()));
        self.error = None;
    }

    fn fail(&mut self, message: impl Into<String>) {
        self.error = Some(message.into());
        self.notice = None;
    }

    /// Refresh the transient notice; returns true when a repaint is needed.
    pub fn poll(&mut self) -> bool {
        if let Some((_, at)) = &self.notice {
            if at.elapsed() > NOTICE_TTL {
                self.notice = None;
                return true;
            }
        }
        false
    }

    // ----- database lifecycle ----------------------------------------------

    /// Open `path` as a docslite database (creates it on first mutation).
    pub fn open_path(&mut self, path: PathBuf) {
        match Db::open(&path) {
            Ok(db) => {
                self.db = Some(db);
                self.db_path = Some(path);
                self.error = None;
                self.reload_collections();
                self.notify("database opened");
            }
            Err(e) => self.fail(format!("cannot open {}: {e}", path.display())),
        }
    }

    /// rfd open panel for `.docslite`/`.json` files.
    pub fn open_prompting(&mut self) {
        let picked = rfd::FileDialog::new()
            .add_filter("docslite", &["docslite", "json"])
            .pick_file();
        if let Some(path) = picked {
            self.open_path(path);
        }
    }

    /// rfd save panel for a new `.docslite` file.
    pub fn new_db_prompting(&mut self) {
        let picked = rfd::FileDialog::new()
            .add_filter("docslite", &["docslite"])
            .set_file_name("untitled.docslite")
            .save_file();
        if let Some(path) = picked {
            let path = if path.extension().is_some() {
                path
            } else {
                path.with_extension("docslite")
            };
            self.open_path(path);
            self.notify("new database created");
        }
    }

    fn db_mut(&mut self) -> Result<&mut Db, String> {
        self.db
            .as_mut()
            .ok_or_else(|| "no database open".to_string())
    }

    fn db_ref(&self) -> Result<&Db, String> {
        self.db
            .as_ref()
            .ok_or_else(|| "no database open".to_string())
    }

    // ----- collections / queries ---------------------------------------------

    pub fn reload_collections(&mut self) {
        let Ok(db) = self.db_ref() else { return };
        let mut cols: Vec<(String, usize)> = db
            .collections()
            .into_iter()
            .map(|name| (name.to_string(), db.count(name, &json!({}))))
            .collect();
        cols.sort_by(|a, b| a.0.cmp(&b.0));
        self.collections = cols;

        // Keep the current collection if it still exists, else take the first.
        let still_there = self
            .current_collection
            .as_deref()
            .is_some_and(|c| self.collections.iter().any(|(n, _)| n == c));
        if !still_there {
            self.current_collection = self.collections.first().map(|(n, _)| n.clone());
        }
        self.run_query();
    }

    pub fn select_collection(&mut self, name: &str) {
        self.current_collection = Some(name.to_string());
        self.run_query();
    }

    /// (Re)run the filter-bar query against the current collection.
    pub fn run_query(&mut self) {
        let text = self.query.text.trim();
        let filter = if text.is_empty() {
            json!({})
        } else {
            match docslite::parse_doc(text) {
                Ok(v @ Value::Object(_)) => v,
                Ok(_) => {
                    self.fail("filter must be a JSON object, e.g. {\"age\": {\"$gt\": 30}}");
                    return;
                }
                Err(e) => {
                    self.fail(format!("invalid filter: {e}"));
                    return;
                }
            }
        };
        let Ok(db) = self.db_ref() else { return };
        let Some(coll) = self.current_collection.clone() else {
            self.docs.clear();
            self.columns.clear();
            return;
        };
        let opts = FindOpts {
            limit: Some(MAX_DOCS),
            ..FindOpts::default()
        };
        self.docs = db.find_opts(&coll, &filter, &opts);
        self.columns = model::columns(&self.docs);
        self.error = None;

        // Keep the selection if the doc survived the new result set.
        if let Some(id) = &self.selected_id {
            if !self.docs.iter().any(|d| model::doc_id(d) == *id) {
                self.selected_id = None;
                self.editor = TextEdit::default();
                self.dirty = false;
            }
        }
        self.table.clear_selection();
        if let Some(id) = &self.selected_id {
            self.table.select(id.clone());
        }
    }

    // ----- documents ----------------------------------------------------------

    /// Row id for table row `i` (the doc's `_id`).
    pub fn row_id(&self, i: usize) -> Cow<'_, str> {
        Cow::Owned(self.docs.get(i).map(model::doc_id).unwrap_or_default())
    }

    /// Select the first document in the current result set, if any.
    pub fn select_first_doc(&mut self) {
        let Some(id) = self.docs.first().map(model::doc_id) else {
            return;
        };
        if !id.is_empty() {
            self.select_doc(&id);
        }
    }

    /// Load document `id` into the editor (discards unsaved edits).
    pub fn select_doc(&mut self, id: &str) {
        let Some(doc) = self.docs.iter().find(|d| model::doc_id(d) == id) else {
            return;
        };
        self.selected_id = Some(id.to_string());
        self.editor = TextEdit::new(model::pretty(doc));
        self.dirty = false;
        self.table.select(id.to_string());
    }

    /// Mark the editor dirty (called from `CodeEditor::on_change`).
    pub fn editor_changed(&mut self) {
        self.dirty = true;
    }

    /// Save the editor JSON back via `replace_one` on the stored `_id`.
    pub fn save_doc(&mut self) {
        let (Some(coll), Some(id)) = (self.current_collection.clone(), self.selected_id.clone())
        else {
            return;
        };
        let doc = match model::parse_document(&self.editor.text) {
            Ok(d) => d,
            Err(e) => {
                self.fail(format!("cannot save: {e}"));
                return;
            }
        };
        let doc = model::with_stored_id(doc, &id);
        let result = self.db_mut().and_then(|db| {
            db.replace_one(&coll, &json!({"_id": id}), doc)
                .map_err(|e| e.to_string())
        });
        match result {
            Ok(_) => {
                self.dirty = false;
                self.reload_collections();
                // Reload the (possibly reformatted) doc into the editor.
                if let Some(stored) = self
                    .db
                    .as_ref()
                    .and_then(|db| db.find_one(&coll, &json!({"_id": id})))
                {
                    self.editor = TextEdit::new(model::pretty(&stored));
                }
                self.notify("document saved");
            }
            Err(e) => self.fail(format!("save failed: {e}")),
        }
    }

    /// Insert a new empty document into the current collection and select it.
    pub fn new_doc(&mut self) {
        let Some(coll) = self.current_collection.clone() else {
            self.fail("select a collection first");
            return;
        };
        let result = self
            .db_mut()
            .and_then(|db| db.insert(&coll, json!({})).map_err(|e| e.to_string()));
        match result {
            Ok(id) => {
                self.reload_collections();
                self.run_query();
                self.select_doc(&id);
                self.notify("document inserted");
            }
            Err(e) => self.fail(format!("insert failed: {e}")),
        }
    }

    pub fn request_delete(&mut self) {
        if let Some(id) = self.selected_id.clone() {
            self.delete_id = Some(id);
        }
    }

    pub fn cancel_delete(&mut self) {
        self.delete_id = None;
    }

    /// Remove the pending document by `_id`.
    pub fn confirm_delete(&mut self) {
        let Some(id) = self.delete_id.take() else {
            return;
        };
        let Some(coll) = self.current_collection.clone() else {
            return;
        };
        let result = self.db_mut().and_then(|db| {
            db.remove_one(&coll, &json!({"_id": id}))
                .map_err(|e| e.to_string())
        });
        match result {
            Ok(true) => {
                self.selected_id = None;
                self.editor = TextEdit::default();
                self.dirty = false;
                self.reload_collections();
                self.notify("document deleted");
            }
            Ok(false) => self.fail("document not found"),
            Err(e) => self.fail(format!("delete failed: {e}")),
        }
    }

    // ----- table ---------------------------------------------------------------

    /// Sort the result set when a sortable column header is clicked. The
    /// table widget only owns the sort indicator; row order is ours.
    pub fn sort_docs(&mut self, col: &str, dir: SortDir) {
        self.docs.sort_by(|a, b| {
            let ord = model::cell_text(a, col).cmp(&model::cell_text(b, col));
            match dir {
                SortDir::Ascending => ord,
                SortDir::Descending => ord.reverse(),
            }
        });
        self.columns = model::columns(&self.docs);
    }

    pub fn set_editor_height(&mut self, h: f32) {
        self.editor_h = h.max(80.0);
    }

    pub fn toggle_sidebar(&mut self) {
        self.sidebar_open = !self.sidebar_open;
    }
}

impl Default for State {
    fn default() -> Self {
        Self::new()
    }
}

/// Keyboard shortcuts wired in `main.rs`.
pub fn on_key(s: &mut State, ev: &KeyEvent, _tx: &mut Tx) -> bool {
    if ev.is_command('o') {
        s.open_prompting();
        return true;
    }
    if ev.is_command('n') {
        s.new_db_prompting();
        return true;
    }
    if ev.is_command('r') {
        s.reload_collections();
        return true;
    }
    false
}
