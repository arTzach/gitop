use std::path::Path;

use crate::git::fetch_cmd;
use crate::scan::visit;
pub fn run(path: &Path) {
    let _ = visit(path, 1, &fetch_cmd);
}
