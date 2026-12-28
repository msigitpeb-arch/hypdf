<div align="center">
  <img src="docs/images/icon.png" width="80" alt="Hyper PDF icon">
  <h1>Hyper PDF</h1>
  <p>PDF tools that work offline and check their own results.</p>
  <p>
    <a href="https://github.com/msigitpeb-arch/hypdf/releases/latest">Download</a> ·
    <a href="https://github.com/msigitpeb-arch/hypdf/releases">Releases</a> ·
    <a href="docs/limits.md">Known limits</a> ·
    <a href="docs/development.md">Development</a>
  </p>
  <img src="docs/images/home.png" alt="The home page with a sidebar of categories, the Workflow Builder, Quick Drop and Recent Files cards, and the tools grouped by task">
</div>

Hyper PDF is a desktop app to edit, sign, merge, split, compress and arrange PDFs. Your files never
leave the computer. The app goes online only to look for a new version on GitHub.

## What you get

- **Results you can trust.** Each result is compared with the original page by page before it is saved.
  If something changed that should not have, nothing is saved and the app says what differs.
- **Compression that respects the document.** Text, fonts, charts and logos stay the same; only scans
  and photos lose quality. Pick a preset or type the size you need.
- **Editing in the original font.** Change a line of text, highlight, draw, or add a note.
- **Pages in any order.** Merge, split, extract, delete, duplicate, rotate and crop, with thumbnails.
- **Signatures and images.** Draw, type or upload a signature, and turn JPG and PNG files into a PDF
  or PDF pages into images.
- **Page numbers, headers and footers.** On all pages or only some, with a preview.
- **OCR.** Makes the text in scans searchable, in Indonesian and English, without the internet.
- **Watermarks.** See-through text such as DRAFT, with a preview.
- **Passwords.** Lock a PDF with AES-256, or remove a password you know.
- **Workflows.** Line up steps such as merge, compress and zip, save them, and run them on any files.
- **Quick Drop.** Drop PDFs or images on the home page to see only the tools that fit and open them right away.
- **Recent files.** Find, open and filter what you saved on this computer.
- **Light and dark.** Switch the theme on the home page.

## Install

Download the file for your computer from the
[latest release](https://github.com/msigitpeb-arch/hypdf/releases/latest) and open it. Later versions
install themselves.

| System | File |
|---|---|
| Windows 10 or 11 | `x64-setup.exe`, needs no administrator rights |
| macOS 13 or later | `arm64.dmg` for Apple processors, `x64.dmg` for Intel |
| Ubuntu 22.04 or later, Debian | `amd64.deb` |
| Other Linux | `amd64.AppImage` |

The app is not registered with Apple or Microsoft. Windows may warn about an unknown publisher. A Mac
blocks the first start until you allow it under System Settings, Privacy & Security. Each release
lists the SHA-256 checksums of its files.

The macOS and Linux versions are new and less tested than the one for Windows.

## Compression presets

| Preset | Scans and photos |
|---|---|
| Hyper | Blurry. For documents that are mostly text |
| Small | Less fine detail, still readable |
| Medium | Nearly like the original |
| Lossless | Exactly the same |
| Target size | Only as much quality lost as the size needs |

<img src="docs/images/compress.png" alt="Compress PDF with the presets Hyper, Small, Medium, Lossless and Target size">

<img src="docs/images/workflow.png" alt="The Workflow Builder with three PDFs on the left and the steps merge, compress and zip on the right">

## Documentation

- [Known limits](docs/limits.md): what each tool cannot do or keep
- [Development](docs/development.md): build, test, release, and how the engine works
- [Design system](DESIGN.md): colours, type and components of the interface

Found a problem? [Open an issue](https://github.com/msigitpeb-arch/hypdf/issues). Issues are public, so
do not attach confidential PDFs.

## License

[AGPL-3.0-or-later](LICENSE), because the app includes MuPDF, which uses that license. The first
versions followed the look of [BentoPDF](https://github.com/alam00000/bentopdf); the code is our
own. Licenses of bundled parts are in [licenses](licenses).
