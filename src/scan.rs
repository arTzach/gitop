use anyhow::Result;
use std::{
    fs,
    path::{Path, PathBuf},
};
pub fn visit(dir: &Path, depth: usize, callback: &impl Fn(&Path) -> Result<()>) -> Result<()> {
    let dirs = get_dirs(&dir);
    for path in dirs? {
        if let Err(e) = callback(&path) {
            tracing::warn!("{}: {e:#}", path.display());
        }
        if path.is_dir() && depth > 0 {
            visit(&path, depth - 1, callback)?;
        }
    }
    Ok(())
}

fn get_dirs(dir: &Path) -> Result<Vec<PathBuf>> {
    let dirs = fs::read_dir(dir)?
        .filter_map(|entry| entry.ok())
        .filter(|e| e.file_type().map(|t| t.is_dir()).unwrap_or(false))
        .map(|e| e.path())
        .collect();
    Ok(dirs)
}
