use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::outcome::Report;
use crate::store::write_json;

pub(crate) const HISTORY_FILE: &str = "history.json";
const BROKEN_FILE: &str = "history.broken.json";
const MAX_ENTRIES: usize = 200;
pub(crate) const NOT_IN_LIST_ERROR: &str = "This file is no longer in the list.";
pub(crate) const ALLOWED_EXTS: &[&str] = &["pdf", "zip", "jpg", "jpeg", "png"];
const KNOWN_TOOLS: &[&str] = &[
    "merge", "split", "extract", "delete", "organize", "compress", "ocr", "crop", "edit", "sign",
    "numbers", "header", "watermark", "images", "export", "protect", "unlock", "multi",
    "workflow",
];

pub struct Made {
    pub path: PathBuf,
    pub files: usize,
    pub size: u64,
    pub sources: usize,
    pub source_size: u64,
    pub pages: usize,
    pub images: usize,
    pub packed: usize,
}

impl Made {
    pub fn from_job(saved: &[PathBuf], report: &Report, sources: &[PathBuf]) -> Option<Self> {
        let path = saved.first()?.clone();
        let source_size = sources.iter().map(|p| fs::metadata(p).map_or(0, |m| m.len())).sum();
        Some(Self {
            path,
            files: saved.len(),
            size: report.files.iter().map(|f| f.size as u64).sum(),
            sources: sources.len(),
            source_size,
            pages: report.pages,
            images: report.images,
            packed: report.packed,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    pub id: u64,
    pub tool: String,
    pub time: u64,
    pub path: PathBuf,
    pub files: usize,
    pub size: u64,
    pub sources: usize,
    pub source_size: u64,
    pub pages: usize,
    pub images: usize,
    pub packed: usize,
}

#[derive(Default)]
pub(crate) struct Entries {
    pub(crate) entries: Vec<Entry>,
    pub(crate) loaded: bool,
    pub(crate) next_id: u64,
}

impl Entries {
    pub(crate) fn add(&mut self, made: Made, tool: String, time: u64) -> u64 {
        let id = self.next_id.max(next_id(&self.entries));
        self.next_id = id + 1;
        let entry = Entry {
            id,
            tool,
            time,
            path: made.path,
            files: made.files,
            size: made.size,
            sources: made.sources,
            source_size: made.source_size,
            pages: made.pages,
            images: made.images,
            packed: made.packed,
        };
        add_entry(&mut self.entries, entry);
        id
    }
}

pub(crate) fn is_known_tool(tool: &str) -> bool {
    KNOWN_TOOLS.contains(&tool)
}

pub(crate) fn is_allowed_extension(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| ALLOWED_EXTS.iter().any(|ok| ext.eq_ignore_ascii_case(ok)))
}

pub(crate) fn next_id(entries: &[Entry]) -> u64 {
    entries.iter().map(|entry| entry.id).max().unwrap_or(0) + 1
}

pub(crate) fn add_entry(entries: &mut Vec<Entry>, entry: Entry) {
    entries.retain(|existing| existing.path != entry.path);
    entries.insert(0, entry);
    entries.truncate(MAX_ENTRIES);
}

pub(crate) fn read_entries(path: &Path) -> Result<Vec<Entry>, String> {
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(err) => return Err(format!("could not read history: {err}")),
    };
    if let Ok(text) = std::str::from_utf8(&bytes) {
        if let Ok(entries) = serde_json::from_str::<Vec<Entry>>(text) {
            return Ok(entries);
        }
    }
    let broken = path.with_file_name(BROKEN_FILE);
    if let Err(err) = fs::rename(path, &broken) {
        eprintln!("could not move broken history file: {err}");
    }
    Ok(Vec::new())
}

pub(crate) fn relink_entry(
    entries: &mut Vec<Entry>,
    id: u64,
    chosen_path: PathBuf,
) -> Result<(), String> {
    if !entries.iter().any(|entry| entry.id == id) {
        return Err(NOT_IN_LIST_ERROR.into());
    }
    entries.retain(|entry| entry.id == id || entry.path != chosen_path);
    if let Some(entry) = entries.iter_mut().find(|entry| entry.id == id) {
        entry.path = chosen_path;
    }
    Ok(())
}

pub(crate) fn write_entries(path: &Path, entries: &[Entry]) -> Result<(), String> {
    write_json(path, &entries, "history")
}

#[cfg(test)]
mod tests {
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::*;

    fn test_dir(name: &str) -> PathBuf {
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_nanos());
        std::env::temp_dir().join(format!("hyperpdf-history-{name}-{}-{nanos}", std::process::id()))
    }

    fn make_entry(id: u64, path: &str) -> Entry {
        Entry {
            id,
            tool: "merge".into(),
            time: id * 1000,
            path: PathBuf::from(path),
            files: 1,
            size: 1024,
            sources: 2,
            source_size: 2048,
            pages: 5,
            images: 0,
            packed: 0,
        }
    }

    fn make_made(path: &str) -> Made {
        Made {
            path: PathBuf::from(path),
            files: 1,
            size: 1024,
            sources: 2,
            source_size: 2048,
            pages: 5,
            images: 0,
            packed: 0,
        }
    }

    #[test]
    fn cap_of_200() {
        let mut entries = Vec::new();
        for i in 1..=205 {
            add_entry(&mut entries, make_entry(i, &format!("file_{i}.pdf")));
        }
        assert_eq!(entries.len(), 200);
        assert_eq!(entries[0].id, 205);
        assert_eq!(entries[199].id, 6);
    }

    #[test]
    fn same_path_replaces() {
        let mut entries = Vec::new();
        add_entry(&mut entries, make_entry(1, "a.pdf"));
        add_entry(&mut entries, make_entry(2, "b.pdf"));
        let mut updated = make_entry(3, "a.pdf");
        updated.size = 4096;
        add_entry(&mut entries, updated);
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].id, 3);
        assert_eq!(entries[0].size, 4096);
        assert_eq!(entries[1].id, 2);
    }

    #[test]
    fn ids_stay_unique_after_removing() {
        let mut state = Entries::default();
        let first = state.add(make_made("a.pdf"), "merge".into(), 1000);
        let second = state.add(make_made("b.pdf"), "merge".into(), 2000);
        state.entries.retain(|e| e.id != second);
        let third = state.add(make_made("c.pdf"), "merge".into(), 3000);
        assert_ne!(first, second);
        assert_ne!(second, third);
        assert!(third > second);
    }

    #[test]
    fn round_trip() {
        let dir = test_dir("roundtrip");
        let path = dir.join(HISTORY_FILE);
        let entries = vec![make_entry(2, "b.pdf"), make_entry(1, "a.zip")];
        assert!(write_entries(&path, &entries).is_ok());
        assert_eq!(read_entries(&path).unwrap(), entries);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn broken_file_is_set_aside() {
        let dir = test_dir("broken");
        let path = dir.join(HISTORY_FILE);
        assert!(fs::create_dir_all(&dir).is_ok());
        assert!(fs::write(&path, "{not valid json").is_ok());
        assert!(read_entries(&path).unwrap().is_empty());
        assert!(!path.exists());
        assert!(dir.join(BROKEN_FILE).exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn folder_at_history_path_returns_error_and_stays() {
        let dir = test_dir("folder");
        let path = dir.join(HISTORY_FILE);
        assert!(fs::create_dir_all(&path).is_ok());
        assert!(read_entries(&path).is_err());
        assert!(path.is_dir());
        assert!(!dir.join(BROKEN_FILE).exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn relink_removes_duplicate_and_errors_on_unknown_id() {
        let mut entries = vec![make_entry(1, "a.pdf"), make_entry(2, "b.pdf")];
        assert!(relink_entry(&mut entries, 1, PathBuf::from("b.pdf")).is_ok());
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].id, 1);
        assert_eq!(entries[0].path, PathBuf::from("b.pdf"));

        let err = relink_entry(&mut entries, 99, PathBuf::from("c.pdf")).unwrap_err();
        assert_eq!(err, NOT_IN_LIST_ERROR);
    }

    #[test]
    fn disallowed_extension_refused() {
        assert!(is_allowed_extension(Path::new("doc.pdf")));
        assert!(is_allowed_extension(Path::new("DOC.PDF")));
        assert!(is_allowed_extension(Path::new("out.zip")));
        assert!(is_allowed_extension(Path::new("pic.jpg")));
        assert!(is_allowed_extension(Path::new("pic.jpeg")));
        assert!(is_allowed_extension(Path::new("pic.png")));
        assert!(!is_allowed_extension(Path::new("run.exe")));
        assert!(!is_allowed_extension(Path::new("note.txt")));
        assert!(!is_allowed_extension(Path::new("noext")));
    }

    #[test]
    fn unknown_tool_refused() {
        assert!(is_known_tool("merge"));
        assert!(is_known_tool("workflow"));
        assert!(!is_known_tool("unknown"));
        assert!(!is_known_tool(""));
    }
}
