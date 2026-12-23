use anyhow::Result;
use anyhow::bail;
use std::path::Path;
use std::process::Command;

pub fn is_git_repo(dir: &Path) -> bool {
    if !dir.is_dir() {
        return false;
    }
    dir.join(".git").exists()
}

pub fn fetch_cmd(dir: &Path) -> Result<()> {
    if !is_git_repo(dir) {
        bail!("Failed, not a git repo...")
    }
    let out = git_command()
        .current_dir(dir)
        .args(["fetch", "--all", "--prune"])
        .output()?;

    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);

    if !out.status.success() {
        bail!("git fetch failed: {}", stderr.trim());
    }

    println!("==> {}", dir.display());
    print!("{stdout}{stderr}");
    Ok(())
}
pub fn git_command() -> Command {
    let mut cmd = Command::new("git");
    cmd.env("GCM_INTERACTIVE", "never")
        .env("LC_ALL", "C")
        .env(
            "GIT_SSH_COMMAND",
            "ssh -o BatchMode=yes -o ConnectTimeout=10",
        )
        .env("GIT_TERMINAL_PROMPT", "0");
    return cmd;
}

pub fn run(dir: &Path, args: &[&str]) -> Result<String> {
    let out = git_command().current_dir(dir).args(args).output()?;
    if !out.status.success() {
        bail!("git {}: {}", args[0], String::from_utf8_lossy(&out.stderr).trim());
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}
