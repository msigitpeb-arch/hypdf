use std::path::{Path, PathBuf};

use crate::{EngineError, Result};

/// Saves a finished result. Refuses to overwrite a source file, and writes to a temporary
/// file first so a crash never leaves a half-written result.
pub fn save(path: &Path, bytes: &[u8], sources: &[PathBuf]) -> Result<()> {
    if let Ok(target) = path.canonicalize() {
        for source in sources {
            if source.canonicalize()? == target {
                let name = target.file_name().unwrap_or_default().to_string_lossy();
                let message =
                    format!("choose another name: this would replace the original {name}");
                return Err(EngineError::Invalid(message));
            }
        }
    }
    let mut partial = path.as_os_str().to_owned();
    partial.push(".partial");
    std::fs::write(&partial, bytes)?;
    std::fs::rename(&partial, path)?;
    Ok(())
}
