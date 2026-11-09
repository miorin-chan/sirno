//! Git revisions that Tide compares the lake against.
//!
//! Anchor is resolved each time a report runs and is never stored.
//! Sirno reads the configured lake at the Anchor commit through `git`
//! and parses it with the same loader that reads the waterline.

use std::ffi::OsStr;
use std::fmt;
use std::fs;
use std::io::{Read, Write};
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};

use serde::Serialize;
use thiserror::Error;
use tracing::trace;

use crate::artifact::EntryArtifact;
use crate::check::CheckMode;
use crate::entry::Entry;
use crate::lake::{EntryDirectory, EntryDirectoryCheckSettings, EntryDirectoryError};

const DEFAULT_BRANCH_REF: &str = "refs/remotes/origin/HEAD";
const SYMLINK_MODE: &str = "120000";

/// Full object id of one Git commit.
///
/// Invariant: the value is the id `git rev-parse` printed for a commit.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct GitCommit(String);

impl GitCommit {
    /// Abbreviated id for human output.
    pub fn short(&self) -> &str {
        &self.0[..self.0.len().min(7)]
    }

    /// Full commit id.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for GitCommit {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

/// The resolved revision a Tide report compares against.
///
/// Each variant records how the commit was chosen.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "source", rename_all = "kebab-case")]
// sirno:witness:anchor:begin
pub enum Anchor {
    /// The caller named the revision with `--since`.
    Since {
        /// Revision text the caller supplied.
        rev: String,
        /// Commit the revision names.
        commit: GitCommit,
    },
    /// The merge-base of `HEAD` and the default branch.
    MergeBase {
        /// Short name of the default branch, such as `origin/main`.
        branch: String,
        /// Merge-base commit.
        commit: GitCommit,
    },
    /// `HEAD`, used when no default branch resolves.
    Head {
        /// Commit at `HEAD`.
        commit: GitCommit,
    },
    /// The repository has no commit yet, so the Anchor lake is empty.
    Unborn,
}
// sirno:witness:anchor:end

impl Anchor {
    /// Commit whose lake this Anchor names, or `None` for an empty lake.
    pub fn commit(&self) -> Option<&GitCommit> {
        match self {
            | Self::Since { commit, .. }
            | Self::MergeBase { commit, .. }
            | Self::Head { commit } => Some(commit),
            | Self::Unborn => None,
        }
    }

    /// One-line human description, such as `0123abc (merge-base with origin/main)`.
    pub fn describe(&self) -> String {
        match self {
            | Self::Since { rev, commit } => format!("{} (since {rev})", commit.short()),
            | Self::MergeBase { branch, commit } => {
                format!("{} (merge-base with {branch})", commit.short())
            }
            | Self::Head { commit } => format!("{} (HEAD)", commit.short()),
            | Self::Unborn => "empty lake (no commit yet)".to_owned(),
        }
    }
}

/// Lake content read from an Anchor commit.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AnchorLake {
    /// Parsed entries.
    pub entries: Vec<Entry>,
    /// Entry-owned artifacts.
    pub artifacts: Vec<EntryArtifact>,
}

/// A Git work tree that contains a Sirno project.
///
/// Invariant: `root` is the canonical top-level directory `git` reported.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GitWorktree {
    root: PathBuf,
}

impl GitWorktree {
    /// Discover the work tree that contains `path`.
    pub fn discover(path: &Path) -> Result<Self, AnchorError> {
        let output = git_output(path, ["rev-parse", "--show-toplevel"])?;
        if !output.status.success() {
            return Err(AnchorError::NotGitRepository { path: path.to_path_buf() });
        }
        let root = PathBuf::from(utf8(output.stdout)?.trim_end_matches(['\n', '\r']));
        let root =
            fs::canonicalize(&root).map_err(|source| AnchorError::Io { path: root, source })?;
        Ok(Self { root })
    }

    /// Canonical top-level directory of the work tree.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Resolve the Anchor for a report.
    ///
    /// `since` names an explicit revision.
    /// Without it, Anchor is the merge-base with the default branch, then `HEAD`.
    // sirno:witness:anchor:begin
    pub fn resolve_anchor(&self, since: Option<&str>) -> Result<Anchor, AnchorError> {
        trace!("sirno anchor resolve begin: root={} since={since:?}", self.root.display());
        let anchor = match since {
            | Some(rev) => {
                let commit = self
                    .commit(rev)?
                    .ok_or_else(|| AnchorError::UnknownRevision(rev.to_owned()))?;
                Anchor::Since { rev: rev.to_owned(), commit }
            }
            | None => self.default_anchor()?,
        };
        trace!("sirno anchor resolve end: anchor={}", anchor.describe());
        Ok(anchor)
    }
    // sirno:witness:anchor:end

    /// Read and parse the lake at `lake_path` as it was at `anchor`.
    ///
    /// The checkout lands in a temporary directory that is removed before returning.
    /// Generated-footer freshness and witness scans are skipped,
    /// because Tide compares canonical entries only.
    // sirno:witness:anchor:begin
    pub fn read_lake(
        &self, anchor: &Anchor, lake_path: &Path, settings: &EntryDirectoryCheckSettings,
    ) -> Result<AnchorLake, AnchorError> {
        let Some(commit) = anchor.commit() else {
            return Ok(AnchorLake::default());
        };
        trace!("sirno anchor read lake begin: commit={commit} lake={}", lake_path.display());
        let tree_path = self.tree_path(lake_path)?;
        let checkout = tempfile::Builder::new()
            .prefix("sirno-anchor-")
            .tempdir()
            .map_err(|source| AnchorError::Io { path: std::env::temp_dir(), source })?;
        let lake_root = checkout.path().join("lake");
        fs::create_dir_all(&lake_root)
            .map_err(|source| AnchorError::Io { path: lake_root.clone(), source })?;
        for (relative, content) in self.read_tree_files(commit, &tree_path)? {
            let path = lake_root.join(&relative);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)
                    .map_err(|source| AnchorError::Io { path: parent.to_path_buf(), source })?;
            }
            fs::write(&path, content).map_err(|source| AnchorError::Io { path, source })?;
        }

        let mut settings = settings.clone();
        settings.render = false;
        settings.witness = None;
        settings.meta_path = None;
        let report =
            EntryDirectory::new(&lake_root).check_with_settings(CheckMode::Edit, &settings)?;
        if report.has_errors() {
            return Err(AnchorError::InvalidLake { commit: commit.clone() });
        }
        let lake = AnchorLake {
            entries: report.entries().to_vec(),
            artifacts: report.artifacts().to_vec(),
        };
        trace!("sirno anchor read lake end: entries={}", lake.entries.len());
        Ok(lake)
    }
    // sirno:witness:anchor:end

    fn default_anchor(&self) -> Result<Anchor, AnchorError> {
        let Some(head) = self.commit("HEAD")? else {
            return Ok(Anchor::Unborn);
        };
        let Some(branch) = self.default_branch()? else {
            return Ok(Anchor::Head { commit: head });
        };
        let output = self.git(["merge-base", "HEAD", DEFAULT_BRANCH_REF])?;
        if !output.status.success() {
            // Note: a shallow clone or unrelated histories have no merge-base.
            // `HEAD` still covers uncommitted work, so it is the closest useful Anchor.
            return Ok(Anchor::Head { commit: head });
        }
        let commit = GitCommit(utf8(output.stdout)?.trim().to_owned());
        Ok(Anchor::MergeBase { branch, commit })
    }

    fn default_branch(&self) -> Result<Option<String>, AnchorError> {
        let output = self.git(["symbolic-ref", "--quiet", "--short", DEFAULT_BRANCH_REF])?;
        if !output.status.success() {
            return Ok(None);
        }
        Ok(Some(utf8(output.stdout)?.trim().to_owned()))
    }

    fn commit(&self, rev: &str) -> Result<Option<GitCommit>, AnchorError> {
        if rev.starts_with('-') {
            return Err(AnchorError::UnknownRevision(rev.to_owned()));
        }
        let output =
            self.git(["rev-parse", "--verify", "--quiet", &format!("{rev}^{{commit}}")])?;
        if !output.status.success() {
            return Ok(None);
        }
        Ok(Some(GitCommit(utf8(output.stdout)?.trim().to_owned())))
    }

    /// Return the work-tree-relative Git tree path of `lake_path`, with `/` separators.
    fn tree_path(&self, lake_path: &Path) -> Result<String, AnchorError> {
        let lake = fs::canonicalize(lake_path)
            .map_err(|source| AnchorError::Io { path: lake_path.to_path_buf(), source })?;
        let relative = lake.strip_prefix(&self.root).map_err(|_| {
            AnchorError::LakeOutsideWorktree { lake: lake.clone(), root: self.root.clone() }
        })?;
        relative
            .components()
            .map(|component| match component {
                | Component::Normal(part) => part
                    .to_str()
                    .map(str::to_owned)
                    .ok_or_else(|| AnchorError::NonUtf8Path(lake.clone())),
                | _ => Err(AnchorError::NonUtf8Path(lake.clone())),
            })
            .collect::<Result<Vec<_>, _>>()
            .map(|parts| parts.join("/"))
    }

    /// Read every regular file under `tree_path` at `commit`, keyed by path relative to `tree_path`.
    fn read_tree_files(
        &self, commit: &GitCommit, tree_path: &str,
    ) -> Result<Vec<(PathBuf, Vec<u8>)>, AnchorError> {
        let mut args = vec!["ls-tree", "-r", "-z", "--full-tree", commit.as_str()];
        if !tree_path.is_empty() {
            args.extend(["--", tree_path]);
        }
        let output = self.git(&args)?;
        if !output.status.success() {
            return Err(AnchorError::git("ls-tree", &output));
        }
        let mut objects = Vec::new();
        for record in output.stdout.split(|byte| *byte == 0).filter(|record| !record.is_empty()) {
            let record = std::str::from_utf8(record)
                .map_err(|_| AnchorError::MalformedGitOutput("ls-tree"))?;
            let (header, path) =
                record.split_once('\t').ok_or(AnchorError::MalformedGitOutput("ls-tree"))?;
            let mut fields = header.split(' ');
            let (Some(mode), Some(kind), Some(object)) =
                (fields.next(), fields.next(), fields.next())
            else {
                return Err(AnchorError::MalformedGitOutput("ls-tree"));
            };
            if kind != "blob" || mode == SYMLINK_MODE {
                continue;
            }
            let relative = if tree_path.is_empty() {
                path
            } else {
                path.strip_prefix(tree_path)
                    .and_then(|rest| rest.strip_prefix('/'))
                    .ok_or(AnchorError::MalformedGitOutput("ls-tree"))?
            };
            objects.push((PathBuf::from(relative), object.to_owned()));
        }
        let contents = self.read_blobs(objects.iter().map(|(_, object)| object.as_str()))?;
        Ok(objects.into_iter().map(|(path, _)| path).zip(contents).collect())
    }

    /// Read blob contents in request order through one `git cat-file --batch` process.
    fn read_blobs<'a>(
        &self, objects: impl IntoIterator<Item = &'a str>,
    ) -> Result<Vec<Vec<u8>>, AnchorError> {
        let request = objects.into_iter().map(|object| format!("{object}\n")).collect::<String>();
        let mut child = Command::new("git")
            .arg("-C")
            .arg(&self.root)
            .args(["cat-file", "--batch"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(AnchorError::StartGit)?;
        let mut stdin = child.stdin.take().expect("piped stdin");
        // Note: a writer thread keeps a large request from blocking against a full stdout pipe.
        let writer = std::thread::spawn(move || stdin.write_all(request.as_bytes()));
        let mut stdout = Vec::new();
        child
            .stdout
            .take()
            .expect("piped stdout")
            .read_to_end(&mut stdout)
            .map_err(|source| AnchorError::Io { path: self.root.clone(), source })?;
        writer
            .join()
            .expect("cat-file writer thread panicked")
            .map_err(|source| AnchorError::Io { path: self.root.clone(), source })?;
        let output = child.wait_with_output().map_err(AnchorError::StartGit)?;
        if !output.status.success() {
            return Err(AnchorError::git("cat-file", &output));
        }
        parse_cat_file_batch(&stdout)
    }

    fn git<I, S>(&self, args: I) -> Result<std::process::Output, AnchorError>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        git_output(&self.root, args)
    }
}

fn git_output<I, S>(directory: &Path, args: I) -> Result<std::process::Output, AnchorError>
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    Command::new("git").arg("-C").arg(directory).args(args).output().map_err(AnchorError::StartGit)
}

fn parse_cat_file_batch(mut output: &[u8]) -> Result<Vec<Vec<u8>>, AnchorError> {
    let mut contents = Vec::new();
    while !output.is_empty() {
        let header_end = output
            .iter()
            .position(|byte| *byte == b'\n')
            .ok_or(AnchorError::MalformedGitOutput("cat-file"))?;
        let header = std::str::from_utf8(&output[..header_end])
            .map_err(|_| AnchorError::MalformedGitOutput("cat-file"))?;
        let mut fields = header.split(' ');
        let (Some(object), Some(kind), size) = (fields.next(), fields.next(), fields.next()) else {
            return Err(AnchorError::MalformedGitOutput("cat-file"));
        };
        if kind == "missing" {
            return Err(AnchorError::MissingObject(object.to_owned()));
        }
        let size = size
            .and_then(|size| size.parse::<usize>().ok())
            .ok_or(AnchorError::MalformedGitOutput("cat-file"))?;
        let body_start = header_end + 1;
        let body_end = body_start + size;
        if output.len() <= body_end || output[body_end] != b'\n' {
            return Err(AnchorError::MalformedGitOutput("cat-file"));
        }
        contents.push(output[body_start..body_end].to_vec());
        output = &output[body_end + 1..];
    }
    Ok(contents)
}

fn utf8(bytes: Vec<u8>) -> Result<String, AnchorError> {
    String::from_utf8(bytes).map_err(|_| AnchorError::MalformedGitOutput("rev-parse"))
}

/// Error raised while resolving or reading an Anchor.
#[derive(Debug, Error)]
pub enum AnchorError {
    /// The `git` executable could not be started.
    #[error("failed to run git")]
    StartGit(#[source] std::io::Error),
    /// The project is not inside a Git work tree.
    #[error("{path} is not inside a Git work tree")]
    NotGitRepository {
        /// Directory Sirno searched from.
        path: PathBuf,
    },
    /// A `--since` revision does not name a commit.
    #[error("revision `{0}` does not name a commit")]
    UnknownRevision(String),
    /// A Git command failed.
    #[error("git {command} failed: {stderr}")]
    Git {
        /// Git subcommand.
        command: &'static str,
        /// Exit status code when available.
        status: Option<i32>,
        /// Captured standard error.
        stderr: String,
    },
    /// Git printed output Sirno cannot read.
    #[error("git {0} printed unexpected output")]
    MalformedGitOutput(&'static str),
    /// `git cat-file` could not find a listed object.
    #[error("git object {0} is missing")]
    MissingObject(String),
    /// The configured lake lives outside the Git work tree.
    #[error("lake {lake} is outside the Git work tree {root}")]
    LakeOutsideWorktree {
        /// Canonical lake path.
        lake: PathBuf,
        /// Canonical work tree root.
        root: PathBuf,
    },
    /// The lake path is not representable as a Git tree path.
    #[error("lake path {0} is not a UTF-8 Git tree path")]
    NonUtf8Path(PathBuf),
    /// A filesystem operation on the Anchor checkout failed.
    #[error("failed to access {path}")]
    Io {
        /// Path involved in the failed operation.
        path: PathBuf,
        /// Underlying I/O error.
        #[source]
        source: std::io::Error,
    },
    /// The Anchor lake could not be loaded.
    #[error(transparent)]
    Lake(#[from] EntryDirectoryError),
    /// The lake at the Anchor commit does not parse.
    #[error("the lake at Anchor commit {commit} does not parse")]
    InvalidLake {
        /// Anchor commit.
        commit: GitCommit,
    },
}

impl AnchorError {
    fn git(command: &'static str, output: &std::process::Output) -> Self {
        Self::Git {
            command,
            status: output.status.code(),
            stderr: String::from_utf8_lossy(&output.stderr).trim().to_owned(),
        }
    }

    /// Repair hint for human and agent-facing output.
    pub fn help(&self) -> Option<String> {
        match self {
            | Self::StartGit(_) => Some("Ensure `git` is installed and on PATH.".to_owned()),
            | Self::NotGitRepository { .. } => {
                Some("Run Tide inside the Git work tree that contains `Sirno.toml`.".to_owned())
            }
            | Self::UnknownRevision(_) => {
                Some("Pass `--since` a branch, tag, or commit that exists locally.".to_owned())
            }
            | Self::InvalidLake { .. } => {
                Some("Pass `--since` a newer revision whose lake parses.".to_owned())
            }
            | _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run_git(root: &Path, args: &[&str]) {
        let output = Command::new("git").arg("-C").arg(root).args(args).output().unwrap();
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    }

    fn init_repo(root: &Path) {
        run_git(root, &["init", "--quiet", "--initial-branch=main"]);
        run_git(root, &["config", "user.email", "sirno@example.com"]);
        run_git(root, &["config", "user.name", "Sirno"]);
        run_git(root, &["config", "commit.gpgsign", "false"]);
    }

    fn commit_all(root: &Path, message: &str) {
        run_git(root, &["add", "-A"]);
        run_git(root, &["commit", "--quiet", "-m", message]);
    }

    fn write_entry(root: &Path, relative: &str, name: &str) {
        let path = root.join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, format!("---\nname: {name}\ndesc: {name} entry.\n---\n\n{name} body.\n"))
            .unwrap();
    }

    fn write_intrinsics(lake: &Path) {
        for (id, name) in [("name", "Name"), ("desc", "Description")] {
            fs::write(
                lake.join(format!("{id}.md")),
                format!("---\nname: {name}\ndesc: {name} field.\nmeta.type: \"intrinsic\"\n---\n\nBody.\n"),
            )
            .unwrap();
        }
    }

    #[test]
    fn unborn_repository_has_empty_anchor() {
        let temp = tempfile::tempdir().unwrap();
        init_repo(temp.path());
        let worktree = GitWorktree::discover(temp.path()).unwrap();

        assert_eq!(worktree.resolve_anchor(None).unwrap(), Anchor::Unborn);
    }

    #[test]
    fn default_anchor_is_head_without_default_branch() {
        let temp = tempfile::tempdir().unwrap();
        init_repo(temp.path());
        write_entry(temp.path(), "lake/alpha.md", "Alpha");
        commit_all(temp.path(), "init");
        let worktree = GitWorktree::discover(temp.path()).unwrap();

        assert!(matches!(worktree.resolve_anchor(None).unwrap(), Anchor::Head { .. }));
    }

    #[test]
    fn since_rejects_unknown_revision() {
        let temp = tempfile::tempdir().unwrap();
        init_repo(temp.path());
        write_entry(temp.path(), "lake/alpha.md", "Alpha");
        commit_all(temp.path(), "init");
        let worktree = GitWorktree::discover(temp.path()).unwrap();

        let error = worktree.resolve_anchor(Some("no-such-branch")).unwrap_err();
        assert!(matches!(error, AnchorError::UnknownRevision(_)));
    }

    #[test]
    fn read_lake_returns_entries_at_anchor_commit() {
        let temp = tempfile::tempdir().unwrap();
        init_repo(temp.path());
        let lake = temp.path().join("design/lake");
        fs::create_dir_all(&lake).unwrap();
        write_intrinsics(&lake);
        write_entry(&lake, "alpha.md", "Alpha");
        write_entry(&lake, ".artifacts/alpha/note.txt", "Note");
        commit_all(temp.path(), "init");
        write_entry(&lake, "beta.md", "Beta");
        let worktree = GitWorktree::discover(&lake).unwrap();
        let anchor = worktree.resolve_anchor(Some("HEAD")).unwrap();

        let read =
            worktree.read_lake(&anchor, &lake, &EntryDirectoryCheckSettings::default()).unwrap();
        let ids = read.entries.iter().map(|entry| entry.id.to_string()).collect::<Vec<_>>();

        assert_eq!(ids, ["alpha", "desc", "name"]);
        assert_eq!(read.artifacts.len(), 1);
    }

    #[test]
    fn read_lake_is_empty_before_the_lake_exists() {
        let temp = tempfile::tempdir().unwrap();
        init_repo(temp.path());
        fs::write(temp.path().join("README.md"), "Readme.\n").unwrap();
        commit_all(temp.path(), "init");
        let lake = temp.path().join("lake");
        fs::create_dir_all(&lake).unwrap();
        write_intrinsics(&lake);
        let worktree = GitWorktree::discover(temp.path()).unwrap();
        let anchor = worktree.resolve_anchor(None).unwrap();

        let read =
            worktree.read_lake(&anchor, &lake, &EntryDirectoryCheckSettings::default()).unwrap();

        assert!(read.entries.is_empty());
    }

    #[test]
    fn parses_cat_file_batch_output() {
        let output = b"aaa blob 3\nabc\nbbb blob 0\n\n";

        assert_eq!(parse_cat_file_batch(output).unwrap(), [b"abc".to_vec(), Vec::new()]);
    }
}
