//! Common entry defaults for the `sirno util entry` commands.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::ExitCode;

use crate::entry::{DESC_FIELD, NAME_FIELD};
use crate::surface::context::resolve_lake_directory;
use crate::surface::error::CommandError;
use crate::surface::output::{OutputStyle, format_human_table_semantic_with_width};
use crate::{
    CheckMode, Entry, EntryAddress, EntryDirectory, EntryMetaType, EntryMetadata,
    StructuralRippleSettings, StructuralSettings, StructuralTideSettings,
};

const CATEGORY_FIELD: &str = "category";
const BELONGS_FIELD: &str = "belongs";
const PREREQUISITE_FIELD: &str = "prerequisite";

// sirno:witness:utility-commands:begin
const DEFAULT_ENTRIES: [DefaultEntrySpec; 10] = [
    DefaultEntrySpec {
        id: NAME_FIELD,
        name: "Name",
        desc: "The required plain-string title field for entries.",
        category: &["meta", "concept"],
        belongs: &[],
        prerequisite: &[],
        body: "The required `name` metadata field gives an entry its reader-facing title.\n",
    },
    DefaultEntrySpec {
        id: DESC_FIELD,
        name: "Description",
        desc: "The required plain-string summary field for entries.",
        category: &["meta", "concept"],
        belongs: &[],
        prerequisite: &[],
        body: "The required `desc` metadata field gives an entry its compact summary.\n",
    },
    DefaultEntrySpec {
        id: "category",
        name: "Category",
        desc: "An entry that other entries can be categorized by.",
        category: &["category"],
        belongs: &[],
        prerequisite: &[],
        body: "Categorize an entry by this entry to use it as a category target.\n",
    },
    DefaultEntrySpec {
        id: "meta",
        name: "Meta",
        desc: "An entry that defines project principles, vocabulary, and documentation method.",
        category: &["category"],
        belongs: &[],
        prerequisite: &[],
        body: "Defines how this project should be understood and developed.\n",
    },
    DefaultEntrySpec {
        id: "concept",
        name: "Concept",
        desc: "A named idea that compresses project knowledge.",
        category: &["category"],
        belongs: &[],
        prerequisite: &[],
        body: "A concept gives a stable name to compressed project knowledge.\n",
    },
    DefaultEntrySpec {
        id: "narrative",
        name: "Narrative",
        desc: "A route through concepts for a reader.",
        category: &["category"],
        belongs: &[],
        prerequisite: &[],
        body: "A narrative records an order in which a reader can understand concepts.\n",
    },
    DefaultEntrySpec {
        id: "structural",
        name: "Structural Link",
        desc: "A metadata-backed relation that carries operational Sirno structure.",
        category: &["concept"],
        belongs: &[],
        prerequisite: &[],
        body: "A structural link is an entry-to-entry relation that Sirno reads as project structure.\n",
    },
    DefaultEntrySpec {
        id: "belongs",
        name: "Belongs",
        desc: "A structural link relation that places an entry in a review neighborhood.",
        category: &["concept"],
        belongs: &["structural"],
        prerequisite: &["structural"],
        body: "`belongs` places an entry in a named review neighborhood.\n",
    },
    DefaultEntrySpec {
        id: "refines",
        name: "Refines",
        desc: "A structural link relation from a specific entry to the broader entries it makes concrete.",
        category: &["concept"],
        belongs: &["structural"],
        prerequisite: &["structural"],
        body: "`refines` records a refinement edge from a specific entry to a broader entry.\n",
    },
    DefaultEntrySpec {
        id: "prerequisite",
        name: "Prerequisite",
        desc: "A structural link relation that defines a knowledge dependency between entries.",
        category: &["concept"],
        belongs: &["structural"],
        prerequisite: &["structural"],
        body: "`prerequisite` records knowledge an entry expects the reader to understand first.\n",
    },
];
// sirno:witness:utility-commands:end

/// Common entry defaults resolved against the active lake.
///
/// Invariant: `rows` follows `DEFAULT_ENTRIES` order,
/// and `structural` is the relation set discovered in `lake_path`.
#[derive(Debug)]
pub(crate) struct EntryDefaults {
    lake_path: std::path::PathBuf,
    structural: StructuralSettings,
    rows: Vec<EntryDefaultRow>,
}

impl EntryDefaults {
    /// Load default-entry status from the active lake.
    pub(crate) fn load(config_path: &Path, lake_path: Option<&Path>) -> Result<Self, CommandError> {
        let (lake_path, settings) = resolve_lake_directory(lake_path, config_path)?;
        let report =
            EntryDirectory::new(&lake_path).check_with_settings(CheckMode::Edit, &settings)?;
        let structural = report.structural().clone();
        let rows = default_entry_rows(report.entries(), &structural);
        Ok(Self { lake_path, structural, rows })
    }

    /// Print each default entry with its status and the structural links it would write.
    pub(crate) fn list(&self) -> ExitCode {
        let rows = self
            .rows
            .iter()
            .map(|row| {
                vec![
                    row.spec.id.to_owned(),
                    row.status.label().to_owned(),
                    row.default_fields.clone(),
                    row.spec.desc.to_owned(),
                ]
            })
            .collect::<Vec<_>>();
        print!(
            "{}",
            format_human_table_semantic_with_width(
                vec![
                    "entry".to_owned(),
                    "status".to_owned(),
                    "default fields".to_owned(),
                    "description".to_owned(),
                ],
                rows,
                None,
                OutputStyle::Styled,
            )
        );
        let missing =
            self.rows.iter().filter(|row| row.status == EntryDefaultStatus::Missing).count();
        println!("{missing} of {} default entries are missing", self.rows.len());
        ExitCode::SUCCESS
    }

    /// Create the selected missing default entries, or every missing one when `ids` is empty.
    ///
    /// Present entries are left untouched.
    pub(crate) fn init(&self, ids: &[String]) -> Result<ExitCode, CommandError> {
        for id in ids {
            if !self.rows.iter().any(|row| row.spec.id == id) {
                return Err(CommandError::UnknownDefaultEntry(id.clone()));
            }
        }
        let selected = self
            .rows
            .iter()
            .filter(|row| ids.is_empty() || ids.iter().any(|id| id == row.spec.id))
            .filter(|row| row.status == EntryDefaultStatus::Missing)
            .collect::<Vec<_>>();
        let directory = EntryDirectory::new(&self.lake_path);
        for row in &selected {
            let path = directory.create_entry(&row.spec.entry(&self.structural)?)?;
            println!("{}", path.display());
        }
        println!("inserted {} default entries", selected.len());
        Ok(ExitCode::SUCCESS)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct EntryDefaultRow {
    spec: &'static DefaultEntrySpec,
    status: EntryDefaultStatus,
    default_fields: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum EntryDefaultStatus {
    Missing,
    Present,
    NeedsCategoryMarker,
}

impl EntryDefaultStatus {
    fn label(self) -> &'static str {
        match self {
            | Self::Missing => "missing",
            | Self::Present => "present",
            | Self::NeedsCategoryMarker => "needs category",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct DefaultEntrySpec {
    id: &'static str,
    name: &'static str,
    desc: &'static str,
    category: &'static [&'static str],
    belongs: &'static [&'static str],
    prerequisite: &'static [&'static str],
    body: &'static str,
}

impl DefaultEntrySpec {
    fn entry(self, structural: &StructuralSettings) -> Result<Entry, CommandError> {
        let mut metadata = crate::entry::seed_intrinsic_metadata(self.name, self.desc)?;
        if matches!(self.id, NAME_FIELD | DESC_FIELD) {
            metadata.meta.entry_type = Some(EntryMetaType::Intrinsic);
        } else if structural.contains_field(self.id) {
            metadata.meta.entry_type = Some(EntryMetaType::Structural);
            metadata.meta.tide = default_structural_tide_settings(self.id);
        }
        self.set_targets(&mut metadata, structural, CATEGORY_FIELD, self.category);
        self.set_targets(&mut metadata, structural, BELONGS_FIELD, self.belongs);
        self.set_targets(&mut metadata, structural, PREREQUISITE_FIELD, self.prerequisite);
        Ok(Entry::new(entry_address(self.id), metadata, self.body))
    }

    fn set_targets(
        self, metadata: &mut EntryMetadata, structural: &StructuralSettings, field: &str,
        targets: &[&str],
    ) {
        if targets.is_empty() || !structural.contains_field(field) {
            return;
        }
        metadata.set_structural_targets(field, targets.iter().map(|target| entry_address(target)));
    }
}

fn default_structural_tide_settings(id: &str) -> Option<StructuralTideSettings> {
    match id {
        | CATEGORY_FIELD => Some(StructuralTideSettings::default()),
        | BELONGS_FIELD => Some(StructuralTideSettings::new(
            StructuralRippleSettings::new(true, false),
            StructuralRippleSettings::new(true, true),
            StructuralRippleSettings::new(true, false),
        )),
        | "refines" | PREREQUISITE_FIELD => Some(StructuralTideSettings::new(
            StructuralRippleSettings::new(true, false),
            StructuralRippleSettings::new(true, true),
            StructuralRippleSettings::default(),
        )),
        | _ => None,
    }
}

fn default_entry_rows(entries: &[Entry], structural: &StructuralSettings) -> Vec<EntryDefaultRow> {
    let entries_by_id =
        entries.iter().map(|entry| (entry.id.clone(), entry)).collect::<BTreeMap<_, _>>();
    let category_targets = entries
        .iter()
        .flat_map(|entry| entry.metadata.structural_targets_for(CATEGORY_FIELD))
        .cloned()
        .collect::<BTreeSet<_>>();
    DEFAULT_ENTRIES
        .iter()
        .map(|spec| {
            let id = entry_address(spec.id);
            let status = match entries_by_id.get(&id) {
                | None => EntryDefaultStatus::Missing,
                | Some(entry) if category_targets.contains(&id) && !has_category_marker(entry) => {
                    EntryDefaultStatus::NeedsCategoryMarker
                }
                | Some(_) => EntryDefaultStatus::Present,
            };
            EntryDefaultRow { spec, status, default_fields: spec.available_fields(structural) }
        })
        .collect()
}

impl DefaultEntrySpec {
    fn available_fields(self, structural: &StructuralSettings) -> String {
        let mut fields = Vec::new();
        self.push_field_summary(&mut fields, structural, CATEGORY_FIELD, self.category);
        self.push_field_summary(&mut fields, structural, BELONGS_FIELD, self.belongs);
        self.push_field_summary(&mut fields, structural, PREREQUISITE_FIELD, self.prerequisite);
        if fields.is_empty() { "-".to_owned() } else { fields.join("; ") }
    }

    fn push_field_summary(
        self, fields: &mut Vec<String>, structural: &StructuralSettings, field: &str,
        targets: &[&str],
    ) {
        if targets.is_empty() || !structural.contains_field(field) {
            return;
        }
        fields.push(format!("{field}={}", targets.join(",")));
    }
}

fn has_category_marker(entry: &Entry) -> bool {
    let category_id = entry_address(CATEGORY_FIELD);
    entry.metadata.structural_targets_for(CATEGORY_FIELD).iter().any(|id| id == &category_id)
}

fn entry_address(raw: &str) -> EntryAddress {
    EntryAddress::new(raw)
        .unwrap_or_else(|error| panic!("invalid built-in entry address `{raw}`: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::StructuralFieldSettings;

    fn spec(id: &str) -> DefaultEntrySpec {
        *DEFAULT_ENTRIES.iter().find(|spec| spec.id == id).unwrap()
    }

    #[test]
    fn default_entry_uses_only_discovered_structural_fields() {
        let empty = spec("belongs").entry(&StructuralSettings::default()).unwrap();
        assert_eq!(empty.metadata.structural_fields().count(), 0);

        let structural = StructuralSettings::from_fields([
            (CATEGORY_FIELD, StructuralFieldSettings::default()),
            (BELONGS_FIELD, StructuralFieldSettings::default()),
            (PREREQUISITE_FIELD, StructuralFieldSettings::default()),
        ]);
        let full = spec("belongs").entry(&structural).unwrap();

        assert_eq!(
            full.metadata
                .structural_targets_for(CATEGORY_FIELD)
                .iter()
                .map(EntryAddress::as_str)
                .collect::<Vec<_>>(),
            ["concept"]
        );
        assert_eq!(
            full.metadata
                .structural_targets_for(BELONGS_FIELD)
                .iter()
                .map(EntryAddress::as_str)
                .collect::<Vec<_>>(),
            ["structural"]
        );
        let tide = full.metadata.meta.tide.unwrap();
        assert!(tide.to.lake);
        assert!(tide.from.lake);
        assert!(tide.from.anchor);
        assert!(tide.clique.lake);
    }

    #[test]
    fn intrinsic_default_entries_set_intrinsic_meta_type() {
        let name = spec(NAME_FIELD).entry(&StructuralSettings::default()).unwrap();
        let desc = spec(DESC_FIELD).entry(&StructuralSettings::default()).unwrap();

        assert_eq!(name.metadata.meta.entry_type, Some(EntryMetaType::Intrinsic));
        assert_eq!(desc.metadata.meta.entry_type, Some(EntryMetaType::Intrinsic));
    }

    #[test]
    fn init_creates_only_missing_selected_defaults() {
        let temp = tempfile::tempdir().unwrap();
        let lake = temp.path().join("lake");
        EntryDirectory::new(&lake).init().unwrap();
        let config_path = temp.path().join("Sirno.toml");

        let defaults = EntryDefaults::load(&config_path, Some(&lake)).unwrap();
        let error = defaults.init(&["bogus".to_owned()]).unwrap_err();
        assert!(matches!(error, CommandError::UnknownDefaultEntry(id) if id == "bogus"));

        assert_eq!(
            defaults.init(&["structural".to_owned(), "concept".to_owned()]).unwrap(),
            ExitCode::SUCCESS
        );
        assert!(lake.join("structural.md").exists());
        assert!(!lake.join("belongs.md").exists());

        assert_eq!(
            EntryDefaults::load(&config_path, Some(&lake)).unwrap().init(&[]).unwrap(),
            ExitCode::SUCCESS
        );
        let reloaded = EntryDefaults::load(&config_path, Some(&lake)).unwrap();
        assert!(reloaded.rows.iter().all(|row| row.status != EntryDefaultStatus::Missing));
    }

    #[test]
    fn rows_report_missing_and_category_marker_status() {
        let mut concept_metadata =
            crate::entry::seed_intrinsic_metadata("Concept", "A concept.").unwrap();
        concept_metadata.push_structural_target(CATEGORY_FIELD, entry_address("meta"));
        let concept = Entry::new(entry_address("concept"), concept_metadata, "");
        let meta = Entry::new(
            entry_address("meta"),
            crate::entry::seed_intrinsic_metadata("Meta", "Meta.").unwrap(),
            "",
        );

        let rows = default_entry_rows(&[concept, meta], &StructuralSettings::default());

        let meta = rows.iter().find(|row| row.spec.id == "meta").unwrap();
        let category = rows.iter().find(|row| row.spec.id == "category").unwrap();
        assert_eq!(meta.status, EntryDefaultStatus::NeedsCategoryMarker);
        assert_eq!(category.status, EntryDefaultStatus::Missing);
    }
}
