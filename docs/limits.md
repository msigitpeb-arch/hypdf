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
- Recent files keeps up to 200 entries. Files that are opened but not saved are not listed.
- Editing replaces text line by line and does not move text to the next line. It uses the
  font inside the PDF; letters that font lacks are named and nothing is changed. Vertical
  text, invisible text over scans, and text inside embedded drawings cannot be edited.
- Underlines and boxes drawn around edited text keep their size.
- Signing places a picture of a signature. It is not a certificate and proves nothing about
  who signed. PDF readers show it as locked, but a PDF editor can still remove it.
- Typed signatures come in Latin letters. Other scripts use a font of the computer, which may not
  look handwritten.
- JPG to PDF keeps JPEG data as it is and PNG pixels without loss; PNG images with 16 bits
  per colour are stored with 8. The check compares the images, not a drawing of the pages.
- PDF to JPG saves each page as a picture, so its text can no longer be selected. JPG is slightly
  lossy, PNG is not. Pages above 100 million pixels are refused, for example A0 at 300 DPI.
- Protect PDF encrypts with AES-256 (PDF 2.0), which readers from before about 2010 cannot open.
  Passwords use letters without accents, digits and common symbols, because readers disagree
  about others. The file name and size stay visible. A lost password cannot be recovered.
- Protecting or unlocking a PDF invalidates its digital signatures. Files locked with a
  certificate instead of a password cannot be unlocked.
- Page numbers, headers and footers use Helvetica, in Latin, Greek and Cyrillic letters. They
  become part of the page and are not moved aside for text that is already there; the result
  names the pages where that happens. To take them off again, keep the original.
- A watermark is text on the page, not protection: someone with a PDF editor can take it off.
- OCR reads printed Indonesian and English. Blurry scans, stamps, tables and handwriting can come
  out wrong or not at all, so numbers need a look at the picture. Pages with 100 letters or more
  count as text and are left out.
- Compressing re-encodes grey and RGB scans and photos only. CMYK images stay as they are.
- A tight limit on many large photos takes time: each photo is encoded about four times to
  find the best quality that fits.
- In the Small and Hyper presets, and with a tight size limit, thin coloured lines inside scans can
  fade. Use Medium or Lossless for documents where that matters.
