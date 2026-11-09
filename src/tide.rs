//! Dependency review reports for lake edits.
//!
//! Tide compares the current lake against the lake at the Anchor revision.
//! It derives review workitems from structural relation entries.
//! Tide stores nothing: every report is derived on demand,
//! and the reviewer decides which listed entries need attention.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::artifact::EntryArtifact;
use crate::entry::Entry;
use crate::fingerprint::{FingerprintError, artifact_tree_fingerprint, entry_fingerprint};
use crate::identifier::EntryAddress;
use crate::render::{GeneratedLinkBody, GeneratedLinkError};
use crate::structural::{StructuralEdgeDirection, StructuralEdgeIndex, StructuralSettings};

/// One side that can produce a tide workitem.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum TideSource {
    /// The current lake.
    Lake,
    /// The lake at the Anchor revision.
    Anchor,
}

/// One dependency review suggestion.
///
/// Invariant: the tuple `(ripple, field, direction, neighbor)` fully identifies the workitem,
/// and `field` contains no comma or line break.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
// sirno:witness:tide-workitem:begin
pub struct TideWorkitem {
    /// Changed entry that produced the workitem.
    pub ripple: EntryAddress,
    /// Link relation that produced the workitem.
    pub field: String,
    /// Structural link direction that produced the workitem.
    pub direction: StructuralEdgeDirection,
    /// Entry worth reviewing.
    pub neighbor: EntryAddress,
}

impl TideWorkitem {
    /// Construct a validated workitem tuple.
    pub fn new(
        ripple: EntryAddress, field: impl Into<String>, direction: StructuralEdgeDirection,
        neighbor: EntryAddress,
    ) -> Result<Self, TideWorkitemError> {
        let field = field.into();
        if field.is_empty() || field.contains('\n') || field.contains('\r') || field.contains(',') {
            return Err(TideWorkitemError::InvalidField(field));
        }
        Ok(Self { ripple, field, direction, neighbor })
    }
}

impl fmt::Display for TideWorkitem {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{},{},{},{}", self.ripple, self.field, self.direction, self.neighbor)
    }
}
// sirno:witness:tide-workitem:end

/// One tide workitem with the sides that produced it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct TideStatus {
    /// Full workitem tuple.
    pub workitem: TideWorkitem,
    /// Waterline or Anchor sources that produced this workitem.
    pub sources: BTreeSet<TideSource>,
}

/// Derived tide report.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tide {
    statuses: Vec<TideStatus>,
    ripple_ids: BTreeSet<EntryAddress>,
}

/// Entry information Tide compares between two lake states.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TideEntrySnapshot {
    /// Entry address.
    pub id: EntryAddress,
    /// Canonical entry fingerprint.
    pub fingerprint: String,
    /// Owner artifact-tree fingerprint when the entry owns artifacts.
    pub artifact_fingerprint: Option<String>,
    /// Entry shape used for structural edge traversal.
    pub entry: Entry,
}

impl TideEntrySnapshot {
    /// Build a snapshot from a parsed entry that owns no artifacts.
    pub fn from_entry(entry: &Entry) -> Result<Self, TideError> {
        let entry = normalized_entry(entry)?;
        Ok(Self {
            id: entry.id.clone(),
            fingerprint: entry_fingerprint(&entry)?,
            artifact_fingerprint: None,
            entry,
        })
    }

    /// Build snapshots for every entry of one lake state, with its owned artifacts.
    pub fn from_lake(
        entries: &[Entry], artifacts: &[EntryArtifact],
    ) -> Result<Vec<Self>, TideError> {
        let mut artifacts_by_owner = BTreeMap::<&EntryAddress, Vec<&EntryArtifact>>::new();
        for artifact in artifacts {
            artifacts_by_owner.entry(&artifact.owner).or_default().push(artifact);
        }
        entries
            .iter()
            .map(|entry| {
                let mut snapshot = Self::from_entry(entry)?;
                snapshot.artifact_fingerprint = artifacts_by_owner
                    .get(&entry.id)
                    .map(|artifacts| artifact_tree_fingerprint(artifacts.iter().copied()));
                Ok(snapshot)
            })
            .collect()
    }

    /// Content that decides whether the entry rippled.
    fn content(&self) -> (&str, Option<&str>) {
        (&self.fingerprint, self.artifact_fingerprint.as_deref())
    }
}

impl Tide {
    /// Derive the tide report from baseline and waterline entries.
    pub fn from_entries(
        anchor: &[Entry], waterline: &[Entry], settings: &StructuralSettings,
    ) -> Result<Self, TideError> {
        let anchor = snapshots_from_entries(anchor)?;
        let waterline = snapshots_from_entries(waterline)?;
        Self::from_snapshots(&anchor, &waterline, settings)
    }

    /// Derive the tide report from compact baseline and waterline snapshots.
    pub fn from_snapshots(
        anchor: &[TideEntrySnapshot], waterline: &[TideEntrySnapshot],
        settings: &StructuralSettings,
    ) -> Result<Self, TideError> {
        let anchor_by_id = snapshots_by_id(anchor);
        let water_by_id = snapshots_by_id(waterline);
        let mut ripple_ids = BTreeSet::new();

        // sirno:witness:ripple:begin
        for id in anchor_by_id.keys().chain(water_by_id.keys()) {
            if anchor_by_id.get(id).map(|snapshot| snapshot.content())
                != water_by_id.get(id).map(|snapshot| snapshot.content())
            {
                ripple_ids.insert((*id).clone());
            }
        }
        // sirno:witness:ripple:end

        let anchor_entries = snapshot_entries(anchor);
        let water_entries = snapshot_entries(waterline);
        let anchor_index = StructuralEdgeIndex::from_entries(&anchor_entries);
        let water_index = StructuralEdgeIndex::from_entries(&water_entries);
        let mut sources_by_workitem = BTreeMap::<TideWorkitem, BTreeSet<TideSource>>::new();

        // sirno:witness:tide:begin
        for ripple in &ripple_ids {
            for (field, field_settings) in settings.fields() {
                for direction in StructuralEdgeDirection::ORDER {
                    let edge = field_settings.edge(direction);
                    if edge.ripple.lake
                        && let Some(snapshot) = water_by_id.get(ripple)
                    {
                        insert_workitems(
                            &mut sources_by_workitem,
                            ripple,
                            field,
                            direction,
                            TideSource::Lake,
                            water_index.edge_targets(field, direction, &snapshot.entry),
                        )?;
                    }
                    if edge.ripple.anchor
                        && let Some(snapshot) = anchor_by_id.get(ripple)
                    {
                        insert_workitems(
                            &mut sources_by_workitem,
                            ripple,
                            field,
                            direction,
                            TideSource::Anchor,
                            anchor_index.edge_targets(field, direction, &snapshot.entry),
                        )?;
                    }
                }
            }
        }
        // sirno:witness:tide:end

        let statuses = sources_by_workitem
            .into_iter()
            .map(|(workitem, sources)| TideStatus { workitem, sources })
            .collect::<Vec<_>>();

        Ok(Self { statuses, ripple_ids })
    }

    /// All current workitems in tuple order.
    pub fn statuses(&self) -> &[TideStatus] {
        &self.statuses
    }

    /// Current ripple entry addresses.
    pub fn ripple_ids(&self) -> &BTreeSet<EntryAddress> {
        &self.ripple_ids
    }

    /// Deduplicated neighbor entries named by the current workitems.
    pub fn review_entries(&self) -> Vec<EntryAddress> {
        self.statuses
            .iter()
            .map(|status| status.workitem.neighbor.clone())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect()
    }

    /// Returns true when the current ripples produce no workitems.
    pub fn is_clear(&self) -> bool {
        self.statuses.is_empty()
    }
}

fn snapshots_from_entries(entries: &[Entry]) -> Result<Vec<TideEntrySnapshot>, TideError> {
    entries.iter().map(TideEntrySnapshot::from_entry).collect()
}

fn normalized_entry(entry: &Entry) -> Result<Entry, TideError> {
    let body = GeneratedLinkBody::new(&entry.body).delete()?;
    let body = strip_trailing_generated_link_divider(&body);
    Ok(Entry::new(entry.id.clone(), entry.metadata.clone(), body))
}

fn strip_trailing_generated_link_divider(body: &str) -> String {
    body.strip_suffix("\n\n---\n")
        .map(|before| format!("{before}\n"))
        .unwrap_or_else(|| body.to_owned())
}

fn snapshots_by_id(entries: &[TideEntrySnapshot]) -> BTreeMap<EntryAddress, &TideEntrySnapshot> {
    entries.iter().map(|entry| (entry.id.clone(), entry)).collect()
}

fn snapshot_entries(entries: &[TideEntrySnapshot]) -> Vec<Entry> {
    entries.iter().map(|snapshot| snapshot.entry.clone()).collect()
}

fn insert_workitems(
    sources_by_workitem: &mut BTreeMap<TideWorkitem, BTreeSet<TideSource>>, ripple: &EntryAddress,
    field: &str, direction: StructuralEdgeDirection, source: TideSource,
    neighbors: BTreeSet<EntryAddress>,
) -> Result<(), TideError> {
    for neighbor in neighbors {
        let workitem = TideWorkitem::new(ripple.clone(), field.to_owned(), direction, neighbor)?;
        sources_by_workitem.entry(workitem).or_default().insert(source);
    }
    Ok(())
}

/// Error raised while constructing a workitem tuple.
#[derive(Debug, Error)]
pub enum TideWorkitemError {
    /// A link relation cannot be used in a workitem tuple.
    #[error("link relation must be non-empty and cannot contain comma or line breaks: {0}")]
    InvalidField(String),
}

/// Error raised while deriving tide state.
#[derive(Debug, Error)]
pub enum TideError {
    /// Canonical entry fingerprinting failed.
    #[error(transparent)]
    Fingerprint(#[from] FingerprintError),
    /// Generated footer boundaries were malformed during normalization.
    #[error(transparent)]
    GeneratedLink(#[from] GeneratedLinkError),
    /// Workitem construction failed.
    #[error(transparent)]
    Workitem(#[from] TideWorkitemError),
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        EntryMetaType, StructuralEdgeSettings, StructuralFieldSettings, StructuralRippleSettings,
        StructuralTideSettings,
    };

    fn id(raw: &str) -> EntryAddress {
        EntryAddress::new(raw).unwrap()
    }

    fn entry(raw_id: &str) -> Entry {
        Entry::new(
            id(raw_id),
            crate::entry::seed_intrinsic_metadata(raw_id, "desc").unwrap(),
            format!("{raw_id} body.\n"),
        )
    }

    fn belongs_settings(lake: bool, anchor: bool) -> StructuralSettings {
        StructuralSettings::from_fields([(
            "belongs",
            StructuralFieldSettings::new(
                StructuralEdgeSettings::new(false, StructuralRippleSettings::new(lake, anchor)),
                StructuralEdgeSettings::new(false, StructuralRippleSettings::new(lake, anchor)),
                StructuralEdgeSettings::default(),
            ),
        )])
    }

    #[test]
    fn derives_workitems_from_configured_sources() {
        let mut old = entry("ripple");
        old.metadata.push_structural_target("belongs", id("old-neighbor"));
        let mut new = entry("ripple");
        new.body = "changed body.\n".to_owned();
        new.metadata.push_structural_target("belongs", id("new-neighbor"));

        let tide = Tide::from_entries(&[old], &[new], &belongs_settings(true, true)).unwrap();
        let workitems =
            tide.statuses().iter().map(|status| status.workitem.to_string()).collect::<Vec<_>>();

        assert_eq!(workitems, ["ripple,belongs,to,new-neighbor", "ripple,belongs,to,old-neighbor"]);
    }

    #[test]
    fn derives_workitems_from_entry_defined_tide_policy() {
        let mut old = entry("ripple");
        old.metadata.push_structural_target("belongs", id("old-neighbor"));
        let mut new = entry("ripple");
        new.metadata.push_structural_target("belongs", id("new-neighbor"));
        let mut relation = entry("belongs");
        relation.metadata.meta.entry_type = Some(EntryMetaType::Structural);
        relation.metadata.meta.tide = Some(StructuralTideSettings::new(
            StructuralRippleSettings::new(true, false),
            StructuralRippleSettings::default(),
            StructuralRippleSettings::default(),
        ));
        let settings = StructuralSettings::from_fields([(
            "belongs",
            StructuralFieldSettings::render_only(true, false, false),
        )])
        .with_tide_policies_from_entries(&[relation]);

        let tide = Tide::from_entries(&[old], &[new], &settings).unwrap();

        let workitems =
            tide.statuses().iter().map(|status| status.workitem.to_string()).collect::<Vec<_>>();
        assert_eq!(workitems, ["ripple,belongs,to,new-neighbor"]);
    }

    #[test]
    fn review_entries_are_deduplicated_neighbors() {
        let mut old = entry("ripple");
        old.metadata.push_structural_target("belongs", id("neighbor"));
        let mut new = old.clone();
        new.body = "changed body.\n".to_owned();

        let tide = Tide::from_entries(&[old], &[new], &belongs_settings(true, true)).unwrap();
        let entries =
            tide.review_entries().into_iter().map(|id| id.to_string()).collect::<Vec<_>>();

        assert_eq!(entries, ["neighbor"]);
    }

    #[test]
    fn anchor_side_reports_deleted_ripple_neighbors() {
        let mut old = entry("ripple");
        old.metadata.push_structural_target("belongs", id("deleted-neighbor"));
        let deleted_neighbor = entry("deleted-neighbor");
        let mut new = old.clone();
        new.body = "changed body.\n".to_owned();

        let settings = StructuralSettings::from_fields([(
            "belongs",
            StructuralFieldSettings::new(
                StructuralEdgeSettings::new(false, StructuralRippleSettings::new(false, true)),
                StructuralEdgeSettings::default(),
                StructuralEdgeSettings::default(),
            ),
        )]);
        let tide = Tide::from_entries(&[old, deleted_neighbor], &[new], &settings).unwrap();
        let workitems =
            tide.statuses().iter().map(|status| status.workitem.to_string()).collect::<Vec<_>>();

        assert_eq!(workitems, ["ripple,belongs,to,deleted-neighbor"]);
        assert!(tide.ripple_ids().contains(&id("deleted-neighbor")));
    }

    #[test]
    fn artifact_change_makes_owner_a_ripple() {
        let owner = entry("owner");
        let artifact = |content: &[u8]| {
            crate::EntryArtifact::new(
                id("owner"),
                crate::EntryArtifactPath::new(std::path::Path::new("note.txt")).unwrap(),
                content.to_vec(),
            )
        };
        let anchor =
            TideEntrySnapshot::from_lake(std::slice::from_ref(&owner), &[artifact(b"old")])
                .unwrap();
        let waterline = TideEntrySnapshot::from_lake(&[owner], &[artifact(b"new")]).unwrap();

        let tide =
            Tide::from_snapshots(&anchor, &waterline, &belongs_settings(true, true)).unwrap();

        assert!(tide.ripple_ids().contains(&id("owner")));
    }

    #[test]
    fn workitem_rejects_comma_field() {
        let error =
            TideWorkitem::new(id("ripple"), "bad,field", StructuralEdgeDirection::To, id("n"))
                .unwrap_err();

        assert!(error.to_string().contains("comma"));
    }
}
