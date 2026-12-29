# Local patches

- Expose `WindowInner::on_scene_rendered` after scene drawing, before flushing/presentation. Popup frame metrics use it because rendering notifiers require graphics API access and silently emit no events on Skia software/Vulkan surfaces. This observes real drawing rather than treating IPC acknowledgement or focus as a frame.

Source: Slint 1.19.1, https://github.com/slint-ui/slint/tree/5d235f5fbf237c74d18c1c6af4dd1821fe46acd0/internal/core
The published crate's Cargo.toml and license files are preserved. Patched files keep upstream formatting (`rustfmt.toml` of the Slint repository: `use_small_heuristics = "Max"`), so the patch can be ported with a three-way merge. The root Cargo.toml applies this copy through `[patch.crates-io]`.

Slint 1.19 accepts `FocusOut` for disabled focus scopes, replacing the former local fix in `items/input_items.rs`.

- Record text replacements as one operation, retaining the selection before editing and the caret after editing.
- Discard redo on new edits and invalidate history when text is replaced externally. Use upstream’s `align_to_text` hook for external assignments, including the synchronous check before undo and redo added in 1.19.
- Group adjacent typing and deletion within one second; break groups at whitespace, navigation, focus changes, paste and composition commits.
- Restore the caret and selection for undo and redo; protect read-only inputs.
- Protect read-only inputs from IME composition and committed text.
- Accept Ctrl+Y and Ctrl+Shift+Z for redo on both Linux and Windows. Slint 1.19 handles Caps Lock in the standard shortcut matcher.
- Normalize text editing shortcuts in native input adapters: keep Latin layout shortcuts, use physical key positions for non-Latin layouts, exclude AltGr and other modified chords.

The history implementation is exercised by `slint-shell` unit tests through the same source file, and by `examples/undo-redo.rs` and `examples/inline-edit.rs` with real Slint widgets.

- Expose a reactive event-loop animation switch: disabled property transitions immediately reach their target, including standard Fluent widgets; animation-tick effects become static. Flickable uses the same switch alongside the upstream system motion preference. The shell applies the accessibility preference in `theme::apply_theme`.

- Flickable wheel handling (`items/flickable.rs`): a wheel capture is released once the wheel has been idle for the filter duration or the pointer has moved, because winit never sends `Ended` for a mouse wheel whose first step is high-resolution (non-discrete); without this the capture lasted forever and the scroll view took every later wheel event. Upstream 1.18 already forwards a new wheel gesture (`TouchPhase::Started`) to the children first, so the former local patch for that was dropped.

- Keep an optional per-window xdg app ID in `WindowInner`, falling back to the global ID. The shell assigns its transient input popups a distinct ID so text destinations can include settings. Unlike winit creation attributes, this identity survives hiding and recreating a Wayland surface.

- Text inputs accept the CUA clipboard keys Shift+Insert (paste), Ctrl+Insert (copy) and Shift+Delete (cut) (`input.rs`, `items/text.rs`). Upstream handles only Ctrl+C/X/V, so text input with the Shift+Insert paste shortcut failed in the application's own fields.

- Add `WindowInner::focus_within` and weak modal boundaries to constrain Tab/Shift+Tab even when a dynamic control loses focus, including Flickable reveal and native focus notifications. Dead upper roots fall back to the remaining modal boundary. The shell owns the modal stack and restores weak initiator references when conditional dialogs disappear.
- Reveal newly focused items immediately, as in Slint 1.18. This keeps keyboard navigation in long menus usable during rapid key repeats.

- Expose modal-aware `WindowInner::focus_outside` so composite widgets leave their entire subtree on Tab/Shift+Tab without transiently focusing skipped children.
- Expose the existing `ItemRc::is_visible_or_clipped_by_flickable` predicate for shell composite navigation, so offscreen targets can receive focus and reveal themselves.
- Retain a bounded weak focus history and expose `WindowInner::recent_focus`. Modal frames can recover their external initiator when a child autofocuses during construction, while preserving that child as the preferred initial focus.

- Resolve comma-separated font families in order in both Fontique metrics and Parley shaping, then use the existing system fallback families. Tecloid uses this to pair its bundled emoji and symbol fonts.

- Track the text property directly in label layout (`items/text.rs`). When Skia drops the shaping cache during surface recreation, subsequent translation changes still invalidate the widths of previously measured labels.
