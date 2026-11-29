use std::path::{Path, PathBuf};
use tauri::ipc::Channel;

use crate::models::ProgressEvent;

pub fn execute(
    action: &str,
    paths: &[String],
    tx: &Channel<ProgressEvent>,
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
        "convert-png" => convert_images(paths, "png", tx)?,
        "convert-jpg" => convert_images(paths, "jpg", tx)?,
        "strip-exif" => convert_images(paths, "clean", tx)?,
        other => {
            let msg = format!("Acción pendiente de implementar: {other}");
            let _ = tx.send(ProgressEvent::Failed { message: msg.clone() });
            return Err(msg);
        }
    };

    let _ = tx.send(ProgressEvent::Finished { output: out.clone() });
    Ok(out)
}

fn convert_images(
    paths: &[String],
    mode: &str,
    tx: &Channel<ProgressEvent>,
) -> Result<String, String> {
    let mut outputs = Vec::new();

    for (i, raw) in paths.iter().enumerate() {
        let src = Path::new(raw);
        let img = image::open(src).map_err(|e| format!("{}: {e}", src.display()))?;

        let dst = match mode {
            "png" => unique(&with_ext(src, "png")),
            "jpg" => unique(&with_ext(src, "jpg")),
            _ => unique(&with_stem_suffix(src, "_clean")),
        };

        match mode {
            "jpg" => img
                .to_rgb8()
                .save_with_format(&dst, image::ImageFormat::Jpeg)
                .map_err(|e| e.to_string())?,
            _ => img.save(&dst).map_err(|e| e.to_string())?,
        }

        let text = dst.to_string_lossy().into_owned();
        outputs.push(text.clone());

        let percent = ((i + 1) as f32 / paths.len() as f32 * 100.0) as u8;
        let _ = tx.send(ProgressEvent::Progress {
            percent,
            message: text,
        });
    }

    Ok(outputs.join(" | "))
}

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