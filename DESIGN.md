---
name: Hyper PDF
description: Offline desktop PDF tools with the look of BentoPDF
colors:
  page: "#222222"
  surface: "#2a2a2a"
  raised: "#383838"
  line: "#444444"
  line-control: "#7a7a7a"
  text-strong: "#ffffff"
  text: "#d1d5db"
  text-muted: "#99a1af"
  text-muted-raised: "#b4b8c0"
  accent: "#5b5ff0"
  accent-hover: "#4f46e5"
  accent-line: "#6366f1"
  accent-icon: "#818cf8"
  link: "#a5b4fc"
  selected: "#38395c"
  success: "#4ade80"
  warning: "#facc15"
  danger: "#f87171"
  danger-fill: "#dc2626"
typography:
  headline:
    fontFamily: "DM Sans, Segoe UI, system-ui, sans-serif"
    fontSize: "24px"
    fontWeight: 700
    lineHeight: 1.33
  title:
    fontFamily: "DM Sans, Segoe UI, system-ui, sans-serif"
    fontSize: "20px"
    fontWeight: 700
    lineHeight: 1.4
  card-title:
    fontFamily: "DM Sans, Segoe UI, system-ui, sans-serif"
    fontSize: "16px"
    fontWeight: 600
    lineHeight: 1.5
  body:
    fontFamily: "DM Sans, Segoe UI, system-ui, sans-serif"
    fontSize: "16px"
    fontWeight: 400
    lineHeight: 1.5
  label:
    fontFamily: "DM Sans, Segoe UI, system-ui, sans-serif"
    fontSize: "14px"
    fontWeight: 500
    lineHeight: 1.43
  hint:
    fontFamily: "DM Sans, Segoe UI, system-ui, sans-serif"
    fontSize: "12px"
    fontWeight: 400
    lineHeight: 1.33
rounded:
  sm: "4px"
  md: "8px"
  lg: "12px"
  full: "9999px"
spacing:
  xs: "4px"
  sm: "8px"
  md: "12px"
  lg: "16px"
  xl: "24px"
  2xl: "32px"
components:
  button-primary:
    backgroundColor: "{colors.accent}"
    textColor: "{colors.text-strong}"
    typography: "{typography.card-title}"
    rounded: "{rounded.md}"
    padding: "12px 32px"
  button-primary-hover:
    backgroundColor: "{colors.accent-hover}"
  button-secondary:
    backgroundColor: "{colors.raised}"
    textColor: "{colors.text-strong}"
    typography: "{typography.label}"
    rounded: "{rounded.md}"
    padding: "8px 16px"
  button-secondary-hover:
    backgroundColor: "{colors.line}"
  tool-card:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.text-strong}"
    rounded: "{rounded.md}"
    padding: "24px"
  tool-panel:
    backgroundColor: "{colors.surface}"
    rounded: "{rounded.lg}"
    padding: "32px"
    width: "672px"
  dropzone:
    backgroundColor: "{colors.page}"
    rounded: "{rounded.lg}"
    height: "256px"
  file-row:
    backgroundColor: "{colors.raised}"
    rounded: "{rounded.md}"
    padding: "12px"
  input:
    backgroundColor: "{colors.raised}"
    textColor: "{colors.text-strong}"
    rounded: "{rounded.md}"
    padding: "10px"
---

# Design System: Hyper PDF

Visual reference: [BentoPDF](https://github.com/alam00000/bentopdf/) 2.8.12, commit `6436bf4`
(AGPL-3.0). We follow its look and write our own code. Its name, logo and marketing pages are
not used.

## Overview

A grid of tools on a dark grey ground. Pick a tool, drop files, press one button. Every tool
page has the same order, so learning one teaches all of them.

**Key characteristics:**
- Dark only, neutral grey, one indigo accent
- Tool grid as the home screen; one centred panel per tool
- Flat at rest; a card lifts only under the pointer
- The result always says whether anything changed

The interface is in English, like the reference.

## Colors

Three greys carry the structure. Indigo marks what can be pressed or is selected.

- **Page** (#222222): window, dropzone, thumbnail background.
- **Surface** (#2a2a2a): cards, panels, dialogs.
- **Raised** (#383838): inputs, file rows, secondary buttons, card borders.
- **Line** (#444444): decorative dividers and row borders.
- **Control line** (#7a7a7a): borders of inputs, checkboxes and the dropzone, on page or
  surface.
- **Text**: strong #ffffff, normal #d1d5db, muted #99a1af. On Raised, muted is #b4b8c0.
- **Accent** (#5b5ff0, hover #4f46e5): primary button. `accent-line` #6366f1 for hover and
  selection borders, `accent-icon` #818cf8 for tool icons and the focus ring, `link` #a5b4fc.
- **Status**: success #4ade80, warning #facc15, danger #f87171. Always with an icon and words.

**Changed from the reference, for contrast.** White on BentoPDF's #6366f1 is 4.47:1, so the
button is one step darker (4.84:1). Its grey-500 hints reach 3.3:1, so hints use #99a1af
(5.5:1 on Surface). Its control borders are nearly invisible, so controls use #7a7a7a (3.3:1).

## Typography

**Font:** DM Sans 400, 500, 600, 700 (OFL), bundled with the app and never loaded from the
network. Fallback: Segoe UI, system-ui.

- **Headline** (700, 24px): tool page title.
- **Title** (700, 20px): category header, dialog title.
- **Card title** (600, 16px): tool name, primary button.
- **Body** (400, 16px): descriptions, at most 65 characters per line.
- **Label** (500, 14px): fields, secondary buttons, file details.
- **Hint** (400, 12px): card subtitle, helper text, page badges.

Page numbers and file sizes use tabular numerals. File names shorten in the middle, so the
extension and the ending stay visible.

## Layout

Minimum window 900 × 600, default 1200 × 800.

- **Header:** 64px, fixed; 32px app icon, app name and version left; "Update to
  0.3.0" right once there is a new version, then "Downloading update" and "Restart to update".
  It opens the update card.
- **Home:** search field (max 512px, centred, Ctrl+K), then categories. Grid of 5 columns, 4
  below 1100px, 3 below 960px; gap 24px; content max 1280px.
- **Form tools** (Merge by file, Split, Compress, Extract): centred panel, 672px.
- **Page tools** (Merge by page, Split by picking pages, Crop, Delete, Duplicate & Organize,
  Multi Tool):
  full width up to 1280px. The thumbnails scroll; toolbar and primary button stay in view.
- **Workflow:** files left, steps right, full width; one column below 1000px.

Only finished tools are shown. No "coming soon" cards.

## Elevation & Depth

Depth comes from the three greys.

- **Card hover:** `0 10px 15px -3px rgba(0,0,0,.2), 0 4px 6px -2px rgba(0,0,0,.1)` with
  `translateY(-5px)`.
- **Dialog:** `0 20px 25px -5px rgba(0,0,0,.4)` over `rgba(0,0,0,.75)`.

Everything else is flat. No gradients, glows or glass.

## Shapes

Radius 8px for cards, buttons, inputs and rows; 12px for panels and dropzone; 4px for
checkboxes; full for round page actions. Borders are 1px; dropzone (dashed) and thumbnails 2px.

**Icons:** Phosphor Regular (MIT) only. 36px on tool cards and dropzone, 20px in buttons.

| Tool | Icon |
|---|---|
| Edit PDF | `pencil-simple` |
| Sign PDF | `signature` |
| Page Numbers | `hash` |
| Header & Footer | `align-top` |
| Watermark | `stamp` |
| JPG to PDF | `image` |
| PDF to JPG | `file-jpg` |
| Protect PDF | `lock-simple` |
| Unlock PDF | `lock-simple-open` |
| Merge PDF | `browsers` |
| Split PDF | `scissors` |
| Compress PDF | `lightning` |
| OCR | `scan` |
| Crop PDF | `crop` |
| Extract Pages | `squares-four` |
| Delete Pages | `trash` |
| Duplicate & Organize | `files` |
| PDF Multi Tool | `stack` |
| Workflow Builder | `flow-arrow` |

**App icon:** Fold, from the Hyper PDF Fold kit 1.0: four folded pages in #110927 on #fcf2a7.
The same icon on light and dark. Keep it square, keep a quarter of its size free around it, and
put no text or badge on it. The installer shows it on #110927. These two colours belong to the
icon and the installer; the interface keeps its own palette.

## Components

Every control has rest, hover, focus, active and disabled states. Focus is a 2px gap in the
background colour, then a 2px #818cf8 ring, on keyboard focus only. Disabled is 50% opacity
with the reason written nearby. Transitions take 200ms; `prefers-reduced-motion` removes
movement.

### Tool card
Centred column: icon, name, one-line subtitle. Hover lifts it and turns the border
`accent-line`. The whole card is one button.

### Tool page
Always in this order: back link, title, one-sentence description, dropzone or files, options,
primary button, result.

### Dropzone
Dashed control line, upload icon, "Click to select files or drag and drop", then "Files stay
on this computer." While dragging over it: `accent-line` border and Selected background.
With files loaded it shrinks to an "Add files" button. Files can be dropped anywhere.

### File row
Drag handle, name, page count and size, page range field ("All pages" when empty), remove
button. Alt+Up and Alt+Down move the focused row. A locked or damaged file stays in the list
with a red icon, the reason, and what to do.

### Page thumbnail
150px wide, 6 per row at the default size, page number badge at the bottom centre. Selected:
`accent-line` border, Selected background and a check mark. Marked for deletion: red border,
dimmed page and the word "Delete". Duplicate, rotate and delete appear on hover and focus.
Click selects, Shift+click selects a range, Ctrl+A all, Delete removes, Ctrl+Z undoes,
Ctrl+Y redoes, R and Shift+R turn, Ctrl+D duplicates. With several files the badge also names
the file. An empty page is plain white. A white "New file" tag marks where the next file starts.

### Workflow step
A file row with drag handle, icon, number and name, what the step leaves ("3 files, 24 pages")
and a remove button; its settings sit below the name. A step that cannot work gets a red border
and the reason. Compress and Zip have no handle, because they always run last.

The steps are a list, not the node canvas of the reference: every step follows the one before.

### Segmented control
Page background, 4px padding; active segment is accent with white text. For two or three
modes; more use a select. The compression presets are the exception: seeing all five in order of
size explains them.

### Page editor
The page fills the width next to a 320px options column that stays in view: file, tools,
colour and size, undo and redo, list of changes. Lines of text are buttons: `accent-line`
border on hover and focus, an underline once edited. The field for new text opens under its
line, and the page shows the new text while typing. Colours for marks: #ffd60a, #30b45a,
#1f6feb, #d92d20 and #000000.

### Signature
Made in the options column by drawing, typing or uploading, always shown on white. On the
page it has an `accent-line` outline on hover and when selected, a round handle at the lower
right that keeps the proportions, and a remove button at the upper right. Arrow keys move it,
plus and minus resize it, Delete removes it. Typed names use Marck Script, Caveat or Allura (OFL),
bundled with the app so that they look the same on every system.

### Progress
Replaces the primary button in place: step name, bar, "Page 120 of 404", Cancel. The rest of
the window stays usable. No full-screen loader.

### Result
Replaces the options after a run. Shows:
1. New size and old size, and whether the limit was met.
2. The check: "404 pages checked, 0 problems".
3. What changed: "No visible changes" or "87 pages have re-encoded scans or photos".
4. For re-encoded pages, the worst areas, original beside result, lowest quality first.
5. Losses from the merge report, such as signatures that are no longer valid.
   Files with the same loss share one line that opens to their names; for signatures it starts open.
6. Open file, Show in folder, Start over.

If the limit cannot be met, the title says so with the size reached, and the result lists what
still helps. If a check fails, no file
is saved and the result names the page and the problem.

### Update card
Bottom right, 380px wide, once there is a new version: version, one-line summary, what changed, a
link to the release notes, "Later" and "Update now". That button starts the download: step name,
"4.2 of 12.0 MB", bar and "Hide". Then "Restart app" closes the app, installs the new version and
opens it. Nothing downloads or installs without these buttons. "Later" hides the card for a day;
the header button stays. On tool pages the card would cover the main button, so there it opens
only from the header.

### Tool options

| Tool | Options |
|---|---|
| Sign | Draw, type or image; black or blue; copy to every page |
| JPG to PDF | Order and rotate; A4, Letter or same as image; margin none, small or large |
| PDF to JPG | All or chosen pages; JPG or PNG; 96, 150 or 300 DPI |
| Protect | New password, typed twice; show password |
| Unlock | The password; show password |
| Page Numbers | Top or bottom, left, centre or right; format; pages; first number; text size; distance from the edge |
| Header & Footer | Three texts at the top and three at the bottom, with page number, total and file name; the rest as above |
| OCR | Pages |
| Watermark | Text; diagonal or straight; size; strength; grey, red or blue; pages |
| Edit | Edit text, add text, highlight, underline, strike out, rectangle, pen |
| Merge | By file (range per file) or by page (thumbnails) |
| Split | Page range, pick pages, even or odd, every page, every N pages, bookmarks; one file or several |
| Compress | Hyper, Small, Medium, Lossless (default) or Target size with MB/KB; optional zip |
| Crop | Drag a frame or type margins; this page, chosen pages or all |
| Extract | Page range; one file or one per page |
| Delete | Page range or click thumbnails; shows how many pages remain |
| Duplicate & Organize | Drag, duplicate, rotate, delete, undo |
| Multi Tool | Several files; organize, empty page, new file here, reverse; one PDF, several or a zip; save selected pages |
| Workflow | Merge, keep, delete, rotate, crop, split, compress, zip; save and open by name |

Crop keeps text as text. BentoPDF's options that turn pages into pictures (flattened crop, DPI
levels) are left out, because nothing may change without being asked for.

## Do's and Don'ts

### Do:
- **Do** name the action on the button: "Merge 3 files", not "Process".
- **Do** say what went wrong and how to fix it: "contract.pdf is locked. Remove its password
  with Unlock PDF, then add it again."
- **Do** ask before replacing an existing file, and never write over a source file.
- **Do** give every drag action a keyboard equivalent.

### Don't:
- **Don't** use indigo for decoration.
- **Don't** hide a loss of quality or content behind a success message.
- **Don't** add marketing sections, FAQs or "How it works" to tool pages.
- **Don't** load fonts, icons or anything else from the network. New versions are the exception.
