//! Bundled skill inventory shared by MCP resources and wrapper installation.
//!
//! Each resource has one source entry and full template.
//! Wrapper packages are synthesized from their template frontmatter and MCP resource URI.

use std::path::{Path, PathBuf};

const SKILL_RESOURCE_URI_PREFIX: &str = "sirno://skills/";
const AGENT_SKILL_ROOT: &str = ".agents/skills";
pub(crate) const CLAUDE_SKILL_ROOT: &str = ".claude/skills";
pub(crate) const CLAUDE_ROOT_LINK_SOURCE: &str = "../.agents/skills";

/// One embedded skill resource and its optional installed wrapper.
#[derive(Clone, Copy, Debug)]
pub(crate) struct BundledSkill {
    /// Stable resource and package name.
    pub(crate) name: &'static str,
    /// Lake entry that owns the embedded template artifact.
    pub(crate) entry_id: &'static str,
    /// Human-readable MCP resource title.
    pub(crate) title: &'static str,
    /// MCP resource description.
    pub(crate) description: &'static str,
    /// Full procedure before active-project metadata is injected.
    pub(crate) template: &'static str,
    installs_wrapper: bool,
}

macro_rules! bundled_skill {
    (resource, $name:literal, $entry:literal, $title:literal, $description:literal) => {
        BundledSkill {
            name: $name,
            entry_id: $entry,
            title: $title,
            description: $description,
            template: include_str!(concat!(
                "../.sirno/lake/.artifacts/",
                $entry,
                "/SKILL.full.template.md"
            )),
            installs_wrapper: false,
        }
    };
    (wrapper, $name:literal, $entry:literal, $title:literal, $description:literal) => {
        BundledSkill {
            installs_wrapper: true,
            ..bundled_skill!(resource, $name, $entry, $title, $description)
        }
    };
}

// sirno:witness:agent-skills:begin
const BUNDLED_SKILLS: &[BundledSkill] = &[
    // sirno:witness:design-doc-writer-skill:begin
    bundled_skill!(
        resource,
        "design-doc-writer",
        "design-doc-writer-skill",
        "Design Doc Writer",
        "Full design-doc-writer skill text."
    ),
    // sirno:witness:design-doc-writer-skill:end
    bundled_skill!(
        wrapper,
        "sirno-editor",
        "repository-editing-discipline",
        "Sirno Editor",
        "Full Sirno editor skill text."
    ),
    bundled_skill!(
        wrapper,
        "sirno-narrative-session",
        "narrative-session-discipline",
        "Sirno Narrative Session",
        "Full Sirno narrative-session skill text."
    ),
    bundled_skill!(
        wrapper,
        "sirno-skill-synthesizer",
        "skill-synthesis-discipline",
        "Sirno Skill Synthesizer",
        "Full Sirno skill-synthesizer text."
    ),
    bundled_skill!(
        wrapper,
        "sirno-curator",
        "lake-curation-discipline",
        "Sirno Curator",
        "Full Sirno curator skill text."
    ),
    bundled_skill!(
        wrapper,
        "sirno-finalizer",
        "finalization-discipline",
        "Sirno Finalizer",
        "Full Sirno finalizer skill text."
    ),
];

impl BundledSkill {
    /// Return every MCP skill resource in its published order.
    pub(crate) fn all() -> &'static [Self] {
        BUNDLED_SKILLS
    }

    /// Find the bundled resource with an exact URI.
    pub(crate) fn for_uri(uri: &str) -> Option<&'static Self> {
        let name = uri.strip_prefix(SKILL_RESOURCE_URI_PREFIX)?;
        Self::all().iter().find(|skill| skill.name == name)
    }

    /// Select only skills that ship an installed wrapper package.
    pub(crate) fn wrapper_packages() -> impl Iterator<Item = BundledSkillWrapper<'static>> {
        Self::all()
            .iter()
            .filter(|skill| skill.installs_wrapper)
            .map(|skill| BundledSkillWrapper { skill })
    }

    /// Return the stable MCP resource URI.
    pub(crate) fn uri(&self) -> String {
        format!("{SKILL_RESOURCE_URI_PREFIX}{}", self.name)
    }

    /// Return the source template path with portable forward-slash spelling.
    pub(crate) fn template_path(&self) -> String {
        format!(".sirno/lake/.artifacts/{}/SKILL.full.template.md", self.entry_id)
    }

    fn frontmatter_block(&self) -> &'static str {
        let rest = self
            .template
            .strip_prefix("---\n")
            .expect("bundled skill template must start with YAML frontmatter");
        let end = rest.find("\n---\n").expect("bundled skill template must close YAML frontmatter");
        &self.template[..4 + end + 5]
    }
}

/// A skill selected for wrapper installation.
#[derive(Clone, Copy, Debug)]
pub(crate) struct BundledSkillWrapper<'a> {
    /// Resource whose inventory entry explicitly selects wrapper installation.
    pub(crate) skill: &'a BundledSkill,
}

impl BundledSkillWrapper<'_> {
    /// Synthesize the installed `SKILL.md` wrapper content from template frontmatter.
    pub(crate) fn content(&self) -> String {
        format!(
            "{}\nRead the full skill text from the MCP resource `{}`.\n",
            self.skill.frontmatter_block(),
            self.skill.uri()
        )
    }

    /// Return the installed wrapper path with portable forward-slash spelling.
    pub(crate) fn target_path(&self) -> String {
        format!("{AGENT_SKILL_ROOT}/{}/SKILL.md", self.skill.name)
    }

    /// Return the installed package directory relative to the project root.
    pub(crate) fn agent_skill_path(&self) -> PathBuf {
        Path::new(AGENT_SKILL_ROOT).join(self.skill.name)
    }

    /// Return the optional Claude link path relative to the project root.
    pub(crate) fn claude_skill_path(&self) -> PathBuf {
        Path::new(CLAUDE_SKILL_ROOT).join(self.skill.name)
    }

    /// Return the package directory relative to its Claude link's parent.
    pub(crate) fn claude_link_source(&self) -> PathBuf {
        Path::new("..").join("..").join(self.agent_skill_path())
    }
}
// sirno:witness:agent-skills:end
