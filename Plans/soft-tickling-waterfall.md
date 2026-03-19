# Plan: Integrate Leptodon UI Toolkit + Full Migration

## Context

iron-track currently uses hand-rolled Tailwind CSS utility classes (`.btn-primary`, `.input-field`, `.badge-*`, etc.) for all UI elements. This works but produces inconsistent styling and requires maintaining custom component classes manually. **Leptodon** (v1.0.0) is a Leptos 0.8 UI component library (Flowbite-inspired, Tailwind-based) that provides typed, reusable components. Since iron-track already uses Leptos 0.8 + Tailwind, Leptodon is a natural fit to replace the custom CSS layer with proper Rust components.

Goal: Add Leptodon as a dependency and progressively migrate all UI to use Leptodon components.

---

## Phase 1: Dependency Setup

### 1.1 Update `Cargo.toml`

**File:** `/home/thilo/workspace/iron-track/Cargo.toml`

```toml
# Add to [dependencies]:
leptodon = { version = "1", default-features = false }

# Pin wasm-bindgen to match Leptodon's requirement:
wasm-bindgen = { version = "=0.2.108", optional = true }
```

Update feature flags:
- `hydrate`: add `"leptodon/hydrate"`
- `ssr`: add `"leptodon/ssr"`

### 1.2 Configure Tailwind to scan Leptodon sources

**File:** `/home/thilo/workspace/iron-track/tailwind.config.js`

Leptodon's Tailwind classes must be in the content scan or they'll be purged. Check the leptodon-starter repo's approach — likely needs a codegen step or a glob pointing at the cargo registry path:

```js
content: {
    relative: true,
    files: [
        "*.html",
        "./src/**/*.rs",
        // Leptodon source in cargo registry (path varies by version)
        "${CARGO_HOME:-~/.cargo}/registry/src/*/leptodon-1.*/src/**/*.rs",
    ],
},
```

If the glob doesn't work with Tailwind, use Leptodon's `demo/codegen` pattern to generate a `.tailwind` file containing all Leptodon source for scanning.

### 1.3 Verify compilation

- Run `cargo leptos build` — confirm both SSR and hydrate targets compile
- Run `cargo tree -d` — check for conflicting `wasm-bindgen`, `web-sys`, `reactive_stores` versions
- Inspect generated CSS — confirm Leptodon class names appear (not purged)

---

## Phase 2: Component Mapping

| Current Element | Leptodon Replacement | Location(s) |
|---|---|---|
| `.btn-primary/secondary/danger/accent` | `<Button color=.../>` | All pages |
| `.input-field` / `<input>` | `<Input />` | login, register, profile, template_editor, set_row |
| `<textarea>` | `<Textarea />` | template_editor |
| `Loading` component (spinner div) | `<Spinner />` | `components/loading.rs` |
| `MuscleGroupBadge` (`.badge-*`) | `<Badge color=... />` | `components/muscle_group_badge.rs`, exercises, history |
| Error alert divs | `<Toast />` | login, register |
| User initial circle (profile) | `<Avatar />` | profile.rs |
| Filter pill toggles | `<ButtonGroup />` | exercises, progress |
| **Keep custom** (domain-specific) | Use Leptodon primitives internally | sidebar, nav, set_row, timer, workout_card, exercise_card, progress_chart |

---

## Phase 3: Migration Order (6 Waves)

### Wave 1 — Validate integration (lowest risk)
1. **`src/components/loading.rs`** — Replace spinner div with `<Spinner />`
2. **`src/components/muscle_group_badge.rs`** — Replace `.badge-*` spans with `<Badge />`
3. **`src/pages/profile.rs`** — Replace avatar div with `<Avatar />`, inputs with `<Input />`, buttons with `<Button />`

### Wave 2 — Form pages
4. **`src/pages/login.rs`** — `<Input />` for fields, `<Button />` for submit, `<Toast />` for errors
5. **`src/pages/register.rs`** — Same pattern as login
6. **`src/pages/template_editor.rs`** — `<Input />`, `<Textarea />`, `<Button />`

### Wave 3 — List/card pages
7. **`src/pages/exercise_detail.rs`** — `<Badge />` for tags
8. **`src/pages/exercises.rs`** — `<ButtonGroup />` for filters, `<Badge />` in cards
9. **`src/components/workout_card.rs`** — `<Badge />` for status
10. **`src/pages/history.rs`** — `<Badge />` for session badges
11. **`src/pages/session_detail.rs`** — `<Badge />` for stats

### Wave 4 — Interactive components
12. **`src/components/set_row.rs`** — `<Input />` for weight/reps, `<Checkbox />` or `<Toggle />` for completion
13. **`src/components/timer.rs`** — `<Button />` + `<ButtonGroup />` for presets
14. **`src/pages/active_workout.rs`** — `<Button />` for actions
15. **`src/pages/progress.rs`** — `<ButtonGroup />` for tab toggles

### Wave 5 — Navigation shell
16. **`src/components/nav.rs`** — Evaluate `leptodon::Navbar`; if too rigid, keep custom with `<Button />` for hamburger
17. **`src/components/sidebar.rs`** — Keep custom layout, use `<Button />` for CTA, `<Icon />` for nav icons
18. **`src/app.rs`** — Add `<DarkMode />` provider at root

### Wave 6 — CSS cleanup
19. **`style/tailwind.css`** — Remove replaced `@layer components` classes: `.btn-primary`, `.btn-secondary`, `.btn-danger`, `.btn-accent`, `.input-field`, `.badge`, `.badge-blue/green/red/yellow/gray`
20. Remaining pages (`home.rs`, `start_workout.rs`, `templates.rs`) — Replace any leftover inline button classes
21. Keep iron-track-specific classes: `.card`, `.sidebar-item`, `.sidebar-item-active`, `.section-header`, `.list-item`, `.empty-state`, `.gradient-hero`

---

## Phase 4: Risks & Mitigations

| Risk | Mitigation |
|---|---|
| Tailwind purging Leptodon classes | Verify with CSS inspection after Phase 1; fall back to codegen approach from leptodon-starter |
| `wasm-bindgen` pin conflict | Pin to `=0.2.108` in Cargo.toml; ensure `wasm-bindgen-cli` matches |
| Dark theme mismatch (iron-track uses custom surface/accent palette) | Leptodon uses Flowbite theming; may need to override Leptodon's color tokens in tailwind.config.js or use `class` props to apply iron-track colors |
| Leptodon Badge color enum vs iron-track's arbitrary colors | Map muscle groups to Leptodon's supported color variants; if insufficient, use `class` prop for custom styling |

---

## Verification

After each wave:
1. `cargo leptos build` — compiles for both targets
2. Browser test — components render correctly with Leptodon styling
3. No hydration mismatch warnings in browser console
4. Interactive elements (inputs, buttons, toggles) function correctly

Final verification:
- Full login/register flow
- Create workout template, start workout, log sets, complete workout
- Exercise filters toggle correctly
- Timer start/pause/reset works
- Sidebar navigation and mobile hamburger menu work
- Dark mode renders consistently

---

## Critical Files

- `/home/thilo/workspace/iron-track/Cargo.toml` — Add dependency, pin wasm-bindgen, update features
- `/home/thilo/workspace/iron-track/tailwind.config.js` — Add Leptodon source scanning
- `/home/thilo/workspace/iron-track/style/tailwind.css` — Remove replaced custom classes (Wave 6)
- `/home/thilo/workspace/iron-track/src/components/loading.rs` — First migration target
- `/home/thilo/workspace/iron-track/src/pages/login.rs` — Pattern-setting form migration
- `/home/thilo/workspace/iron-track/src/components/set_row.rs` — Most complex component migration
