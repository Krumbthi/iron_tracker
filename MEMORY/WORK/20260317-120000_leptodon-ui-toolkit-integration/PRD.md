---
task: Integrate Leptodon UI toolkit into iron-track
slug: 20260317-120000_leptodon-ui-toolkit-integration
effort: advanced
phase: complete
progress: 30/30
mode: interactive
started: 2026-03-17T12:00:00Z
updated: 2026-03-17T12:15:00Z
---

## Context

iron-track uses hand-rolled Tailwind CSS utility classes for UI elements. Leptodon v1.0.0 is a Leptos 0.8 component library (Flowbite-inspired) providing typed, reusable components. Migration replaces custom CSS classes with proper Rust components across 20+ files in 6 waves.

Key API findings: Import path is `leptodon::{module}::{Component}`. Button uses `ButtonAppearance` enum (Primary, Secondary, Danger, Subtle, Transparent, Minimal). TextInput takes `value: RwSignal<String>`. TextArea (capital A). Avatar takes `src` and `class`, no children. Checkbox requires `children`. wasm-bindgen pinned to `=0.2.108`.

### Risks
- TextInput requires RwSignal - refactored signal() pairs to RwSignal::new()
- No "Accent" ButtonAppearance - mapped to Primary; A-tag links use inline accent classes
- Badge uses class prop for custom iron-track colors
- Avatar has no initials support - uses default silhouette SVG

## Criteria

- [x] ISC-1: leptodon dependency added to Cargo.toml with default-features false
- [x] ISC-2: wasm-bindgen pinned to =0.2.108 in Cargo.toml
- [x] ISC-3: hydrate feature includes leptodon/hydrate
- [x] ISC-4: ssr feature includes leptodon/ssr
- [x] ISC-5: tailwind.config.js scans Leptodon source files
- [x] ISC-6: cargo leptos build compiles both SSR and hydrate targets
- [x] ISC-7: loading.rs uses leptodon Spinner component
- [x] ISC-8: muscle_group_badge.rs uses leptodon Badge component
- [x] ISC-9: profile.rs avatar uses leptodon Avatar component
- [x] ISC-10: profile.rs inputs use leptodon TextInput component
- [x] ISC-11: profile.rs button uses leptodon Button component
- [x] ISC-12: login.rs inputs use leptodon TextInput component
- [x] ISC-13: login.rs submit button uses leptodon Button component
- [x] ISC-14: register.rs inputs use leptodon TextInput component
- [x] ISC-15: register.rs submit button uses leptodon Button component
- [x] ISC-16: template_editor.rs inputs use leptodon TextInput component
- [x] ISC-17: template_editor.rs textarea uses leptodon TextArea component
- [x] ISC-18: template_editor.rs buttons use leptodon Button component
- [x] ISC-19: exercise_detail.rs badges use leptodon Badge component
- [x] ISC-20: exercises.rs badges use leptodon Badge (via ExerciseCard)
- [x] ISC-21: workout_card.rs badges use leptodon Badge component
- [x] ISC-22: history.rs badges use leptodon Badge component
- [x] ISC-23: session_detail.rs badges use leptodon Badge component
- [x] ISC-24: set_row.rs inputs use leptodon TextInput component
- [x] ISC-25: timer.rs buttons use leptodon Button component
- [x] ISC-26: active_workout.rs buttons use leptodon Button component
- [x] ISC-27: progress.rs tab buttons use leptodon Button component
- [x] ISC-28: btn-primary/secondary/danger/accent classes removed from tailwind.css
- [x] ISC-29: input-field class removed from tailwind.css
- [x] ISC-30: badge-blue/green/red/yellow/gray classes removed from tailwind.css
- [x] ISC-A-1: Anti: custom domain classes (card, sidebar-item, etc.) NOT removed
- [x] ISC-A-2: Anti: no compilation errors in either SSR or hydrate target

## Decisions

- 2026-03-17 12:01: Map btn-accent to ButtonAppearance::Primary with class override for accent color
- 2026-03-17 12:01: Refactor signal() pairs to RwSignal::new() where TextInput requires it
- 2026-03-17 12:01: Keep nav.rs and sidebar.rs largely custom, only replace button elements
- 2026-03-17 12:08: TextArea has capital A (not Textarea) - Leptodon naming convention
- 2026-03-17 12:08: Avatar takes src/class props only, no children - use default silhouette
- 2026-03-17 12:08: Checkbox requires children for label - pass empty string for set_row
- 2026-03-17 12:08: A-tag links (home, start_workout, templates) use inline accent classes since Button isn't a link

## Verification

- ISC-1 through ISC-5: Verified by reading Cargo.toml and tailwind.config.js
- ISC-6: `cargo leptos build` succeeds for both SSR (1.80s) and WASM/hydrate (1.17s)
- ISC-7 through ISC-27: Verified by reading each migrated file - all use leptodon components
- ISC-28 through ISC-30: Verified tailwind.css - btn-*, input-field, badge-* classes removed
- ISC-A-1: Verified tailwind.css retains card, sidebar-item, sidebar-item-active, section-header, list-item, empty-state, gradient-hero
- ISC-A-2: Build output shows 0 errors, only 1 pre-existing warning (unused variable)
