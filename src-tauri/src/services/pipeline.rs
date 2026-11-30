use std::fs;
use std::io::{BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tauri::ipc::Channel;

use crate::models::ProgressEvent;
use sha2::{Digest, Sha256};

pub fn execute(
    action: &str,
    paths: &[String],
    tx: &Channel<ProgressEvent>,
    cancel: Option<Arc<AtomicBool>>,
) -> Result<String, String> {
    if paths.is_empty() {
        return Err("No hay archivos seleccionados".into());
    }

    let _ = tx.send(ProgressEvent::Started {
        action_id: action.into(),
        output: paths.join(" | "),
    });

    let out = match action {
        "probe" => {
            let _ = tx.send(ProgressEvent::Progress {
                percent: 100,
                message: "Contexto resuelto".into(),
            });
            paths.join(" | ")
        }

        // Imágenes
        "convert-png" => convert_images(paths, "png", tx, &cancel)?,
        "convert-jpg" => convert_images(paths, "jpg", tx, &cancel)?,
        "convert-webp" => convert_images(paths, "webp", tx, &cancel)?,
        "strip-exif" => convert_images(paths, "clean", tx, &cancel)?,
        "compress-image" => compress_images(paths, tx, &cancel)?,
        "resize-image" => resize_images(paths, tx, &cancel)?,
        "image-info" => image_info(paths)?,

        // Archivos
        "extract-here" => extract_archives(paths, false, tx, &cancel)?,
        "extract-folder" => extract_archives(paths, true, tx, &cancel)?,
        "create-zip" => create_zip(paths, tx, &cancel)?,
        "archive-info" => archive_info(paths)?,

        // Texto / datos
        "pretty-json" => format_json(paths, true, tx, &cancel)?,
        "minify-json" => format_json(paths, false, tx, &cancel)?,
        "count-words" => count_words(paths)?,
        "to-utf8" => to_utf8(paths, tx, &cancel)?,
        "rename-clean" => rename_clean(paths, tx, &cancel)?,

        // Hash
        "hash-sha256" => hash_sha256(paths, tx, &cancel)?,

        // Información genérica
        "file-info" => file_info(paths)?,

        // Pendientes de motor externo (Fase 2)
        "to-gif" | "to-mp4" | "extract-audio-mp3" | "compress-video" | "video-info"
        | "to-wav" | "normalize-audio" | "audio-info" | "pdf-to-images" | "pdf-merge"
        | "pdf-split" | "pdf-compress" | "pdf-info" => {
            let msg = format!(
                "Acción '{action}' pendiente de motor externo (FFmpeg/PDF). Se añadirá en la siguiente fase."
            );
            let _ = tx.send(ProgressEvent::Failed { message: msg.clone() });
            return Err(msg);
        }

        other => {
            let msg = format!("Acción no implementada: {other}");
            let _ = tx.send(ProgressEvent::Failed { message: msg.clone() });
            return Err(msg);
        }
    };

    let _ = tx.send(ProgressEvent::Finished { output: out.clone() });
    Ok(out)
}

// ---------- Imágenes ----------

fn convert_images(paths: &[String], mode: &str, tx: &Channel<ProgressEvent>, cancel: &Option<Arc<AtomicBool>>) -> Result<String, String> {
    let mut outputs = Vec::new();
    for (i, raw) in paths.iter().enumerate() {
        if cancel.as_ref().map(|c| c.load(Ordering::SeqCst)).unwrap_or(false) {
            return Err("Operación cancelada".into());
        }
        let src = Path::new(raw);
        let img = image::open(src).map_err(|e| format!("{}: {e}", src.display()))?;

        let dst = match mode {
            "png" => unique(&with_ext(src, "png")),
            "jpg" => unique(&with_ext(src, "jpg")),
            "webp" => unique(&with_ext(src, "webp")),
            _ => unique(&with_stem_suffix(src, "_clean")),
        };

        match mode {
            "jpg" => img
                .to_rgb8()
                .save_with_format(&dst, image::ImageFormat::Jpeg)
                .map_err(|e| e.to_string())?,
            "png" => img.save_with_format(&dst, image::ImageFormat::Png).map_err(|e| e.to_string())?,
            "webp" => img.save_with_format(&dst, image::ImageFormat::WebP).map_err(|e| e.to_string())?,
            _ => img.save(&dst).map_err(|e| e.to_string())?,
        }

        let text = dst.to_string_lossy().into_owned();
        outputs.push(text.clone());
        let percent = ((i + 1) as f32 / paths.len() as f32 * 100.0) as u8;
        let _ = tx.send(ProgressEvent::Progress { percent, message: text });
    }
    Ok(outputs.join(" | "))
}

fn compress_images(paths: &[String], tx: &Channel<ProgressEvent>, cancel: &Option<Arc<AtomicBool>>) -> Result<String, String> {
    let mut outputs = Vec::new();
    for (i, raw) in paths.iter().enumerate() {
        if cancel.as_ref().map(|c| c.load(Ordering::SeqCst)).unwrap_or(false) {
            return Err("Operación cancelada".into());
        }
        let src = Path::new(raw);
        let img = image::open(src).map_err(|e| format!("{}: {e}", src.display()))?;
        let dst = unique(&with_stem_suffix(src, "_compressed"));
        let mut file = fs::File::create(&dst).map_err(|e| e.to_string())?;
        let mut encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut file, 72);
        encoder
            .encode_image(&img.to_rgb8())
            .map_err(|e| e.to_string())?;
        let text = dst.to_string_lossy().into_owned();
        outputs.push(text.clone());
        let percent = ((i + 1) as f32 / paths.len() as f32 * 100.0) as u8;
        let _ = tx.send(ProgressEvent::Progress { percent, message: text });
    }
    Ok(outputs.join(" | "))
}

fn resize_images(paths: &[String], tx: &Channel<ProgressEvent>, cancel: &Option<Arc<AtomicBool>>) -> Result<String, String> {
    let mut outputs = Vec::new();
    for (i, raw) in paths.iter().enumerate() {
        if cancel.as_ref().map(|c| c.load(Ordering::SeqCst)).unwrap_or(false) {
            return Err("Operación cancelada".into());
        }
        let src = Path::new(raw);
        let img = image::open(src).map_err(|e| format!("{}: {e}", src.display()))?;
        let resized = img.thumbnail(1920, 1920);
        let dst = unique(&with_stem_suffix(src, "_1920"));
        resized.save(&dst).map_err(|e| e.to_string())?;
        let text = dst.to_string_lossy().into_owned();
        outputs.push(text.clone());
        let percent = ((i + 1) as f32 / paths.len() as f32 * 100.0) as u8;
        let _ = tx.send(ProgressEvent::Progress { percent, message: text });
    }
    Ok(outputs.join(" | "))
}

fn image_info(paths: &[String]) -> Result<String, String> {
    let mut lines = Vec::new();
    for raw in paths {
        let src = Path::new(raw);
        let meta = fs::metadata(src).map_err(|e| e.to_string())?;
        let dims = image::image_dimensions(src)
            .map(|(w, h)| format!("{w}x{h}"))
            .unwrap_or_else(|_| "n/a".into());
        lines.push(format!(
            "{} — {} — {} bytes",
            src.file_name().unwrap_or_default().to_string_lossy(),
            dims,
            meta.len()
        ));
    }
    Ok(lines.join(" | "))
}

// ---------- Archivos ----------

fn extract_archives(paths: &[String], into_folder: bool, tx: &Channel<ProgressEvent>, cancel: &Option<Arc<AtomicBool>>) -> Result<String, String> {
    let mut outputs = Vec::new();
    for (i, raw) in paths.iter().enumerate() {
        if cancel.as_ref().map(|c| c.load(Ordering::SeqCst)).unwrap_or(false) {
            return Err("Operación cancelada".into());
        }
        let src = Path::new(raw);
        let ext = src.extension().unwrap_or_default().to_string_lossy().to_lowercase();
        let parent = src.parent().unwrap_or_else(|| Path::new("."));

        let dest = if into_folder {
            let stem = src.file_stem().unwrap_or_default().to_string_lossy();
            let d = parent.join(stem.to_string());
            fs::create_dir_all(&d).map_err(|e| e.to_string())?;
            d
        } else {
            parent.to_path_buf()
        };

        match ext.as_str() {
            "zip" => {
                let file = fs::File::open(src).map_err(|e| e.to_string())?;
                let mut archive = zip::ZipArchive::new(file).map_err(|e| e.to_string())?;
                for j in 0..archive.len() {
                    let mut entry = archive.by_index(j).map_err(|e| e.to_string())?;
                    let out_path = dest.join(entry.name());
                    if entry.is_dir() {
                        fs::create_dir_all(&out_path).map_err(|e| e.to_string())?;
                    } else {
                        if let Some(p) = out_path.parent() {
                            fs::create_dir_all(p).map_err(|e| e.to_string())?;
                        }
                        let mut outfile = fs::File::create(&out_path).map_err(|e| e.to_string())?;
                        std::io::copy(&mut entry, &mut outfile).map_err(|e| e.to_string())?;
                    }
                }
            }
            "7z" => {
                sevenz_rust::decompress_file(src, &dest).map_err(|e| e.to_string())?;
            }
            other => {
                return Err(format!("Extracción no soportada para .{other} en esta fase"));
            }
        }

        outputs.push(dest.to_string_lossy().into_owned());
        let percent = ((i + 1) as f32 / paths.len() as f32 * 100.0) as u8;
        let _ = tx.send(ProgressEvent::Progress { percent, message: dest.to_string_lossy().into_owned() });
    }
    Ok(outputs.join(" | "))
}

fn create_zip(paths: &[String], tx: &Channel<ProgressEvent>, cancel: &Option<Arc<AtomicBool>>) -> Result<String, String> {
    let first = Path::new(&paths[0]);
    let parent = first.parent().unwrap_or_else(|| Path::new("."));
    let dst = unique(&parent.join("archivo.zip"));

    let file = fs::File::create(&dst).map_err(|e| e.to_string())?;
    let mut zip = zip::ZipWriter::new(file);
    let options = zip::write::FileOptions::<()>::default()
        .compression_method(zip::CompressionMethod::Deflated);

    for (i, raw) in paths.iter().enumerate() {
        if cancel.as_ref().map(|c| c.load(Ordering::SeqCst)).unwrap_or(false) {
            return Err("Operación cancelada".into());
        }
        let src = Path::new(raw);
        let name = src.file_name().unwrap_or_default().to_string_lossy();
        if src.is_file() {
            zip.start_file(name.to_string(), options).map_err(|e| e.to_string())?;
            let mut f = fs::File::open(src).map_err(|e| e.to_string())?;
            let mut buf = Vec::new();
            f.read_to_end(&mut buf).map_err(|e| e.to_string())?;
            zip.write_all(&buf).map_err(|e| e.to_string())?;
        }
        let percent = ((i + 1) as f32 / paths.len() as f32 * 100.0) as u8;
        let _ = tx.send(ProgressEvent::Progress { percent, message: name.to_string() });
    }
    zip.finish().map_err(|e| e.to_string())?;
    Ok(dst.to_string_lossy().into_owned())
}

fn archive_info(paths: &[String]) -> Result<String, String> {
    let mut lines = Vec::new();
    for raw in paths {
        let src = Path::new(raw);
        let meta = fs::metadata(src).map_err(|e| e.to_string())?;
        lines.push(format!(
            "{} — {} bytes",
            src.file_name().unwrap_or_default().to_string_lossy(),
            meta.len()
        ));
    }
    Ok(lines.join(" | "))
}

// ---------- Texto / datos ----------

fn format_json(paths: &[String], pretty: bool, tx: &Channel<ProgressEvent>, cancel: &Option<Arc<AtomicBool>>) -> Result<String, String> {
    let mut outputs = Vec::new();
    for (i, raw) in paths.iter().enumerate() {
        if cancel.as_ref().map(|c| c.load(Ordering::SeqCst)).unwrap_or(false) {
            return Err("Operación cancelada".into());
        }
        let src = Path::new(raw);
        let content = fs::read_to_string(src).map_err(|e| e.to_string())?;
        let value: serde_json::Value = serde_json::from_str(&content).map_err(|e| e.to_string())?;
        let formatted = if pretty {
            serde_json::to_string_pretty(&value).map_err(|e| e.to_string())?
        } else {
            serde_json::to_string(&value).map_err(|e| e.to_string())?
        };
        let suffix = if pretty { "_pretty" } else { "_min" };
        let dst = unique(&with_stem_suffix(src, suffix));
        fs::write(&dst, formatted).map_err(|e| e.to_string())?;
        let text = dst.to_string_lossy().into_owned();
        outputs.push(text.clone());
        let percent = ((i + 1) as f32 / paths.len() as f32 * 100.0) as u8;
        let _ = tx.send(ProgressEvent::Progress { percent, message: text });
    }
    Ok(outputs.join(" | "))
}

fn count_words(paths: &[String]) -> Result<String, String> {
    let mut lines = Vec::new();
    for raw in paths {
        let content = fs::read_to_string(raw).map_err(|e| e.to_string())?;
        let words = content.split_whitespace().count();
        let chars = content.chars().count();
        let lines_count = content.lines().count();
        lines.push(format!(
            "{}: {} palabras, {} caracteres, {} líneas",
            Path::new(raw).file_name().unwrap_or_default().to_string_lossy(),
            words,
            chars,
            lines_count
        ));
    }
    Ok(lines.join(" | "))
}

fn to_utf8(paths: &[String], tx: &Channel<ProgressEvent>, cancel: &Option<Arc<AtomicBool>>) -> Result<String, String> {
    let mut outputs = Vec::new();
    for (i, raw) in paths.iter().enumerate() {
        if cancel.as_ref().map(|c| c.load(Ordering::SeqCst)).unwrap_or(false) {
            return Err("Operación cancelada".into());
        }
        let src = Path::new(raw);
        let bytes = fs::read(src).map_err(|e| e.to_string())?;
        let text = String::from_utf8_lossy(&bytes);
        let dst = unique(&with_stem_suffix(src, "_utf8"));
        fs::write(&dst, text.as_bytes()).map_err(|e| e.to_string())?;
        let t = dst.to_string_lossy().into_owned();
        outputs.push(t.clone());
        let percent = ((i + 1) as f32 / paths.len() as f32 * 100.0) as u8;
        let _ = tx.send(ProgressEvent::Progress { percent, message: t });
    }
    Ok(outputs.join(" | "))
}

fn rename_clean(paths: &[String], tx: &Channel<ProgressEvent>, cancel: &Option<Arc<AtomicBool>>) -> Result<String, String> {
    let mut outputs = Vec::new();
    for (i, raw) in paths.iter().enumerate() {
        if cancel.as_ref().map(|c| c.load(Ordering::SeqCst)).unwrap_or(false) {
            return Err("Operación cancelada".into());
        }
        let src = Path::new(raw);
        let parent = src.parent().unwrap_or_else(|| Path::new("."));
        let stem = src.file_stem().unwrap_or_default().to_string_lossy();
        let ext = src.extension().unwrap_or_default().to_string_lossy();

        let mut clean: String = stem
            .chars()
            .map(|c| {
                if c.is_alphanumeric() || c == '-' || c == '_' {
                    c
                } else {
                    '_'
                }
            })
            .collect();
        // Colapsar guiones bajos repetidos
        while clean.contains("__") {
            clean = clean.replace("__", "_");
        }
        let clean = clean.trim_matches('_');

        let new_name = if ext.is_empty() {
            clean.to_string()
        } else {
            format!("{clean}.{ext}")
        };
        let mut dst = parent.join(new_name);
        if dst.exists() && dst != src {
            dst = unique(&dst);
        }
        if dst != src {
            fs::rename(src, &dst).map_err(|e| e.to_string())?;
        }
        let t = dst.to_string_lossy().into_owned();
        outputs.push(t.clone());
        let percent = ((i + 1) as f32 / paths.len() as f32 * 100.0) as u8;
        let _ = tx.send(ProgressEvent::Progress { percent, message: t });
    }
    Ok(outputs.join(" | "))
}

// ---------- Hash ----------

fn hash_sha256(paths: &[String], tx: &Channel<ProgressEvent>, cancel: &Option<Arc<AtomicBool>>) -> Result<String, String> {
    let mut lines = Vec::new();
    for (i, raw) in paths.iter().enumerate() {
        if cancel.as_ref().map(|c| c.load(Ordering::SeqCst)).unwrap_or(false) {
            return Err("Operación cancelada".into());
        }
        let file = fs::File::open(raw).map_err(|e| e.to_string())?;
        let mut reader = BufReader::new(file);
        let mut hasher = Sha256::new();
        let mut buf = [0u8; 65536];
        loop {
            let n = reader.read(&mut buf).map_err(|e| e.to_string())?;
            if n == 0 { break; }
            hasher.update(&buf[..n]);
        }
        let hex = format!("{:x}", hasher.finalize());
        lines.push(format!(
            "{}: {}",
            Path::new(raw).file_name().unwrap_or_default().to_string_lossy(),
            hex
        ));
        let percent = ((i + 1) as f32 / paths.len() as f32 * 100.0) as u8;
        let _ = tx.send(ProgressEvent::Progress { percent, message: hex });
    }
    Ok(lines.join(" | "))
}

// ---------- Info genérica ----------

fn file_info(paths: &[String]) -> Result<String, String> {
    let mut lines = Vec::new();
    for raw in paths {
        let src = Path::new(raw);
        let meta = fs::metadata(src).map_err(|e| e.to_string())?;
        lines.push(format!(
            "{} — {} bytes",
            src.file_name().unwrap_or_default().to_string_lossy(),
            meta.len()
        ));
    }
    Ok(lines.join(" | "))
}

// ---------- Utilidades ----------

fn with_ext(path: &Path, ext: &str) -> PathBuf {
    path.with_extension(ext)
}

fn with_stem_suffix(path: &Path, suffix: &str) -> PathBuf {
    let stem = path.file_stem().unwrap_or_default().to_string_lossy();
    let ext = path.extension().unwrap_or_default().to_string_lossy();
    let new_name = if ext.is_empty() {
        format!("{stem}{suffix}")
    } else {
        format!("{stem}{suffix}.{ext}")
    };
    path.with_file_name(new_name)
}

fn unique(path: &Path) -> PathBuf {
    if !path.exists() {
        return path.to_path_buf();
    }
    let stem = path.file_stem().unwrap_or_default().to_string_lossy();
    let ext = path.extension().unwrap_or_default().to_string_lossy();
    for n in 1..1000 {
        let name = if ext.is_empty() {
            format!("{stem}_{n}")
        } else {
            format!("{stem}_{n}.{ext}")
        };
        let candidate = path.with_file_name(name);
        if !candidate.exists() {
            return candidate;
        }
    }
    path.to_path_buf()
}