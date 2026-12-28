use std::fs;
use std::path::Path;

use serde::Serialize;

/// Writes `value` as JSON to `path` via a temporary file in the same directory.
pub fn write_json(path: &Path, value: &impl Serialize, label: &str) -> Result<(), String> {
    let dir = path.parent().ok_or_else(|| format!("{label} path has no parent"))?;
    fs::create_dir_all(dir).map_err(|e| format!("could not create {label} folder: {e}"))?;
    let body = serde_json::to_string(value).map_err(|e| format!("could not encode {label}: {e}"))?;
    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("data");
    let tmp = dir.join(format!("{stem}.{}.tmp", std::process::id()));
    fs::write(&tmp, body).map_err(|e| format!("could not write {label}: {e}"))?;
    if let Err(err) = fs::rename(&tmp, path) {
        let _ = fs::remove_file(&tmp);
        return Err(format!("could not save {label}: {err}"));
    }
    Ok(())
}
