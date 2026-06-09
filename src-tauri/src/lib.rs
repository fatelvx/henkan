mod converters;
mod models;
mod parsers;

use models::beatmap::{Beatmap, ExportConfig, SourceFormat};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

#[allow(dead_code)]
struct AppState {
    current_beatmap: Mutex<Option<Beatmap>>,
}

// ── .osz extraction ──────────────────────────────────────────

fn extract_osz(path: &str) -> Result<(Beatmap, String), String> {
    let file = fs::File::open(path).map_err(|e| format!("Failed to open .osz: {}", e))?;
    let mut archive =
        zip::ZipArchive::new(file).map_err(|e| format!("Invalid .osz (corrupt zip): {}", e))?;

    let tmp = std::env::temp_dir().join("henkan").join(
        &Path::new(path)
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string(),
    );
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).map_err(|e| format!("Failed to create temp dir: {}", e))?;

    let mut osu_content = None;
    let mut osu_name = String::new();

    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|e| format!("Zip error: {}", e))?;
        let name = entry.name().to_string();
        let lower = name.to_lowercase();

        if lower.ends_with(".osu") {
            let mut buf = Vec::new();
            entry
                .read_to_end(&mut buf)
                .map_err(|e| format!("Error reading {}: {}", name, e))?;
            osu_name = name;
            osu_content = Some(String::from_utf8(buf).map_err(|_| "Non-UTF8 in .osu".to_string())?);
        } else if lower.ends_with(".mp3")
            || lower.ends_with(".ogg")
            || lower.ends_with(".wav")
            || lower.ends_with(".jpg")
            || lower.ends_with(".jpeg")
            || lower.ends_with(".png")
            || lower.ends_with(".gif")
        {
            let target = tmp.join(&name);
            if let Some(parent) = target.parent() {
                let _ = fs::create_dir_all(parent);
            }
            let mut out =
                fs::File::create(&target).map_err(|e| format!("Failed to extract {}: {}", name, e))?;
            let mut buf = Vec::new();
            entry
                .read_to_end(&mut buf)
                .map_err(|e| format!("Error reading {}: {}", name, e))?;
            std::io::Write::write_all(&mut out, &buf)
                .map_err(|e| format!("Error writing {}: {}", name, e))?;
        }
    }

    let text = osu_content.ok_or("No .osu file found in .osz".to_string())?;
    let mut beatmap =
        parsers::osu::parse_osu(&text).map_err(|e| format!("Parse error in {}: {}", osu_name, e))?;
    beatmap.source_dir = tmp.to_string_lossy().to_string();
    beatmap.compute_duration();
    Ok((beatmap, tmp.to_string_lossy().to_string()))
}

// ── Tauri commands ──────────────────────────────────────────

#[tauri::command]
fn parse_file(path: String) -> Result<Beatmap, String> {
    let ext = path.rsplit('.').next().unwrap_or("").to_lowercase();

    match ext.as_str() {
        "osz" => {
            let (bm, _tmp_dir) = extract_osz(&path)?;
            Ok(bm)
        }
        "osu" => {
            let content =
                fs::read_to_string(&path).map_err(|e| format!("Failed to read file: {}", e))?;
            let dir = Path::new(&path)
                .parent()
                .unwrap_or(Path::new(""))
                .to_string_lossy()
                .to_string();
            let mut beatmap = parsers::osu::parse_osu(&content)
                .map_err(|e| format!("Parse error: {}", e))?;
            beatmap.source_dir = dir;
            beatmap.compute_duration();
            Ok(beatmap)
        }
        "sm" | "ssc" => {
            let content =
                fs::read_to_string(&path).map_err(|e| format!("Failed to read file: {}", e))?;
            let dir = Path::new(&path)
                .parent()
                .unwrap_or(Path::new(""))
                .to_string_lossy()
                .to_string();
            let mut beatmap = parsers::etterna::parse_sm(&content)
                .map_err(|e| format!("Parse error: {}", e))?;
            beatmap.source_dir = dir;
            beatmap.compute_duration();
            Ok(beatmap)
        }
        _ => Err("Unsupported file format. Use .osu, .osz, .sm, or .ssc".to_string()),
    }
}

#[tauri::command]
fn resolve_file(source_dir: String, filename: String) -> Result<String, String> {
    let path = Path::new(&source_dir).join(&filename);
    let resolved = if path.exists() { path } else { PathBuf::from(&filename) };
    resolved
        .canonicalize()
        .map(|p| p.to_string_lossy().to_string())
        .map_err(|_| format!("File not found: {}", filename))
}

#[tauri::command]
fn convert_beatmap(beatmap: Beatmap) -> Result<String, String> {
    match beatmap.source_format {
        SourceFormat::OsuMania => {
            converters::osu_to_etterna::convert(&beatmap)
                .map_err(|e| format!("Conversion error: {}", e))
        }
        SourceFormat::Etterna => {
            converters::etterna_to_osu::convert(&beatmap)
                .map_err(|e| format!("Conversion error: {}", e))
        }
    }
}

#[tauri::command]
fn export_beatmap(
    beatmap: Beatmap,
    config: ExportConfig,
    converted_content: String,
    output_dir: String,
) -> Result<String, String> {
    let folder_name = format!("{} - {} ({})", config.artist, config.title, config.creator);
    let safe_name: String = folder_name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || " _.-'!()".contains(c) { c } else { '_' })
        .collect();
    let export_path = Path::new(&output_dir).join(&safe_name);
    fs::create_dir_all(&export_path)
        .map_err(|e| format!("Failed to create export dir: {}", e))?;

    // Write converted beatmap (osu source converts to .sm, sm source to .osu)
    let out_ext = match beatmap.source_format {
        SourceFormat::OsuMania => "sm",
        SourceFormat::Etterna => "osu",
    };
    let out_filename = format!("{}.{}", safe_name, out_ext);
    fs::write(export_path.join(&out_filename), &converted_content)
        .map_err(|e| format!("Failed to write .{}: {}", out_ext, e))?;

    // Copy audio
    copy_media(&beatmap.source_dir, &config.audio_filename, &export_path, &config.audio_filename)?;

    // Copy background
    if let Some(ref bg) = config.background_filename {
        copy_media(&beatmap.source_dir, bg, &export_path, "bg.jpg")?;
    }

    // Copy banner (fallback to background)
    let banner_src = config
        .banner_filename
        .or_else(|| config.background_filename.clone());
    if let Some(ref b) = banner_src {
        let banner_path = export_path.join("banner.jpg");
        if !banner_path.exists() {
            copy_media(&beatmap.source_dir, b, &export_path, "banner.jpg")?;
        }
    }

    // Copy cdtitle if provided
    if let Some(ref cdt) = config.cdtitle_filename {
        copy_media(&beatmap.source_dir, cdt, &export_path, "cdtitle.jpg")?;
    }

    Ok(export_path.to_string_lossy().to_string())
}

fn copy_media(source_dir: &str, filename: &str, dest: &Path, dest_name: &str) -> Result<(), String> {
    let src_path = Path::new(source_dir).join(filename);
    let fallback = PathBuf::from(filename);
    let resolved = if src_path.exists() { src_path } else { fallback };
    if !resolved.exists() {
        return Err(format!("File not found: {} (looked in {} and cwd)", filename, source_dir));
    }
    fs::copy(&resolved, dest.join(dest_name))
        .map_err(|e| format!("Failed to copy {}: {}", dest_name, e))?;
    Ok(())
}

#[tauri::command]
fn read_file_as_data_url(path: String) -> Result<String, String> {
    use std::io::Read;
    let mut file = fs::File::open(&path).map_err(|e| format!("Failed to read: {}", e))?;
    let mut buf = Vec::new();
    file.read_to_end(&mut buf).map_err(|e| format!("Read error: {}", e))?;

    let ext = path.rsplit('.').next().unwrap_or("").to_lowercase();
    let mime = match ext.as_str() {
        "png" => "image/png",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "mp3" => "audio/mpeg",
        "ogg" => "audio/ogg",
        "wav" => "audio/wav",
        "flac" => "audio/flac",
        _ => {
            if ext == "jpg" || ext == "jpeg" { "image/jpeg" }
            else if ext == "m4a" { "audio/mp4" }
            else { "application/octet-stream" }
        }
    };

    let b64 = base64::Engine::encode(&base64::engine::general_purpose::STANDARD, &buf);
    Ok(format!("data:{};base64,{}", mime, b64))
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
            resolve_file,
            read_file_as_data_url,
            convert_beatmap,
            export_beatmap,
            save_file
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
