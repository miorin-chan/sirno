//! Shared unit-test fixtures across Sirno modules.

use std::fs;
use std::path::Path;
use std::process::Command;

use crate::entry::{Entry, seed_intrinsic_metadata};
use crate::identifier::EntryAddress;

pub(crate) fn entry_id(raw: &str) -> EntryAddress {
    EntryAddress::new(raw).unwrap()
}

pub(crate) fn seed_entry(raw_id: &str, body: impl Into<String>) -> Entry {
    Entry::new(entry_id(raw_id), seed_intrinsic_metadata(raw_id, "desc").unwrap(), body)
}

pub(crate) fn write_intrinsic_entries(root: &Path) {
    fs::create_dir_all(root).unwrap();
    for (id, name, desc) in [
        ("name", "Name", "The required plain-string title field for entries."),
        ("desc", "Description", "The required plain-string summary field for entries."),
    ] {
        let path = root.join(format!("{id}.md"));
        if !path.exists() {
            fs::write(
                path,
                format!(
                    "---\nname: {name}\ndesc: {desc}\nmeta.type: \"intrinsic\"\n---\n\nBody.\n"
                ),
            )
            .unwrap();
        }
    }
}

pub(crate) fn run_git(root: &Path, args: &[&str]) {
    let output = Command::new("git").arg("-C").arg(root).args(args).output().unwrap();
    assert!(
        output.status.success(),
        "git {:?} failed: {}",
        args,
        String::from_utf8_lossy(&output.stderr)
    );
}

pub(crate) fn init_git_repo(root: &Path) {
    run_git(root, &["init", "--quiet", "--initial-branch=main"]);
    run_git(root, &["config", "user.email", "sirno@example.com"]);
    run_git(root, &["config", "user.name", "Sirno"]);
    run_git(root, &["config", "commit.gpgsign", "false"]);
}

pub(crate) fn commit_all_git(root: &Path, message: &str) {
    run_git(root, &["add", "-A"]);
    run_git(root, &["commit", "--quiet", "--allow-empty", "-m", message]);
}

// sirno:witness:witness-lookup:begin
const WITNESS_COMMENT_PREFIX: &str = "// sirno";
const WITNESS_SENTINEL_PREFIX: &str = ":witness:";
const WITNESS_BEGIN_SUFFIX: &str = ":begin";
const WITNESS_END_SUFFIX: &str = ":end";

pub(crate) fn witness_begin(id: &str) -> String {
    format!("{WITNESS_COMMENT_PREFIX}{WITNESS_SENTINEL_PREFIX}{id}{WITNESS_BEGIN_SUFFIX}")
}

pub(crate) fn witness_end(id: &str) -> String {
    format!("{WITNESS_COMMENT_PREFIX}{WITNESS_SENTINEL_PREFIX}{id}{WITNESS_END_SUFFIX}")
}

pub(crate) fn witness_block_with_body(id: &str, body: &str) -> String {
    format!("{}\n{body}\n{}\n", witness_begin(id), witness_end(id))
}

pub(crate) fn witness_block_with_end(id: &str, end_id: &str) -> String {
    format!("{}\nbody\n{}\n", witness_begin(id), witness_end(end_id))
}

pub(crate) fn witness_block(id: &str) -> String {
    witness_block_with_end(id, id)
}
// sirno:witness:witness-lookup:end
