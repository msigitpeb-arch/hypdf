#include <cstring>
#include <memory>
#include <string>
#include <vector>

#include <tesseract/baseapi.h>
#include <tesseract/ocrclass.h>
#include <tesseract/resultiterator.h>

/* Must match the structures in reader.rs. */
struct ocr_model
{
	const char *name;
	const char *data;
	size_t size;
};

struct ocr_word
{
	const char *text;
	/* Up to 100. */
	float confidence;
	/* Ends of the baseline in reading direction, and the height of the line, in pixels. */
	int x0, y0, x1, y1;
	float height;
};

typedef void (*ocr_word_handler)(void *context, const ocr_word *word);
typedef bool (*ocr_stop_question)(void *context);

enum { OCR_DONE, OCR_FAILED, OCR_STOPPED };

struct stop_check
{
	ocr_stop_question should_stop;
	void *context;
};

static bool ask_to_stop(void *check, int)
{
	auto *asked = static_cast<stop_check *>(check);
	return asked->should_stop(asked->context);
}

/* Tesseract asks for its models by path, without a way to pass anything along. */
static thread_local const ocr_model *known_models;
static thread_local size_t known_count;

static bool read_model(const char *path, std::vector<char> *data)
{
	std::string wanted(path);
	for (size_t i = 0; i < known_count; i++)
	{
		std::string file = std::string("/") + known_models[i].name + ".traineddata";
		if (wanted.size() >= file.size() &&
			wanted.compare(wanted.size() - file.size(), file.size(), file) == 0)
		{
			data->assign(known_models[i].data, known_models[i].data + known_models[i].size);
			return true;
		}
	}
	return false;
}

extern "C" void *pdf_engine_ocr_open(const ocr_model *models, size_t count)
{
	try
	{
		std::string languages;
		for (size_t i = 0; i < count; i++)
			languages += (i ? "+" : "") + std::string(models[i].name);
		known_models = models;
		known_count = count;
		auto api = std::make_unique<tesseract::TessBaseAPI>();
		api->SetVariable("debug_file", "/dev/null");
		int failed = api->Init("models/", 0, languages.c_str(), tesseract::OEM_LSTM_ONLY,
			nullptr, 0, nullptr, nullptr, false, &read_model);
		known_models = nullptr;
		known_count = 0;
		if (failed)
			return nullptr;
		api->SetPageSegMode(tesseract::PSM_AUTO);
		return api.release();
	}
	catch (...)
	{
		return nullptr;
	}
}

extern "C" void pdf_engine_ocr_close(void *reader)
{
	delete static_cast<tesseract::TessBaseAPI *>(reader);
}

/* Reads a grey picture with one byte for each pixel. `should_stop` is asked after each word. */
extern "C" int pdf_engine_ocr_read(void *reader, const unsigned char *pixels, int width, int height,
	int dpi, ocr_stop_question should_stop, ocr_word_handler handler, void *context)
{
	try
	{
		auto *api = static_cast<tesseract::TessBaseAPI *>(reader);
		api->SetImage(pixels, width, height, 1, width);
		api->SetSourceResolution(dpi);
		stop_check check = { should_stop, context };
		tesseract::ETEXT_DESC progress;
		progress.cancel = ask_to_stop;
		progress.cancel_this = &check;
		if (api->Recognize(&progress) != 0 || should_stop(context))
			return should_stop(context) ? OCR_STOPPED : OCR_FAILED;
		std::unique_ptr<tesseract::ResultIterator> place(api->GetIterator());
		const auto level = tesseract::RIL_WORD;
		if (place)
		{
			do
			{
				std::unique_ptr<char[]> text(place->GetUTF8Text(level));
				ocr_word word = {};
				float below, above;
				if (!text || !place->Baseline(level, &word.x0, &word.y0, &word.x1, &word.y1))
					continue;
				place->RowAttributes(&word.height, &below, &above);
				word.text = text.get();
				word.confidence = place->Confidence(level);
				handler(context, &word);
			} while (place->Next(level));
		}
		api->Clear();
		return OCR_DONE;
	}
	catch (...)
	{
		return OCR_FAILED;
	}
}
