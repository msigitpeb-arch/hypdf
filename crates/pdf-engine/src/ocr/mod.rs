mod reader;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use mupdf::pdf::PdfPage;
use mupdf::text_page::TextPageFlags;
use mupdf::{Colorspace, Matrix};

use crate::document::{parse, to_bytes, with_large_stack};
use crate::edit::{print_hidden, EditedPage, EditedPages, HiddenWord, Printer};
use crate::merge::is_signed;
use crate::monitor::{Monitor, Step};
use crate::{EngineError, Result};
use reader::{Picture, Reader, Word};

const DPI: f32 = 300.0;
/// Larger pages are drawn with fewer dots per inch, in pixels.
const LONGEST_SIDE: f32 = 6000.0;
/// Each reader needs a few hundred megabytes for a page.
const MAX_READERS: usize = 6;
/// A page with more letters is not a scan. Fewer can be a page number over a scan.
const LETTERS_OF_A_TEXT_PAGE: usize = 100;
/// Upside-down text gets 35 to 50 on real scans, upright text 75 and more.
const CLEAR: f32 = 70.0;
/// Below this a whole page is nonsense, such as a photo or a pattern.
const HOPELESS: f32 = 52.0;
/// Stamps and drawings turn into words that make no sense.
const NONSENSE: f32 = 30.0;
/// A full page takes up to 3 seconds. Photos can take minutes and give nothing.
const LONGEST_READING: Duration = Duration::from_secs(20);

pub struct Recognised {
    pub pdf: Vec<u8>,
    /// Pages that got text.
    pub pages: EditedPages,
    /// Pages that had text already.
    pub skipped: Vec<usize>,
    /// Pages with something on them that could not be read well.
    pub unclear: Vec<usize>,
    pub was_signed: bool,
}

enum PageText {
    HadText,
    Blank,
    Read { words: Vec<HiddenWord>, clear: bool },
}

/// Puts invisible text over the scans among `pages`, so that it can be found and copied.
pub fn recognise(pdf: &[u8], pages: &[usize], monitor: &Monitor) -> Result<Recognised> {
    let texts = read_pages(pdf, pages, monitor)?;
    with_large_stack(|| {
        let mut doc = parse(pdf)?;
        let was_signed = is_signed(&doc.catalog()?)?;
        let mut printer = Printer::default();
        let mut result = Recognised {
            pdf: Vec::new(),
            pages: EditedPages::new(),
            skipped: Vec::new(),
            unclear: Vec::new(),
            was_signed,
        };
        for (page, text) in texts {
            match text {
                PageText::Blank => {}
                PageText::HadText => result.skipped.push(page),
                PageText::Read { words, clear } => {
                    if !words.is_empty() {
                        print_hidden(&mut doc, page, &words, &mut printer)?;
                        let edited = EditedPage { overlay: Some(Vec::new()), ..Default::default() };
                        result.pages.insert(page, edited);
                    }
                    if !clear {
                        result.unclear.push(page);
                    }
                }
            }
        }
        result.pdf = to_bytes(&doc, true)?;
        Ok(result)
    })
}

fn read_pages(pdf: &[u8], pages: &[usize], monitor: &Monitor) -> Result<Vec<(usize, PageText)>> {
    let (next, done) = (AtomicUsize::new(0), Mutex::new(Vec::with_capacity(pages.len())));
    let work = || {
        let doc = parse(pdf)?;
        let mut reader = None;
        while let Some(page) = pages.get(next.fetch_add(1, Ordering::Relaxed)) {
            monitor.check()?;
            let shown = doc.load_pdf_page(i32::try_from(*page).unwrap_or(i32::MAX))?;
            let text = read_page(&shown, &mut reader, monitor)?;
            let mut done = done.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
            done.push((*page, text));
            monitor.report(Step::Read, done.len(), pages.len())?;
        }
        Ok::<_, EngineError>(())
    };
    // Reading keeps a whole core busy, so half of the threads are left to others.
    let threads = std::thread::available_parallelism()?.get() / 2;
    std::thread::scope(|scope| {
        let handles: Vec<_> = (0..threads.clamp(1, MAX_READERS).min(pages.len()))
            .map(|_| scope.spawn(|| with_large_stack(work)))
            .collect();
        for handle in handles {
            handle.join().map_err(|_| EngineError::Codec("text recognition crashed".into()))??;
        }
        Ok::<_, EngineError>(())
    })?;
    let mut texts = done.into_inner().unwrap_or_else(|poisoned| poisoned.into_inner());
    texts.sort_by_key(|(page, _)| *page);
    Ok(texts)
}

fn read_page(page: &PdfPage, reader: &mut Option<Reader>, monitor: &Monitor) -> Result<PageText> {
    let letters = letter_places(page)?;
    if letters.len() >= LETTERS_OF_A_TEXT_PAGE {
        return Ok(PageText::HadText);
    }
    let picture = draw(page)?;
    if picture.pixels.iter().all(|pixel| Some(pixel) == picture.pixels.first()) {
        return Ok(PageText::Blank);
    }
    let reader = match reader {
        Some(reader) => reader,
        None => reader.insert(Reader::new()?),
    };
    let mut found = read_either_way_up(reader, &picture, monitor)?;
    let clear = confidence(&found) >= CLEAR;
    if confidence(&found) < HOPELESS {
        found.clear();
    }
    let least = if clear { NONSENSE } else { CLEAR };
    let to_points = 72.0 / f64::from(picture.dpi);
    let (known, new): (Vec<_>, Vec<_>) = found
        .into_iter()
        .filter(|word| word.confidence >= least && !word.text.is_empty())
        .map(|word| on_page(word, to_points))
        .partition(|word| letters.iter().any(|letter| word.covers(*letter)));
    if new.is_empty() && !known.is_empty() {
        return Ok(PageText::HadText);
    }
    Ok(PageText::Read { words: new, clear })
}

/// Where the visible and invisible letters of the page are, in points from the top left.
fn letter_places(page: &PdfPage) -> Result<Vec<(f64, f64)>> {
    let text = page.to_text_page(TextPageFlags::empty())?;
    let mut places = Vec::new();
    for block in text.blocks() {
        for line in block.lines() {
            let letters = line.chars().filter(|c| c.char().is_some_and(|l| !l.is_whitespace()));
            places.extend(letters.map(|c| (c.origin().x.into(), c.origin().y.into())));
        }
    }
    Ok(places)
}

/// Without notes and form fields, which have their own text.
fn draw(page: &PdfPage) -> Result<Picture> {
    let bounds = page.bounds()?;
    let scale = (DPI / 72.0).min(LONGEST_SIDE / bounds.width().max(bounds.height()));
    let matrix = Matrix::new_scale(scale, scale);
    let pixmap = page.to_pixmap(&matrix, &Colorspace::device_gray(), false, false)?;
    let (width, height) = (pixmap.width() as usize, pixmap.height() as usize);
    Ok(Picture { pixels: pixmap.samples().to_vec(), width, height, dpi: scale * 72.0 })
}

/// Tesseract notices text on its side, but reads upside-down text as nonsense.
fn read_either_way_up(
    reader: &mut Reader,
    picture: &Picture,
    monitor: &Monitor,
) -> Result<Vec<Word>> {
    let start = Instant::now();
    let is_over = || start.elapsed() > LONGEST_READING || monitor.check().is_err();
    let mut read = |picture: &Picture| {
        let words = reader.read(picture, &is_over)?.unwrap_or_default();
        monitor.check().map(|()| words)
    };
    let words = read(picture)?;
    if confidence(&words) >= CLEAR {
        return Ok(words);
    }
    let pixels = picture.pixels.iter().rev().copied().collect();
    let mut turned = read(&Picture { pixels, ..*picture })?;
    if confidence(&turned) <= confidence(&words) {
        return Ok(words);
    }
    let (width, height) = (picture.width as f64, picture.height as f64);
    for word in &mut turned {
        word.start = (width - word.start.0, height - word.start.1);
        word.end = (width - word.end.0, height - word.end.1);
    }
    Ok(turned)
}

/// The mean of all words, or 0 if there are none.
fn confidence(words: &[Word]) -> f32 {
    words.iter().map(|word| word.confidence).sum::<f32>() / words.len().max(1) as f32
}

fn on_page(word: Word, to_points: f64) -> HiddenWord {
    let point = |(x, y): (f64, f64)| (x * to_points, y * to_points);
    HiddenWord {
        text: word.text,
        start: point(word.start),
        end: point(word.end),
        height: word.height * to_points,
    }
}
