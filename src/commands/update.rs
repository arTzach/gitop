use crate::git;
use crate::scan::visit;
use anyhow::Result;
use std::path::Path;

const FORMAT: &str = "--format=%(HEAD)%09%(refname)%09%(upstream)%09%(upstream:track)";

pub fn run(path: &Path) {
    if let Err(e) = visit(path, 1, &update_repo) {
        tracing::error!("scan failed: {e:#}");
    }
}

fn update_repo(dir: &Path) -> Result<()> {
    if !git::is_git_repo(dir) {
        return Ok(());
    }
    println!("==> {}", dir.display());
    git::run(dir, &["fetch", "--all", "--prune"])?;

    let branches = git::run(dir, &["for-each-ref", FORMAT, "refs/heads"])?;
    for line in branches.lines() {
        let fields: Vec<&str> = line.split('\t').collect();
        let [head, refname, upstream, track] = fields[..] else {
            continue;
        };
        let name = refname.trim_start_matches("refs/heads/");
        match update_branch(dir, head == "*", refname, upstream, track) {
            Ok(message) => println!("    {name}: {message}"),
            Err(e) => println!("    {name}: FAILED {e:#}"),
        }
    }
    Ok(())
}

fn update_branch(
    dir: &Path,
    is_head: bool,
    refname: &str,
    upstream: &str,
    track: &str,
) -> Result<&'static str> {
    if upstream.is_empty() {
        return Ok("skipped, no upstream");
    }
    if track == "[gone]" {
        return Ok("skipped, deleted on remote");
    }
    if track.contains("ahead") {
        return Ok("skipped, has local commits");
    }
    if track.is_empty() {
        return Ok("up to date");
    }
    if is_head {
        git::run(dir, &["merge", "--ff-only", "@{u}"])?;
    } else {
        let refspec = format!("{upstream}:{refname}");
        git::run(dir, &["fetch", ".", &refspec])?;
    }
    Ok("updated")
}
