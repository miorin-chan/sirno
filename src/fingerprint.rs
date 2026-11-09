//! Canonical content fingerprints for lake entries and artifact trees.
//!
//! Tide compares fingerprints to find ripples,
//! and mist manifests record them to detect stale or conflicting projections.
//! A fingerprint covers canonical metadata and prose, so generated footers never change it.

use sha2::{Digest, Sha256};
use thiserror::Error;

use crate::artifact::EntryArtifact;
use crate::entry::{Entry, EntryRenderError};
use crate::render::{GeneratedLinkBody, GeneratedLinkError};

const FINGERPRINT_PREFIX: &str = "sha256:";

/// Fingerprint one entry over its canonical Markdown source.
///
/// The value is `sha256:` followed by lowercase hexadecimal digest text.
pub fn entry_fingerprint(entry: &Entry) -> Result<String, FingerprintError> {
    let mut hasher = Sha256::new();
    hasher.update(b"sirno-entry-v1\n");
    hasher.update(canonical_entry_source(entry)?.as_bytes());
    Ok(finish(hasher))
}

/// Render one entry in canonical form.
///
/// Canonical form deletes generated footer regions, normalizes line endings,
/// and renders the entry through the canonical Markdown renderer.
pub fn canonical_entry_source(entry: &Entry) -> Result<String, FingerprintError> {
    let body = GeneratedLinkBody::new(&entry.body).delete()?;
    let body = normalize_line_endings(&strip_trailing_generated_link_divider(&body));
    let entry = Entry::new(entry.id.clone(), entry.metadata.clone(), body);
    Ok(entry.to_markdown()?)
}

/// Fingerprint one owner artifact tree.
///
/// The tree source orders artifacts by path
/// and includes each artifact path, byte length, and content bytes.
pub fn artifact_tree_fingerprint<'a>(
    artifacts: impl IntoIterator<Item = &'a EntryArtifact>,
) -> String {
    let mut artifacts = artifacts.into_iter().collect::<Vec<_>>();
    artifacts.sort_by(|left, right| left.path.cmp(&right.path));

    let mut hasher = Sha256::new();
    hasher.update(b"sirno-artifact-tree-v1\n");
    for artifact in artifacts {
        hasher.update(artifact.path.as_str().as_bytes());
        hasher.update(b"\0");
        hasher.update(artifact.content.len().to_string().as_bytes());
        hasher.update(b"\0");
        hasher.update(&artifact.content);
        hasher.update(b"\n");
    }
    finish(hasher)
}

fn strip_trailing_generated_link_divider(body: &str) -> String {
    body.strip_suffix("\n\n---\n")
        .map(|before| format!("{before}\n"))
        .unwrap_or_else(|| body.to_owned())
}

fn normalize_line_endings(source: &str) -> String {
    source.replace("\r\n", "\n").replace('\r', "\n")
}

fn finish(hasher: Sha256) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let digest = hasher.finalize();
    let mut out = String::with_capacity(FINGERPRINT_PREFIX.len() + digest.len() * 2);
    out.push_str(FINGERPRINT_PREFIX);
    for byte in digest {
        out.push(HEX[(byte >> 4) as usize] as char);
        out.push(HEX[(byte & 0x0f) as usize] as char);
    }
    out
}

/// Error raised while producing a canonical entry fingerprint.
#[derive(Debug, Error)]
pub enum FingerprintError {
    /// Generated footer boundaries were malformed.
    #[error(transparent)]
    GeneratedLink(#[from] GeneratedLinkError),
    /// The entry could not be rendered as canonical Markdown.
    #[error(transparent)]
    Render(#[from] EntryRenderError),
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::identifier::EntryAddress;

    fn entry(raw_id: &str, body: impl Into<String>) -> Entry {
        Entry::new(
            EntryAddress::new(raw_id).unwrap(),
            crate::entry::seed_intrinsic_metadata(raw_id, "desc").unwrap(),
            body,
        )
    }

    #[test]
    fn entry_fingerprint_ignores_generated_footer() {
        let plain = entry("alpha", "Body.\n");
        let footer = format!(
            "{}\n\ntext\n\n{}\n",
            crate::render::BEGIN_LINKS_GUARD,
            crate::render::END_LINKS_GUARD
        );
        let rendered = entry("alpha", format!("Body.\n\n---\n{footer}"));

        assert_eq!(entry_fingerprint(&plain).unwrap(), entry_fingerprint(&rendered).unwrap());
    }

    #[test]
    fn entry_fingerprint_normalizes_line_endings() {
        let lf = entry("alpha", "One.\nTwo.\n");
        let crlf = entry("alpha", "One.\r\nTwo.\r\n");

        assert_eq!(entry_fingerprint(&lf).unwrap(), entry_fingerprint(&crlf).unwrap());
    }
}
