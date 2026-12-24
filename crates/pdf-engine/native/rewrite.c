#include <stdlib.h>
#include <string.h>

#include "mupdf/fitz.h"
#include "mupdf/pdf.h"

/* The font dictionaries as they were: pdf_subset_fonts rounds widths to whole numbers, even
   for fonts it leaves alone, and that moves text. */
typedef struct
{
	pdf_obj *font, *first, *last, *widths;
} font_widths;

static int has_form(fz_context *ctx, pdf_document *doc)
{
	pdf_obj *root = pdf_dict_get(ctx, pdf_trailer(ctx, doc), PDF_NAME(Root));
	return pdf_array_len(ctx, pdf_dict_getp(ctx, root, "AcroForm/Fields")) > 0;
}

static int remember_widths(fz_context *ctx, pdf_document *doc, font_widths *saved, int objects)
{
	int number, count = 0;

	for (number = 1; number < objects; number++)
	{
		pdf_obj *font = pdf_new_indirect(ctx, doc, number, 0);
		pdf_obj *widths = pdf_dict_get(ctx, font, PDF_NAME(Widths));

		if (!widths)
		{
			pdf_drop_obj(ctx, font);
			continue;
		}
		saved[count].font = font;
		saved[count].first = pdf_keep_obj(ctx, pdf_dict_get(ctx, font, PDF_NAME(FirstChar)));
		saved[count].last = pdf_keep_obj(ctx, pdf_dict_get(ctx, font, PDF_NAME(LastChar)));
		saved[count].widths = pdf_keep_obj(ctx, widths);
		count++;
	}
	return count;
}

static void subset_keeping_widths(fz_context *ctx, pdf_document *doc)
{
	int objects = pdf_xref_len(ctx, doc);
	font_widths *saved = fz_malloc_array(ctx, objects, font_widths);
	int i, count = 0;

	fz_var(count);
	fz_try(ctx)
	{
		count = remember_widths(ctx, doc, saved, objects);
		pdf_subset_fonts(ctx, doc, 0, NULL);
		for (i = 0; i < count; i++)
		{
			pdf_dict_put(ctx, saved[i].font, PDF_NAME(FirstChar), saved[i].first);
			pdf_dict_put(ctx, saved[i].font, PDF_NAME(LastChar), saved[i].last);
			pdf_dict_put(ctx, saved[i].font, PDF_NAME(Widths), saved[i].widths);
		}
	}
	fz_always(ctx)
	{
		for (i = 0; i < count; i++)
		{
			pdf_drop_obj(ctx, saved[i].font);
			pdf_drop_obj(ctx, saved[i].first);
			pdf_drop_obj(ctx, saved[i].last);
			pdf_drop_obj(ctx, saved[i].widths);
		}
		fz_free(ctx, saved);
	}
	fz_catch(ctx)
		fz_rethrow(ctx);
}

/* The mupdf crate exposes neither pdf_subset_fonts nor object streams. MuPDF reports errors
   with longjmp, which must not cross Rust frames, so the whole job runs in C with its own
   context. Fonts of fillable forms stay whole, since people can still type any letter.
   Returns 0 on success; the caller frees *out with pdf_engine_free. */
int pdf_engine_rewrite(const unsigned char *data, size_t size, int subset_fonts, int compress,
	unsigned char **out, size_t *out_size, char *message, size_t message_size)
{
	fz_context *ctx = fz_new_context(NULL, NULL, FZ_STORE_DEFAULT);
	fz_stream *stream = NULL;
	pdf_document *doc = NULL;
	fz_buffer *buffer = NULL;
	fz_output *output = NULL;
	int failed = 0;

	*out = NULL;
	if (!ctx)
		return 1;
	fz_var(stream);
	fz_var(doc);
	fz_var(buffer);
	fz_var(output);
	fz_try(ctx)
	{
		pdf_write_options options = pdf_default_write_options;
		unsigned char *bytes;

		options.do_use_objstms = 1;
		options.do_compress = compress;
		stream = fz_open_memory(ctx, data, size);
		doc = pdf_open_document_with_stream(ctx, stream);
		if (subset_fonts && !has_form(ctx, doc))
			subset_keeping_widths(ctx, doc);
		buffer = fz_new_buffer(ctx, size);
		output = fz_new_output_with_buffer(ctx, buffer);
		pdf_write_document(ctx, doc, output, &options);
		fz_close_output(ctx, output);
		*out_size = fz_buffer_storage(ctx, buffer, &bytes);
		*out = malloc(*out_size);
		if (!*out)
			fz_throw(ctx, FZ_ERROR_SYSTEM, "out of memory");
		memcpy(*out, bytes, *out_size);
	}
	fz_always(ctx)
	{
		fz_drop_output(ctx, output);
		fz_drop_buffer(ctx, buffer);
		pdf_drop_document(ctx, doc);
		fz_drop_stream(ctx, stream);
	}
	fz_catch(ctx)
	{
		fz_strlcpy(message, fz_caught_message(ctx), message_size);
		fz_report_error(ctx);
		failed = 1;
	}
	fz_drop_context(ctx);
	return failed;
}

void pdf_engine_free(unsigned char *data)
{
	free(data);
}
