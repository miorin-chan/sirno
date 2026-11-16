---
desc: The folder-backed domain model for namespaced Sirno Lake entries.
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

Non-final atoms of an *entry address* form entry domains realized as subdirectories under the lake root:

- `lake/core/design.md` creates the `core.` domain and resolves the entry as `core.design`.
- `lake/core/runtime/scheduler.md` creates the `core.runtime.` domain
  and resolves the entry as `core.runtime.scheduler`.

Paths beginning with `.` at the lake root are reserved for built-in directories such as `.artifacts`.
Tide compares entries by flattened entry address,
and Git records folder history across domains.
