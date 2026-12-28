"""Generates small PDFs covering features real documents use. Needs pymupdf, pillow, numpy."""
import io
import sys
from pathlib import Path

import numpy as np
import pymupdf
from PIL import Image, ImageDraw, ImageFilter, ImageFont

OUT = Path(sys.argv[1])
A4 = (595, 842)


def save(doc, name, **options):
    doc.save(OUT / name, **options)


def linked(name, colour):
    """Both files use the destination name "intro" on different pages."""
    doc = pymupdf.open()
    for number in range(4):
        page = doc.new_page(width=A4[0], height=A4[1])
        page.insert_text((72, 100), f"{name} halaman {number + 1}: Rp 1.234,56; é ü ß", color=colour)
    target = 1 if name == "links_a" else 3
    dest = f"<</intro[{doc.page_xref(target)} 0 R/XYZ 0 700 null]>>"
    doc.xref_set_key(doc.pdf_catalog(), "Dests", dest)
    page = doc[0]
    page.insert_link({"kind": pymupdf.LINK_URI, "from": pymupdf.Rect(72, 200, 200, 220), "uri": "https://example.com/a?b=1"})
    page.insert_link({"kind": pymupdf.LINK_GOTO, "from": pymupdf.Rect(72, 240, 200, 260), "page": 2})
    link = doc.get_new_xref()
    doc.update_object(link, "<</Type/Annot/Subtype/Link/Rect[72 500 200 520]/Border[0 0 0]/Dest/intro>>")
    kind, annots = doc.xref_get_key(page.xref, "Annots")
    doc.xref_set_key(page.xref, "Annots", annots[:-1] + f" {link} 0 R]")
    doc.set_toc([[1, f"Bab {name}", 1], [2, "Bagian é", 2], [1, "Akhir", 4]])
    save(doc, f"{name}.pdf")


def form(name, value):
    doc = pymupdf.open()
    page = doc.new_page()
    widget = pymupdf.Widget()
    widget.field_name, widget.field_type = "Nama", pymupdf.PDF_WIDGET_TYPE_TEXT
    widget.field_value, widget.rect = value, pymupdf.Rect(72, 72, 300, 100)
    page.add_widget(widget)
    page.add_highlight_annot(pymupdf.Rect(72, 200, 200, 220))
    save(doc, f"{name}.pdf")


def mixed_pages():
    doc = pymupdf.open()
    for size, rotation in ((A4, 0), ((842, 595), 0), (A4, 90), ((300, 1200), 270)):
        page = doc.new_page(width=size[0], height=size[1])
        page.insert_text((40, 80), f"{size} rotasi {rotation}")
        page.draw_rect(pymupdf.Rect(40, 100, 200, 200), color=(1, 0, 0), fill=(0.2, 0.6, 0.9))
        page.set_rotation(rotation)
    doc[0].set_cropbox(pymupdf.Rect(20, 20, 500, 700))
    save(doc, "mixed_pages.pdf")


def layers():
    doc = pymupdf.open()
    page = doc.new_page()
    shown, hidden = doc.add_ocg("Tampil", on=True), doc.add_ocg("Sembunyi", on=False)
    page.insert_text((72, 100), "lapisan tampil", oc=shown)
    page.insert_text((72, 140), "LAPISAN SEMBUNYI", oc=hidden)
    save(doc, "layers.pdf")


def attachment(name):
    doc = pymupdf.open()
    doc.new_page().insert_text((72, 100), name)
    doc.embfile_add("data.txt", f"isi {name}".encode())
    save(doc, f"{name}.pdf")


def numbered_target():
    """Some generators write link targets as a page number instead of a page reference."""
    doc = pymupdf.open()
    for number in range(3):
        doc.new_page().insert_text((72, 100), f"nomor {number}")
    doc.set_toc([[1, "Ke halaman 2", 1]])
    item = doc.get_toc(False)[0][3]["xref"]
    doc.xref_set_key(item, "Dest", "[1/XYZ 0 800 null]")
    doc.xref_set_key(item, "A", "null")
    save(doc, "numbered_target.pdf")


def tagged_bookmark():
    """Word links bookmarks to the accessibility tags of the heading."""
    doc = pymupdf.open()
    doc.new_page().insert_text((72, 100), "Judul")
    doc.set_toc([[1, "Judul", 1]])
    tag = doc.get_new_xref()
    doc.update_object(tag, "<</Type/StructElem/S/H1>>")
    doc.xref_set_key(doc.get_toc(False)[0][3]["xref"], "SE", f"{tag} 0 R")
    save(doc, "tagged_bookmark.pdf")


def many_bookmarks():
    doc = pymupdf.open()
    doc.new_page()
    doc.set_toc([[1, f"Butir {n}", 1] for n in range(600)])
    save(doc, "many_bookmarks.pdf")


def scan_page(seed, colour):
    rng = np.random.default_rng(seed)
    image = Image.new("RGB", (1240, 1754), (246, 244, 238))
    draw = ImageDraw.Draw(image)
    face = ImageFont.load_default(size=17)
    for row in range(70):
        text = " ".join(f"{rng.integers(1000, 999999):,}".replace(",", ".") for _ in range(11))
        draw.text((100, 110 + row * 21), text, fill=(35, 35, 40), font=face)
    if colour:
        draw.ellipse((750, 1300, 1050, 1600), outline=(190, 30, 50), width=7)
        draw.text((805, 1430), "CAP RESMI", fill=(190, 30, 50), font=ImageFont.load_default(size=35))
    image = image.filter(ImageFilter.GaussianBlur(0.6))
    noise = rng.normal(0, 4, (1754, 1240, 1))
    pixels = np.clip(np.asarray(image, float) + noise, 0, 255).astype(np.uint8)
    image = Image.fromarray(pixels)
    return image if colour else image.convert("L")


def scans():
    doc = pymupdf.open()
    for seed, colour in ((1, True), (2, False)):
        buffer = io.BytesIO()
        scan_page(seed, colour).save(buffer, "JPEG", quality=92)
        page = doc.new_page(width=A4[0], height=A4[1])
        page.insert_image(page.rect, stream=buffer.getvalue())
    page = doc.new_page()
    chart = Image.new("RGB", (900, 500), "white")
    draw = ImageDraw.Draw(chart)
    for bar in range(8):
        draw.rectangle((40 + bar * 105, 460 - bar * 50, 120 + bar * 105, 460), fill=(20 + bar * 25, 90, 200))
    buffer = io.BytesIO()
    chart.save(buffer, "PNG")
    page.insert_image(pymupdf.Rect(60, 60, 535, 324), stream=buffer.getvalue())
    save(doc, "scans.pdf")


def readable_scans():
    """Text that is only a picture: upright, on its side, upside down and slanted. Then a scan
    with a page number, a page with real text and a blank one."""
    text = pymupdf.open()
    page = text.new_page(width=A4[0], height=A4[1])
    lines = [
        "Laporan kegiatan bulanan",
        "Seluruh peserta wajib mengisi daftar hadir sebelum acara dimulai.",
        "The meeting starts at 9.30 and every guest receives a printed schedule.",
        "Biaya perjalanan sebesar 1.250.000 dibayarkan setelah laporan diterima.",
    ]
    for row, line in enumerate(lines):
        page.insert_text((72, 100 + row * 30), line, fontsize=12)

    doc = pymupdf.open()
    for turn, page_turn in ((0, 0), (0, 90), (180, 0), (1.5, 0), (0, 0)):
        matrix = pymupdf.Matrix(200 / 72, 200 / 72).prerotate(turn)
        picture = page.get_pixmap(matrix=matrix, colorspace=pymupdf.csGRAY)
        scan = doc.new_page(width=picture.width * 0.36, height=picture.height * 0.36)
        scan.insert_image(scan.rect, stream=picture.tobytes("jpeg", jpg_quality=60))
        scan.set_rotation(page_turn)
    scan.insert_text((290, 800), "5", fontsize=10)
    real = doc.new_page(width=A4[0], height=A4[1])
    for row in range(3):
        real.insert_text((72, 100 + row * 30), lines[1])
    doc.new_page(width=A4[0], height=A4[1])
    save(doc, "readable_scans.pdf")


def outlines():
    """Text drawn as one filled path per letter, the way some print drivers do."""
    rng = np.random.default_rng(3)
    letters = []
    for _ in range(26):
        points = rng.integers(-30, 31, (9, 2)) * 0.16
        moves = "".join(f"{x:.6f} {y:.6f} l\n" for x, y in points)
        letters.append(f"0.000000 0.000000 m\n{moves}h\nf\n")
    content = []
    for row in range(70):
        for column in range(60):
            place = f"{50 + column * 8.13:.6f} {60 + row * 10.27:.6f}"
            letter = letters[rng.integers(26)]
            content.append(f"q\n1.000000 0.000000 0.000000 1.000000 {place} cm\n0.1 0.1 0.3 rg\n{letter}Q\n")
    doc = pymupdf.open()
    page = doc.new_page()
    page.insert_text((72, 40), "Judul")
    doc.update_stream(page.get_contents()[0], page.read_contents() + "".join(content).encode())
    save(doc, "outlines.pdf")


def pictures():
    """Grainy pictures stored without loss, printed very small and large. MuPDF scales the small
    one differently once it is stored as JPEG 2000."""
    doc = pymupdf.open()
    for seed, dpi in ((1, 1600), (2, 150)):
        y, x = np.mgrid[0:300, 0:400]
        waves = 128 + 90 * np.sin(x / 9 + seed) * np.cos(y / 11)
        grain = np.random.default_rng(seed).normal(0, 4, waves.shape)
        samples = np.clip(waves + grain, 0, 255).astype(np.uint8).tobytes()
        page = doc.new_page(width=A4[0], height=A4[1])
        page.insert_text((72, 60), "Gambar")
        width = 400 / dpi * 72
        place = pymupdf.Rect(72.3, 80.7, 72.3 + width, 80.7 + width * 0.75)
        page.insert_image(place, pixmap=pymupdf.Pixmap(pymupdf.csGRAY, 400, 300, samples, 0))
    save(doc, "pictures.pdf", deflate=True)


def twins():
    """The same see-through picture stored again on every page, large and very small in turn, and a
    different one on the last page."""
    x, y = np.meshgrid(np.arange(180), np.arange(120))
    grain = np.random.default_rng(3).normal(0, 12, (120, 180, 3))
    base = np.stack([x * 1.3, y * 2, 255 - x * 1.2], axis=2)
    mask = Image.linear_gradient("L").resize((180, 120))
    doc = pymupdf.open()
    for number in range(17):
        shade = 20 if number == 16 else 0
        picture = Image.fromarray(np.clip(base + grain + shade, 0, 255).astype(np.uint8))
        picture.putalpha(mask)
        data = io.BytesIO()
        picture.save(data, "PNG")
        single = pymupdf.open()
        page = single.new_page(width=A4[0], height=A4[1])
        width = 24 if number % 2 else 300
        page.insert_image(pymupdf.Rect(72, 72, 72 + width, 72 + width / 1.5), stream=data.getvalue())
        doc.insert_pdf(single)
    save(doc, "twins.pdf", deflate=True)


EDITED_TEXT = b"""BT /helv 12 Tf 72 700 Td (Harga ) Tj (satuan) Tj 0 0 1 rg ( biru) Tj ET
BT 0 g /helv 12 Tf 14 TL 72 660 Td [(Kolom) -4000 (100) -3000 (akhir)] TJ (Baris dua)' 3 1 (Baris tiga)" ET
BT /Span <</ActualText (lain)>> BDC /helv 12 Tf 72 580 Td (tersembunyi) Tj EMC ET
BT 3 Tr /helv 12 Tf 72 560 Td (tak terlihat) Tj ET
"""


def editable():
    """Two pages share one content stream, one page is rotated and one has a subset font."""
    doc = pymupdf.open()
    page = doc.new_page(width=A4[0], height=A4[1])
    page.insert_text((72, 100), "x")
    shared = page.get_contents()[0]
    doc.update_stream(shared, EDITED_TEXT)
    source = page.xref
    twin = doc.new_page(width=A4[0], height=A4[1])
    doc.xref_copy(source, twin.xref)
    turned = doc.new_page(width=A4[0], height=A4[1])
    turned.insert_text((72, 100), "Halaman miring")
    turned.set_rotation(90)
    small = doc.new_page(width=A4[0], height=A4[1])
    writer = pymupdf.TextWriter(small.rect)
    writer.append((72, 100), "Nomor 2024", font=pymupdf.Font("tiro"), fontsize=14)
    writer.write_text(small)
    doc.subset_fonts()
    save(doc, "editable.pdf")


def images():
    """The same scene in every storage a photo or screenshot can have."""
    scene = Image.new("RGB", (240, 160), (250, 250, 250))
    draw = ImageDraw.Draw(scene)
    draw.rectangle((0, 0, 79, 59), fill=(210, 40, 40))
    draw.rectangle((160, 100, 239, 159), fill=(30, 90, 200))
    exif = Image.Exif()
    exif[0x0112] = 6
    sideways = scene.transpose(Image.Transpose.ROTATE_90)
    sideways.save(OUT / "photo_turned.jpg", quality=92, exif=exif, dpi=(144, 144))
    scene.convert("CMYK").save(OUT / "photo_cmyk.jpg", quality=92)
    scene.save(OUT / "picture.png", dpi=(144, 144))
    scene.convert("1").save(OUT / "picture_1bit.png")
    see_through = scene.convert("RGBA")
    see_through.putalpha(Image.linear_gradient("L").resize(scene.size))
    see_through.save(OUT / "picture_see_through.png")


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    images()
    linked("links_a", (0, 0, 0))
    linked("links_b", (0.1, 0.3, 0.7))
    form("form_a", "Budi")
    form("form_b", "Siti")
    mixed_pages()
    layers()
    attachment("attach_a")
    attachment("attach_b")
    many_bookmarks()
    numbered_target()
    tagged_bookmark()
    scans()
    readable_scans()
    outlines()
    pictures()
    twins()
    editable()
    doc = pymupdf.open()
    doc.new_page().insert_text((72, 100), "rahasia")
    save(doc, "locked.pdf", encryption=pymupdf.PDF_ENCRYPT_AES_256, user_pw="fixture", owner_pw="fixture-owner")
    (OUT / "broken.pdf").write_bytes((OUT / "links_a.pdf").read_bytes()[:-400])
    (OUT / "not_a_pdf.pdf").write_bytes(b"bukan pdf")


main()
