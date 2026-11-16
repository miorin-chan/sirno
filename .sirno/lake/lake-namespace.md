---
desc: The domain and lakelet model for namespaced Sirno Lake entries.
name: Lake Namespace
category:
  - concept
belongs:
  - lake
prerequisite:
  - lake
  - entry
---

A *lake namespace* is the folder-backed address space inside a Sirno Lake.

The namespace model separates address syntax from storage ownership:

| Term | Role |
|---|---|
| Entry domain | A non-final entry-address atom used as a namespace prefix. |
| Lakelet | The folder inside the lake that realizes an entry domain. |
| Local lakelet | A project-owned editable lakelet. |
| Glacier | A lakelet owned and populated by upstream crystallization. |

The domain is the name; the lakelet is the storage surface.
For example, `lake/core/design.md` creates the `core.` domain,
uses `lake/core/` as the lakelet, and resolves the entry as `core.design`.
Namespaces can nest: `lake/core/runtime/scheduler.md` creates the `core.runtime.` domain
and resolves the entry as `core.runtime.scheduler`.

Ownership is exclusive at a domain path.
Project-owned files form an implicit local lakelet with no registration in `Sirno.toml`.
An upstream declaration can claim a domain as a glacier,
and crystallization refuses to overwrite a domain while project-owned local files occupy it.

Tide compares entries by flattened entry address,
and Git records the folder history across domains.
