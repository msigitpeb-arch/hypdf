#include <stdlib.h>
#include <string.h>

#include "mupdf/fitz.h"
#include "mupdf/pdf.h"

#define NAME_SIZE 128
#define MAX_LETTERS 8

typedef struct
{
	unsigned int code;
	int code_bytes;
	/* What the code stands for; a ligature stands for several letters. */
	int letters[MAX_LETTERS];
	int letter_count;
	/* In thousandths of the font size. */
	float width;
	int drawable;
} font_code;

typedef struct
{
	char name[NAME_SIZE];
	int vertical;
	size_t code_count;
	font_code *codes;
} page_font;

static int letters_of(pdf_font_desc *font, int cid, int *letters)
{
	int found[PDF_MRANGE_CAP];
	int i, count = 0;

	if (font->to_unicode)
		count = pdf_lookup_cmap_full(font->to_unicode, cid, found);
	if (count == 0 && (size_t)cid < font->cid_to_ucs_len)
	{
		found[0] = font->cid_to_ucs[cid];
		count = 1;
	}
	if (count > MAX_LETTERS || (count > 0 && found[0] == 0))
		return 0;
	for (i = 0; i < count; i++)
		letters[i] = found[i];
	return count;
}

static int is_drawable(fz_context *ctx, pdf_font_desc *font, int cid)
{
	int glyph = pdf_font_cid_to_gid(ctx, font, cid);
	fz_path *path;
	int empty;

	if (font->font->t3procs)
		return glyph >= 0 && glyph < 256 && font->font->t3procs[glyph] != NULL;
	if (glyph <= 0)
		return 0;
	/* Fonts keep the width of letters that were removed, so only the shape tells. */
	path = fz_outline_glyph(ctx, font->font, glyph, fz_identity);
	if (!path)
		return 0;
	empty = fz_is_empty_rect(fz_bound_path(ctx, path, NULL, fz_identity));
	fz_drop_path(ctx, path);
	return !empty;
}

static void add_code(fz_context *ctx, page_font *out, pdf_font_desc *font, unsigned int code, int bytes)
{
	font_code *entry = &out->codes[out->code_count];
	int cid = pdf_lookup_cmap(font->encoding, code);

	if (cid < 0)
		return;
	entry->code = code;
	entry->code_bytes = bytes;
	entry->letter_count = letters_of(font, cid, entry->letters);
	entry->width = (float)pdf_lookup_hmtx(ctx, font, cid).w;
	entry->drawable = entry->letter_count > 0 && is_drawable(ctx, font, cid);
	out->code_count++;
}

/* Fonts read one or two bytes per letter; longer codes are left out, so text that uses them
   is not offered for editing. */
static void read_codes(fz_context *ctx, page_font *out, pdf_font_desc *font)
{
	int high, low;

	out->codes = calloc(256 * 257, sizeof(font_code));
	if (!out->codes)
		fz_throw(ctx, FZ_ERROR_SYSTEM, "out of memory");
	for (high = 0; high < 256; high++)
	{
		unsigned char bytes[2] = { (unsigned char)high, 0 };
		unsigned int code;

		if (pdf_decode_cmap(font->encoding, bytes, bytes + 1, &code) == 1
			&& pdf_lookup_cmap(font->encoding, code) >= 0
			&& pdf_decode_cmap(font->encoding, bytes, bytes + 2, &code) == 1)
		{
			add_code(ctx, out, font, code, 1);
			continue;
		}
		for (low = 0; low < 256; low++)
		{
			bytes[1] = (unsigned char)low;
			if (pdf_decode_cmap(font->encoding, bytes, bytes + 2, &code) == 2)
				add_code(ctx, out, font, code, 2);
		}
	}
}

static void read_font(fz_context *ctx, pdf_document *doc, page_font *out, pdf_obj *name, pdf_obj *dict)
{
	pdf_font_desc *font = NULL;

	fz_strlcpy(out->name, pdf_to_name(ctx, name), NAME_SIZE);
	fz_var(font);
	fz_try(ctx)
	{
		font = pdf_load_font(ctx, doc, NULL, dict);
		out->vertical = font->wmode;
		read_codes(ctx, out, font);
	}
	fz_always(ctx)
		pdf_drop_font(ctx, font);
	fz_catch(ctx)
	{
		/* Text in a font that cannot be read is not offered for editing. */
		fz_report_error(ctx);
		out->code_count = 0;
	}
}

void pdf_engine_free_fonts(page_font *fonts, size_t count)
{
	size_t i;

	for (i = 0; fonts && i < count; i++)
		free(fonts[i].codes);
	free(fonts);
}

/* What every code in the fonts of a page stands for. The mupdf crate does not expose this.
   MuPDF reports errors with longjmp, which must not cross Rust frames, so this runs with its
   own context. Returns 0 on success; the caller frees *out with pdf_engine_free_fonts. */
int pdf_engine_page_fonts(const unsigned char *data, size_t size, int page_number,
	page_font **out, size_t *count, char *message, size_t message_size)
{
	fz_context *ctx = fz_new_context(NULL, NULL, FZ_STORE_DEFAULT);
	fz_stream *stream = NULL;
	pdf_document *doc = NULL;
	int failed = 0;

	*out = NULL;
	*count = 0;
	if (!ctx)
		return 1;
	fz_var(stream);
	fz_var(doc);
	fz_try(ctx)
	{
		pdf_obj *page, *fonts;
		int i, found;

		fz_register_document_handlers(ctx);
		stream = fz_open_memory(ctx, data, size);
		doc = pdf_open_document_with_stream(ctx, stream);
		page = pdf_lookup_page_obj(ctx, doc, page_number);
		fonts = pdf_dict_get(ctx, pdf_dict_get_inheritable(ctx, page, PDF_NAME(Resources)), PDF_NAME(Font));
		found = pdf_dict_len(ctx, fonts);
		*out = calloc(found + 1, sizeof(page_font));
		if (!*out)
			fz_throw(ctx, FZ_ERROR_SYSTEM, "out of memory");
		*count = found;
		for (i = 0; i < found; i++)
			read_font(ctx, doc, &(*out)[i], pdf_dict_get_key(ctx, fonts, i), pdf_dict_get_val(ctx, fonts, i));
	}
	fz_always(ctx)
	{
		pdf_drop_document(ctx, doc);
		fz_drop_stream(ctx, stream);
	}
	fz_catch(ctx)
	{
		fz_strlcpy(message, fz_caught_message(ctx), message_size);
		fz_report_error(ctx);
		pdf_engine_free_fonts(*out, *count);
		*out = NULL;
		failed = 1;
	}
	fz_drop_context(ctx);
	return failed;
}
