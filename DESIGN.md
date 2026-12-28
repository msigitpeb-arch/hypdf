---
name: Hyper PDF
description: Offline desktop PDF tools in light and dark themes
colors:
  light:
    page: "#F4F5F7"
    side: "#FFFFFF"
    card: "#FFFFFF"
    row: "#F8F9FA"
    raised: "#EFEFF2"
    raised-hover: "#E6E7EB"
    line: "#E4E4E7"
    control: "#71717A"
    strong: "#18181B"
    text: "#18181B"
    muted: "#52525B"
    primary: "#18181B"
    on-primary: "#FFFFFF"
    primary-hover: "#3F3F46"
    active: "#18181B"
    on-active: "#FFFFFF"
    focus: "#0051D5"
    selected: "#DBE1FF"
    success: "#166534"
    warning: "#92400E"
    danger: "#BA1A1A"
    danger-fill: "#BA1A1A"
    on-danger-fill: "#FFFFFF"
    lime: "#D4E472"
    pink: "#F5D0EC"
    pink-field: "#FDECEF"
    periwinkle: "#DBE1FF"
  dark:
    page: "#0E0E0E"
    side: "#141313"
    card: "#1C1B1C"
    row: "#201F20"
    raised: "#2B2A2A"
    raised-hover: "#353435"
    line: "#47464B"
    control: "#919095"
    strong: "#E5E2E1"
    text: "#E5E2E1"
    muted: "#C8C5CB"
    primary: "#FFB0CD"
    on-primary: "#640039"
    primary-hover: "#FFC4D9"
    active: "#C8C5CA"
    on-active: "#303033"
    focus: "#B4C5FF"
    selected: "#1F2A4D"
    success: "#4ADE80"
    warning: "#FBBF24"
    danger: "#FFB4AB"
    danger-fill: "#FFB4AB"
    on-danger-fill: "#690005"
    lime: "#1C1B1C"
    pink: "#1C1B1C"
    pink-field: "#201F20"
    periwinkle: "#1C1B1C"
  shared:
    paper: "#FFFFFF"
    mark: "#0051D5"
    on-mark: "#FFFFFF"
    edit: "#2563EB"
    organize: "#15803D"
    to-pdf: "#DB2777"
    from-pdf: "#B45309"
    optimize: "#7C3AED"
    password: "#0E7490"
    on-category: "#FFFFFF"
typography:
  headline:
    fontFamily: "'Red Hat Text', 'Segoe UI', system-ui, sans-serif"
    fontSize: "28px"
    fontWeight: 600
    lineHeight: "36px"
  title:
    fontFamily: "'Red Hat Text', 'Segoe UI', system-ui, sans-serif"
    fontSize: "20px"
    fontWeight: 600
    lineHeight: "28px"
  card-title:
    fontFamily: "'Red Hat Text', 'Segoe UI', system-ui, sans-serif"
    fontSize: "16px"
    fontWeight: 600
    lineHeight: 1.5
  body:
    fontFamily: "'Radio Canada Big', 'Segoe UI', system-ui, sans-serif"
    fontSize: "15px"
    fontWeight: 400
    lineHeight: 1.5
  label:
    fontFamily: "'Radio Canada Big', 'Segoe UI', system-ui, sans-serif"
    fontSize: "14px"
    fontWeight: 500
    lineHeight: 1.43
  mono:
    fontFamily: "'Spline Sans Mono', ui-monospace, monospace"
    fontSize: "12px"
    fontWeight: 500
rounded:
  thumb: "8px"
  control: "12px"
  row: "16px"
  card: "24px"
  pill: "999px"
---

# Design System: Hyper PDF

Visual reference: [home-light.png](docs/design/home-light.png), [home-dark.png](docs/design/home-dark.png),
[states-light.png](docs/design/states-light.png), and [states-dark.png](docs/design/states-dark.png).
The tool grid idea came from BentoPDF.

## Overview

A calm desktop workspace with a sidebar on Home and Recent Files, and a single focused panel on tool
pages. Pick a tool, drop files, press one primary button. Every tool page keeps the same order so
learning one teaches all of them.

**Key characteristics:**
- Light and dark themes (`:root` and `:root[data-theme='dark']`), switched from the sidebar
- Neutral surfaces with colour reserved for category icons, status, and focus
- Flat at rest; shadows only on floating overlays (`--shadow`)
- Title Case for tool names and headings
- The result always says whether anything changed

## Colors

- **Surfaces:** `--page` for the window, `--side` for the sidebar and tool header, `--card` for
  panels, dialogs, and cards, `--row` for rows inside a card, inputs, and the dropzone, `--raised`
  and `--raised-hover` for secondary buttons and badges.
- **Lines:** `--line` for decorative borders; `--control` for borders of inputs, checkboxes, and
  the dropzone. `--control` is never used for text, because it reaches only 4.43:1 on `--page` in light.
- **Text:** `--strong` for headings, names, and text on `--raised`; `--text` for body text;
  `--muted` for secondary text on every surface.
- **Actions & Selection:** `--primary` / `--on-primary` (`--primary-hover`) for the one main
  button; `--active` / `--on-active` for the active segment, active tool, and selection ticks;
  `--focus` for focus rings, links, thumbnail selection borders, and progress bars; `--selected` for
  selected or dragged-over backgrounds.
- **Status:** `--success`, `--warning`, `--danger`, plus `--danger-fill` / `--on-danger-fill` for
  the filled delete badge. Always pair status colour with an icon and words.
- **Shared across themes:** `--paper` (`#FFFFFF`) for PDF pages and signatures, which are always
  white; `--mark` (`#0051D5`) and `--on-mark` (`#FFFFFF`) for selection borders, handles, and hover
  boxes drawn on a white PDF page; category fills (`--edit`, `--organize`, `--to-pdf`, `--from-pdf`,
  `--optimize`, `--password`) with `--on-category` (`#FFFFFF`) icons; top card fills (`--lime`,
  `--pink`, `--periwinkle` in light; all `#1C1B1C` in dark).

## Typography

All fonts are bundled as Latin WOFF2/CSS and never loaded from the network.

- **Headings & tool names (`--font-heading`):** Red Hat Text 600. `h1` 28px/36px, `h2` 20px/28px,
  `h3` 16px.
- **Body & controls (`--font-body`):** Radio Canada Big 400, 500, 600. Body 15px/1.5; labels and
  secondary buttons 14px/500; hints 12px or 14px.
- **Counts & `<kbd>` (`--font-mono`):** Spline Sans Mono 500, 12px, tabular numerals. File names
  shorten in the middle so the extension and ending stay visible.
- **Rule:** `--font-mono` is only for numbers, sizes, counts, and key names; sentences and file names use `--font-body`. Use tabular numerals only with it; in the body font they widen the spaces.

## Layout

Default window 1280 × 800, minimum 900 × 600. Home fills the window up to 1680px of content, centred beyond that; tool pages stop at 1280px.

- **Home & Recent Files:** 240px sidebar with search (`Ctrl+K`), categories, recent files, update
  button above the light/dark switch at the bottom. Three top cards (Workflow Builder, Quick Drop,
  Recent Files; Quick Drop and Recent Files appear only once they work), then grouped tool cards.
- **Tool pages:** 64px `--side` header, no sidebar.
  - **Form tools** (Merge by file, Split, Compress, Extract): centred `--card` panel, 672px.
  - **Page tools** (Merge by page, Split by picking pages, Crop, Delete, Duplicate & Organize,
    Multi Tool): full width up to 1280px; thumbnails scroll while toolbar and primary button stay in view.
  - **Workflow:** files left, steps right, full width; one column below 1000px.

Only finished tools are shown. No "coming soon" cards.

## Quick Drop

- **Home card:** `--pink` card (in dark mode `--card` with `--lime-line` border) in the top row beside Workflow Builder and Recent Files (`1.1fr 1fr 1fr` at 1260px+; below that Workflow Builder spans full width above Quick Drop and Recent Files). Shows `upload-simple` disc on the left, "Quick Drop", "See the tools that fit.", and a full-width 52px button ("Choose PDF or Image") with a 1px dashed `--control` border on `--pink-field`. While dragging over, the button switches to a solid `--focus` border on `--selected` with "Release to add N file(s)"; while opening, "Opening" (disabled).
- **Files added:** Full-width `--card` panel above the tool panels with heading ("N PDFs added" / "N images added"), text ("Choose what to do with them." / "it."), up to three file names in `--font-body` (plus "and N more"), mono page/image count and size (for one locked PDF, "Locked" in body font followed by mono size), and "Add More" / "Clear" buttons. Filters the tool panels and Workflow Builder below to only fitting tools, and hides Recent Files. Errors and skipped files appear below in `--danger` (`role="alert"`).

## Recent Files

- **Home card:** `--periwinkle` card beside Workflow Builder (`1.1fr` to `1fr`, stacked below 1100px) with `clock-counter-clockwise` disc, up to three recent tool tiles, and "View All".
- **Sidebar:** "Recent Files" nav row below a divider, followed by up to three compact file shortcuts (24px tile, file name, short description).
- **Recent Files view:** Search field and "Clear List" button in the header, category filter pills, and one `--card` panel per local calendar day (`Today`, `Yesterday`, `Earlier This Week`, `Older`). Missing files use a `--danger` border and offer "Find File" and "Remove".

## Elevation & Shapes

- **Elevation:** Flat everywhere except floating elements (UpdateCard, LineEditor), which use
  `--shadow`. No gradients, glows, or glass.
- **Radii:** 24px for panels and cards; 16px for rows and dropzone; 12px for controls and icon
  buttons; 8px for thumbnails and small badges; 999px for chips and `.primary` / `.secondary` text
  buttons.
- **Motion:** Transitions 150ms; `prefers-reduced-motion` removes movement. Home cards do not lift on
  hover; their border becomes `--control`. Focus ring is 2px `--focus` with 2px offset.

**Icons:** Phosphor Regular (MIT) only, white (`--on-category`) on category badges, 20px in buttons.

| Tool | Icon | Tool | Icon |
|---|---|---|---|
| Edit PDF | `pencil-simple` | Split PDF | `scissors` |
| Sign PDF | `signature` | Compress PDF | `lightning` |
| Page Numbers | `hash` | OCR | `scan` |
| Header & Footer | `align-top` | Crop PDF | `crop` |
| Watermark | `stamp` | Extract Pages | `squares-four` |
| JPG to PDF | `image` | Delete Pages | `trash` |
| PDF to JPG | `file-jpg` | Duplicate & Organize | `files` |
| Protect PDF | `lock-simple` | PDF Multi Tool | `stack` |
| Unlock PDF | `lock-simple-open` | Workflow Builder | `flow-arrow` |
| Merge PDF | `browsers` | | |

**App icon:** Fold, from the Hyper PDF Fold kit 1.0: four folded pages in `#110927` on `#fcf2a7`.
Keep it square with a quarter of its size clear around it and no text or badge.

## Components

Every control has rest, hover, focus, active, and disabled (50% opacity with reason nearby) states.

- **Tool card:** Icon on category colour, Title Case name, one-line subtitle. Hover sets border to
  `--control`.
- **Tool page:** Always in this order: back link (`--focus`), title, one-sentence description,
  dropzone or files, options, primary button, result.
- **Dropzone:** Dashed `--control` border on `--row`, upload icon, "Click to select files or drag
  and drop", "Files stay on this computer." Drag-over/hover uses `--focus` border and `--selected`
  background. Shrinks to an "Add files" button once files are loaded; files drop anywhere.
- **File row:** `--row` background, drag handle, name, mono page count and size, range field, remove
  button. Alt+Up/Down moves the focused row. Locked or damaged files show `--danger` text and how
  to fix it.
- **Page thumbnail:** 150px wide on `--card`, `--focus` border and `--selected` fill when selected,
  `--active` / `--on-active` check badge. Marked for deletion: `--danger` border, dimmed page, and
  `--danger-fill` / `--on-danger-fill` badge. Duplicate, rotate, and delete appear on hover/focus.
  Keyboard: Shift+click range, Ctrl+A all, Delete remove, Ctrl+Z/Y undo/redo, R/Shift+R rotate,
  Ctrl+D duplicate. "New file" badge marks split points.
- **Workflow step:** File-style `--row` with drag handle, icon, number, name, mono output count, and
  settings below. Invalid steps get a `--danger` border and reason. Compress and Zip stay last.
- **Segmented control:** `--row` track, active segment uses `--active` / `--on-active`.
- **Page editor:** White `--paper` page beside a 320px options column. Text lines and selection
  boxes use `--mark` (`color-mix(in srgb, var(--mark) 15%, transparent)` fill). PDF ink colours:
  `#ffd60a`, `#30b45a`, `#1f6feb`, `#d92d20`, `#000000`.
- **Signature:** Drawn, typed (Marck Script, Caveat, Allura), or uploaded on white `--paper`. Placed
  signatures use `--mark` outline and `--on-mark` / `--mark` resize handle; arrow keys move, +/-
  resize, Delete removes.
- **Progress:** Replaces the primary button in place with step name, `--focus` bar, count, Cancel.
- **Result:** Replaces options after a run: size/limit check, page comparison check, what changed,
  worst areas (before/after), grouped losses, Open file, Show in folder, Start over.
- **Update card:** Floating bottom right (380px, `--card`, `--shadow`), triggered only by buttons.

### Tool options

| Tool | Options |
|---|---|
| Sign | Draw, type or image; black or blue; copy to every page |
| JPG to PDF | Order and rotate; A4, Letter or same as image; margin none, small or large |
| PDF to JPG | All or chosen pages; JPG or PNG; 96, 150 or 300 DPI |
| Protect / Unlock | New password twice (or password); show password |
| Page Numbers | Top/bottom, left/centre/right; format; pages; first number; size; edge distance |
| Header & Footer | Three top and three bottom texts with page, total and file name; rest as above |
| OCR | Pages |
| Watermark | Text; diagonal or straight; size; strength; grey, red or blue; pages |
| Edit | Edit text, add text, highlight, underline, strike out, rectangle, pen |
| Merge | By file (range per file) or by page (thumbnails) |
| Split | Page range, pick pages, even/odd, every page, every N pages, bookmarks; one or several |
| Compress | Hyper, Small, Medium, Lossless (default) or Target size (MB/KB); optional zip |
| Crop | Drag frame or type margins; this page, chosen pages or all |
| Extract / Delete | Page range or click thumbnails; Extract: one file or one per page |
| Duplicate & Organize | Drag, duplicate, rotate, delete, undo |
| Multi Tool | Several files; organize, empty page, new file here, reverse; one/several/zip; save selected |
| Workflow | Merge, keep, delete, rotate, crop, split, compress, zip; save and open by name |

## Do's and Don'ts

- **Do** name the action on the button ("Merge 3 files"), explain errors with fixes, ask before
  replacing files, and give every drag action a keyboard equivalent.
- **Don't** use `--control` for text, add decorative gradients/glows, hide quality loss behind
  success, or load assets from the network.
