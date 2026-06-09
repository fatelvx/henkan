mod converters;
mod models;
mod parsers;

use models::beatmap::{Beatmap, SourceFormat};
use std::fs;

use std::sync::Mutex;

#[allow(dead_code)]
struct AppState {
    current_beatmap: Mutex<Option<Beatmap>>,
}

#[tauri::command]
fn parse_file(path: String) -> Result<Beatmap, String> {
    let content = fs::read_to_string(&path).map_err(|e| format!("Failed to read file: {}", e))?;

    let extension = path.rsplit('.').next().unwrap_or("").to_lowercase();

    let beatmap = match extension.as_str() {
        "osu" => parsers::osu::parse_osu(&content).map_err(|e| format!("Parse error: {}", e))?,
        "sm" | "ssc" => {
            parsers::etterna::parse_sm(&content).map_err(|e| format!("Parse error: {}", e))?
        }
        _ => return Err("Unsupported file format. Use .osu, .sm, or .ssc".to_string()),
    };

    Ok(beatmap)
}

#[tauri::command]
fn convert_beatmap(beatmap: Beatmap) -> Result<String, String> {
    match beatmap.source_format {
        SourceFormat::OsuMania => converters::osu_to_etterna::convert(&beatmap)
            .map_err(|e| format!("Conversion error: {}", e)),
        SourceFormat::Etterna => converters::etterna_to_osu::convert(&beatmap)
            .map_err(|e| format!("Conversion error: {}", e)),
    }
}

#[tauri::command]
fn save_file(path: String, content: String) -> Result<(), String> {
    fs::write(&path, &content).map_err(|e| format!("Failed to save file: {}", e))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .manage(AppState {
            current_beatmap: Mutex::new(None),
        })
        .invoke_handler(tauri::generate_handler![
            parse_file,
            convert_beatmap,
            save_file
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
