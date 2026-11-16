//! Core library for Sirno.
//!
//! Sirno keeps design as named Markdown entries with exact metadata.
//! The public model follows the repository design:
//! entries are nominal objects, structural links are explicit,
//! and repository witnesses are discovered by entry address.

pub mod artifact;
pub mod anchor;
pub mod check;
pub mod config;
pub mod surface;
pub mod entry;
pub mod fingerprint;
pub mod identifier;
pub mod lake;
pub mod mcp;
pub mod meta;
pub mod mist;
pub mod query;
pub mod render;
mod skills;
pub mod structural;
#[cfg(test)]
pub(crate) mod test_support;
pub mod tide;
pub mod upstream;
pub mod witness;

pub use crate::anchor::{Anchor, AnchorError, AnchorLake, GitCommit, GitWorktree};
pub use crate::artifact::{
    ARTIFACT_DIRECTORY_NAME, EntryArtifact, EntryArtifactPath, EntryArtifactPathError,
};
pub use crate::check::{
    CheckDiagnostic, CheckDiagnosticKind, CheckMode, CheckReport, CheckSeverity,
};
pub use crate::config::{
    CONFIG_FILE_NAME, CheckSettings, ConfigError, LakeSettings, RepoMember, RepoSettings,
    SIRNO_CONTROL_DIR_NAME, SirnoConfig, UpstreamRef, UpstreamSettings, UpstreamSettingsMap,
    WitnessDelimiterSettings, WitnessSettings,
};
pub use crate::entry::{
    Entry, EntryIntrinsicFields, EntryMeta, EntryMetaType, EntryMetadata, EntryParseError,
    EntryStructuralFields, META_FIELD, RawEntry,
};
pub use crate::fingerprint::{
    FingerprintError, artifact_tree_fingerprint, canonical_entry_source, entry_fingerprint,
};
pub use crate::identifier::{EntryAddress, EntryAddressError, EntryAtom, EntryAtomError};
pub use crate::lake::{
    EntryDirectory, EntryDirectoryCheckSettings, EntryDirectoryError, EntryDirectoryReport,
    EntryFileDiagnostic, EntryRenameReport, GenLinkDirectoryReport, GlacierReport,
};
pub use crate::meta::{
    IntrinsicFieldMap, META_FILE_NAME, META_FILE_SCHEMA, MetaFieldNameError, MetaFieldRecord,
    MetaFile, MetaRegistry, MetaRegistryError,
};
pub use crate::mist::{
    DEFAULT_MIST_PROJECTION_PATH, MIST_MANIFEST_FILE_NAME, MIST_MANIFEST_SCHEMA,
    MIST_SPEC_DIR_NAME, MistError, MistManifest, MistManifestEntry, MistProjectionSettings,
    MistRenderSettings, MistSelectionSettings, MistSpec,
};
pub use crate::query::{
    EntryQuery, EntryStructuralMatcher, EntryTextTerm, StructuralFieldState, StructuralFilter,
    StructuralFilterParseError, StructuralStateFilter, StructuralStateFilterParseError,
    VagueEntryQuery,
};
pub use crate::render::{
    BEGIN_LINKS_GUARD, END_LINKS_GUARD, GeneratedLinkBody, GeneratedLinkError,
};
pub use crate::structural::{
    StructuralEdgeDirection, StructuralEdgeDirectionParseError, StructuralEdgeIndex,
    StructuralEdgeSettings, StructuralFieldMap, StructuralFieldSettings, StructuralRenderMap,
    StructuralRenderSettings, StructuralRippleSettings, StructuralSettings, StructuralTideSettings,
};
pub use crate::tide::{Tide, TideEntrySnapshot, TideError, TideSource, TideStatus, TideWorkitem};
pub use crate::upstream::{
    UPSTREAM_FILE_NAME, UpstreamCrystallizeReport, UpstreamError, UpstreamFile, UpstreamFileError,
    UpstreamGitCache, UpstreamLock, UpstreamLockMap, UpstreamStatus, UpstreamStatusReport,
    UpstreamStatusState,
};
pub use crate::witness::{
    WitnessCheckSettings, WitnessError, WitnessIndex, WitnessRecord, WitnessSpan,
};

pub(crate) fn plural<'a>(count: usize, singular: &'a str, plural: &'a str) -> &'a str {
    if count == 1 { singular } else { plural }
}
