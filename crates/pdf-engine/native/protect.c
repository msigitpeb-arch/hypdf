#include <stdlib.h>
#include <string.h>

#include "mupdf/fitz.h"
#include "mupdf/pdf.h"

#define KEY 32
#define SALT 8
#define ENTRY (KEY + 2 * SALT)
#define MOST_PASSWORD 127
#define ALL_PERMISSIONS (-4)

/* Must match `Secrets` in protect.rs. */
typedef struct
{
	unsigned char key[KEY];
	unsigned char user_salts[2 * SALT];
	unsigned char owner_salts[2 * SALT];
	unsigned char filler[4];
	unsigned char id[16];
	unsigned char seed[6];
} secrets;

/* Algorithm 2.B of ISO 32000-2. `user` is the 48-byte U entry for the owner password. */
static void hardened_hash(const char *password, const unsigned char *salt, const unsigned char *user,
	unsigned char out[KEY])
{
	unsigned char data[64 * (MOST_PASSWORD + 64 + ENTRY)];
	unsigned char block[64];
	size_t length = strlen(password), user_length = user ? ENTRY : 0;
	size_t block_size = KEY, unit = 0;
	fz_sha256 sha256;
	fz_sha512 sha512;
	fz_aes aes;
	int i, j, sum;

	fz_sha256_init(&sha256);
	fz_sha256_update(&sha256, (const unsigned char *)password, length);
	fz_sha256_update(&sha256, salt, SALT);
	if (user)
		fz_sha256_update(&sha256, user, ENTRY);
	fz_sha256_final(&sha256, block);
	for (i = 0; i < 64 || i < data[64 * unit - 1] + 32; i++)
	{
		unit = length + block_size + user_length;
		memcpy(data, password, length);
		memcpy(data + length, block, block_size);
		if (user)
			memcpy(data + length + block_size, user, ENTRY);
		for (j = 1; j < 64; j++)
			memcpy(data + j * unit, data, unit);
		(void)fz_aes_setkey_enc(&aes, block, 128);
		fz_aes_crypt_cbc(&aes, FZ_AES_ENCRYPT, 64 * unit, block + 16, data, data);
		for (j = 0, sum = 0; j < 16; j++)
			sum += data[j];
		block_size = 32 + (sum % 3) * 16;
		if (block_size == 32)
		{
			fz_sha256_init(&sha256);
			fz_sha256_update(&sha256, data, 64 * unit);
			fz_sha256_final(&sha256, block);
		}
		else if (block_size == 48)
		{
			fz_sha384_init(&sha512);
			fz_sha384_update(&sha512, data, 64 * unit);
			fz_sha384_final(&sha512, block);
		}
		else
		{
			fz_sha512_init(&sha512);
			fz_sha512_update(&sha512, data, 64 * unit);
			fz_sha512_final(&sha512, block);
		}
	}
	memcpy(out, block, KEY);
}

static void encrypt_blocks(const unsigned char *key, const unsigned char *in, size_t size, unsigned char *out)
{
	unsigned char iv[16] = { 0 };
	fz_aes aes;

	(void)fz_aes_setkey_enc(&aes, key, 256);
	fz_aes_crypt_cbc(&aes, FZ_AES_ENCRYPT, size, iv, in, out);
}

/* The U or O entry, which recognises the password, and the file key locked with it. */
static void make_entry(const secrets *secret, const char *password, const unsigned char *salts,
	const unsigned char *user, unsigned char entry[ENTRY], unsigned char locked_key[KEY])
{
	unsigned char key[KEY];

	hardened_hash(password, salts, user, entry);
	memcpy(entry + KEY, salts, 2 * SALT);
	hardened_hash(password, salts + SALT, user, key);
	encrypt_blocks(key, secret->key, KEY, locked_key);
}

static void put_bytes(fz_context *ctx, pdf_obj *dict, const char *key, const unsigned char *data, size_t size)
{
	pdf_dict_puts_drop(ctx, dict, key, pdf_new_string(ctx, (const char *)data, size));
}

static void fill_dictionary(fz_context *ctx, pdf_obj *dict, const secrets *secret, const char *password)
{
	unsigned char user[ENTRY], owner[ENTRY], user_key[KEY], owner_key[KEY], locked[16];
	/* Little-endian permissions, padding, "T" for encrypted metadata, a fixed mark. */
	unsigned char permissions[16] = { 0xfc, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 'T', 'a', 'd', 'b' };
	pdf_obj *filter;

	make_entry(secret, password, secret->user_salts, NULL, user, user_key);
	make_entry(secret, password, secret->owner_salts, user, owner, owner_key);
	memcpy(permissions + 12, secret->filler, sizeof secret->filler);
	encrypt_blocks(secret->key, permissions, sizeof permissions, locked);

	pdf_dict_puts_drop(ctx, dict, "Filter", pdf_new_name(ctx, "Standard"));
	pdf_dict_puts_drop(ctx, dict, "V", pdf_new_int(ctx, 5));
	pdf_dict_puts_drop(ctx, dict, "R", pdf_new_int(ctx, 6));
	pdf_dict_puts_drop(ctx, dict, "Length", pdf_new_int(ctx, 256));
	pdf_dict_puts_drop(ctx, dict, "P", pdf_new_int(ctx, ALL_PERMISSIONS));
	put_bytes(ctx, dict, "U", user, ENTRY);
	put_bytes(ctx, dict, "UE", user_key, KEY);
	put_bytes(ctx, dict, "O", owner, ENTRY);
	put_bytes(ctx, dict, "OE", owner_key, KEY);
	put_bytes(ctx, dict, "Perms", locked, sizeof locked);
	filter = pdf_dict_put_dict(ctx, pdf_dict_put_dict(ctx, dict, PDF_NAME(CF), 1), PDF_NAME(StdCF), 3);
	pdf_dict_puts_drop(ctx, filter, "CFM", pdf_new_name(ctx, "AESV3"));
	pdf_dict_puts_drop(ctx, filter, "AuthEvent", pdf_new_name(ctx, "DocOpen"));
	pdf_dict_puts_drop(ctx, filter, "Length", pdf_new_int(ctx, KEY));
	pdf_dict_puts_drop(ctx, dict, "StmF", pdf_new_name(ctx, "StdCF"));
	pdf_dict_puts_drop(ctx, dict, "StrF", pdf_new_name(ctx, "StdCF"));
}

/* MuPDF decrypts whatever it still reads from the file once a key is set, so everything has to
   be in memory before that. */
static void load_everything(fz_context *ctx, pdf_document *doc)
{
	int number, count = pdf_xref_len(ctx, doc);

	for (number = 1; number < count; number++)
	{
		pdf_obj *object = NULL;
		fz_buffer *stream = NULL;

		fz_var(object);
		fz_var(stream);
		fz_try(ctx)
		{
			object = pdf_new_indirect(ctx, doc, number, 0);
			if (pdf_is_stream(ctx, object))
			{
				stream = pdf_load_raw_stream(ctx, object);
				pdf_update_stream(ctx, doc, object, stream, 1);
			}
			else
				pdf_resolve_indirect(ctx, object);
		}
		fz_always(ctx)
		{
			fz_drop_buffer(ctx, stream);
			pdf_drop_obj(ctx, object);
		}
		fz_catch(ctx)
			fz_rethrow(ctx);
	}
}

static void set_password(fz_context *ctx, pdf_document *doc, const secrets *secret, const char *password)
{
	pdf_obj *trailer = pdf_trailer(ctx, doc);
	pdf_obj *dict = pdf_add_new_dict(ctx, doc, 14);

	fz_try(ctx)
	{
		pdf_obj *id = pdf_dict_get(ctx, trailer, PDF_NAME(ID));

		fill_dictionary(ctx, dict, secret, password);
		if (pdf_array_len(ctx, id) != 2)
		{
			id = pdf_dict_put_array(ctx, trailer, PDF_NAME(ID), 2);
			pdf_array_push_string(ctx, id, (const char *)secret->id, sizeof secret->id);
			pdf_array_push_string(ctx, id, (const char *)secret->id, sizeof secret->id);
		}
		pdf_dict_put(ctx, trailer, PDF_NAME(Encrypt), dict);
		doc->crypt = pdf_new_crypt(ctx, dict, id);
		if (!pdf_authenticate_password(ctx, doc, password))
			fz_throw(ctx, FZ_ERROR_LIBRARY, "the password was not accepted");
	}
	fz_always(ctx)
		pdf_drop_obj(ctx, dict);
	fz_catch(ctx)
		fz_rethrow(ctx);
}

/* Locks an unencrypted PDF with AES-256. MuPDF's own encryption draws the file key from the
   clock and a generator whose output is visible in the file, so anyone could work it out.
   Here the key and the salts come from the caller, and MuPDF only applies them.
   Returns 0 on success; the caller frees *out with pdf_engine_free. */
int pdf_engine_protect(const unsigned char *data, size_t size, const char *password, const secrets *secret,
	unsigned char **out, size_t *out_size, char *message, size_t message_size)
{
	fz_context *ctx;
	fz_stream *stream = NULL;
	pdf_document *doc = NULL;
	fz_buffer *buffer = NULL;
	fz_output *output = NULL;
	int failed = 0;

	*out = NULL;
	if (strlen(password) > MOST_PASSWORD)
		return 1;
	ctx = fz_new_context(NULL, NULL, FZ_STORE_DEFAULT);
	if (!ctx)
		return 1;
	/* Only for the start values of the streams, which are public. */
	memcpy(ctx->seed48, secret->seed, sizeof secret->seed);
	fz_var(stream);
	fz_var(doc);
	fz_var(buffer);
	fz_var(output);
	fz_try(ctx)
	{
		pdf_write_options options = pdf_default_write_options;
		unsigned char *bytes;

		options.do_use_objstms = 1;
		options.do_encrypt = PDF_ENCRYPT_KEEP;
		stream = fz_open_memory(ctx, data, size);
		doc = pdf_open_document_with_stream(ctx, stream);
		if (doc->crypt)
			fz_throw(ctx, FZ_ERROR_ARGUMENT, "the PDF is encrypted already");
		load_everything(ctx, doc);
		set_password(ctx, doc, secret, password);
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
