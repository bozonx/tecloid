# UI principles

Design and layout rules for the Slint settings UI and popups. Review new or
modified UI against these rules before merging.

## Color

- **Destructive actions are not red.** Delete and Remove buttons and menu items
  use the standard text and icon color. Confirmation dialogs already protect
  against accidental deletion; red is reserved for errors. Shared controls
  intentionally have no `danger` property — do not add one.
- `Theme.error` is reserved for error messages, invalid values, and failed states.
- All colors and metrics must come from `apps/slint-shell/ui/theme.slint`. Every
  theme (system, light, dark, E-ink, and high contrast) must remain readable.

## Layout

- Buttons size to their content; a short list of buttons must not stretch to fill
  available space.
- Small inline actions (such as clear or reveal) sit inside the input field on
  the right rather than as full-width buttons.
- Info icons next to a field are vertically centered with the field.

## Navigation

- A top-bar tab is highlighted only on its own page, not on nested detail pages.

## Text

- All user-visible text goes through `@tr(...)`; Rust sends `i18n::Msg` rather
  than pre-formatted strings (see [i18n.md](i18n.md)).
