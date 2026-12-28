#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod compression;
mod editing;
mod entries;
mod export;
mod files;
mod history;
mod images;
mod jobs;
mod ocr;
mod outcome;
mod pages;
mod picks;
mod produce;
mod protect;
mod store;
mod theme;
mod updates;

use mimalloc::MiMalloc;

#[global_allocator]
static ALLOCATOR: MiMalloc = MiMalloc;

fn main() {
    leave_a_core_free();
    let result = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(files::Files::default())
        .manage(history::History::default())
        .manage(images::Pictures::default())
        .manage(jobs::Jobs::default())
        .manage(pages::Pages::start())
        .manage(updates::Updates::default())
        .setup(|app| Ok(theme::open_window(app)?))
        .register_asynchronous_uri_scheme_protocol(pages::SCHEME, pages::serve)
        .invoke_handler(tauri::generate_handler![
            files::open_files,
            editing::text_lines,
            editing::select_text,
            editing::preview_edits,
            editing::edit,
            images::add_picture,
            images::images_to_pdf,
            compression::compress,
            produce::produce,
            ocr::recognise,
            export::export_images,
            protect::protect,
            protect::unlock,
            protect::check_password,
            jobs::cancel,
            jobs::show_result,
            history::remember,
            history::recent_files,
            history::open_recent,
            history::find_recent,
            history::forget_recent,
            history::clear_recent,
            updates::find_update,
            updates::download_update,
            updates::install_update,
            updates::show_release_notes,
            theme::set_theme,
        ])
        .run(tauri::generate_context!());
    if let Err(error) = result {
        eprintln!("Hyper PDF could not start: {error}");
        std::process::exit(1);
    }
}

/// Compressing uses every thread it gets; the window needs one to stay responsive.
fn leave_a_core_free() {
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
    let pool = rayon::ThreadPoolBuilder::new().num_threads(threads.saturating_sub(1).max(1));
    if let Err(error) = pool.build_global() {
        eprintln!("using the default thread count: {error}");
    }
}
