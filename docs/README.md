# Developer documentation

Technical documentation for contributors and AI coding agents.
User-facing documentation lives on the documentation site (`site/`).
Agent-specific rules and workflow constraints are in [AGENTS.md](../AGENTS.md).

## Core references

| Document | Contents |
| --- | --- |
| [architecture.md](architecture.md) | Crate layout, processes, IPC, config flow, events, mapper, and popups |
| [development.md](development.md) | Environment setup, device permissions, running, CLI, paths, env vars, and troubleshooting |
| [config-format.md](config-format.md) | `config.json` and `.tecloid-keymap` formats, compatibility contract, and JSON Schemas |
| [platforms.md](platforms.md) | Capability matrix, Linux (KDE, GNOME, Cinnamon/X11) and Windows details, adding backends |

## UI and localization

| Document | Contents |
| --- | --- |
| [ui-principles.md](ui-principles.md) | Design and layout rules for the Slint settings UI and popups |
| [i18n.md](i18n.md) | Translation workflow, `@tr`, `i18n::Msg`, PO catalog rules, and terminology |

## Testing and releases

| Document | Contents |
| --- | --- |
| [testing.md](testing.md) | Test levels (L0–L5), everyday checks, UI scenarios, mapper e2e, and VM stands |
| [manual-acceptance.md](manual-acceptance.md) | Manual acceptance scope, operator checklist, expected results, and hardware checks |
| [release.md](release.md) | Release flow, compatibility gate, `CHANGELOG.md`, artifacts, and CI workflow |
| [popup-text-latency.md](popup-text-latency.md) | Benchmark report for Emoji popup insertion latency across desktop environments |

## Elsewhere in the repository

- `apps/slint-shell/vendor/*/PATCHES.md` — patches applied to vendored crates (`i-slint-core`, `spell-framework`)
- [apps/slint-shell/ui/widgets/README.md](../apps/slint-shell/ui/widgets/README.md) — local trimmed copy of Slint Fluent widgets
- [schemas/](../schemas/) — published JSON Schemas and compatibility contract snapshots
- [SECURITY.md](../SECURITY.md) — security policy and vulnerability reporting
