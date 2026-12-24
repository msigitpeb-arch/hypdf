# Known limits

- Merging drops accessibility tags, document scripts and XFA forms, and invalidates digital
  signatures. The merge report lists every case.
- Cropping hides content outside the frame; it stays in the file. Cropped and rotated pages
  are compared with one renderer instead of two.
- A workflow with a size limit and a zip applies the limit to the zip when it holds one PDF,
  and to each PDF otherwise.
- The bundles are not registered with Apple or Microsoft. A Mac blocks the first start of a
  downloaded copy until it is allowed under System Settings, Privacy & Security.
- On macOS and Linux, opening, saving, updating, editing and signing are tested; the other tools
  are not yet. macOS is tested with version 15 only.
- Installing an update of the deb package asks for the password of the computer. The AppImage
  updates without it.
- Saved workflows stay on this computer, in the storage of the app.
- Editing replaces text line by line and does not move text to the next line. It uses the
  font inside the PDF; letters that font lacks are named and nothing is changed. Vertical
  text, invisible text over scans, and text inside embedded drawings cannot be edited.
- Underlines and boxes drawn around edited text keep their size.
- Signing places a picture of a signature. It is not a certificate and proves nothing about
  who signed. PDF readers show it as locked, but a PDF editor can still remove it.
- Typed signatures use the handwriting fonts of the computer. Linux often has none, and then shows
  them in a plain font.
- JPG to PDF keeps JPEG data as it is and PNG pixels without loss; PNG images with 16 bits
  per colour are stored with 8. The check compares the images, not a drawing of the pages.
- Compressing re-encodes grey and RGB scans and photos only. CMYK images stay as they are.
- A tight limit on many large photos takes time: each photo is encoded about four times to
  find the best quality that fits.
- In the Small and Hyper presets, and with a tight size limit, thin coloured lines inside scans can
  fade. Use Medium or Lossless for documents where that matters.
