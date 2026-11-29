use crate::models::{ActionDef, ContextPlan, SelectedFile};

fn action(id: &str, label: &str, hint: &str, shortcut: &str) -> ActionDef {
    ActionDef {
        id: id.into(),
        label: label.into(),
        hint: hint.into(),
        shortcut: shortcut.into(),
    }
}

const IMAGES: &[&str] = &["png", "jpg", "jpeg", "webp", "bmp", "tiff", "gif"];
const ARCHIVES: &[&str] = &["zip", "rar", "7z", "tar", "gz", "bz2", "xz"];
const VIDEOS: &[&str] = &["mp4", "mov", "mkv", "avi", "webm", "m4v"];

pub fn plan(files: Vec<SelectedFile>) -> ContextPlan {
    let all = |set: &[&str]| {
        !files.is_empty() && files.iter().all(|f| set.contains(&f.ext.as_str()))
    };

    let actions = if all(IMAGES) {
        vec![
            action("convert-png", "Convertir a PNG", "PNG · sin metadatos", "Ctrl+1"),
            action("convert-jpg", "Convertir a JPG", "JPG · calidad 90", "Ctrl+2"),
            action("strip-exif", "Limpiar metadatos (EXIF)", "Reescribe el archivo limpio", "Ctrl+3"),
        ]
    } else if all(ARCHIVES) {
        vec![
            action("extract-here", "Extraer aquí", "Mismo directorio", "Ctrl+1"),
            action("extract-folder", "Extraer en carpeta", "Crea /archivo", "Ctrl+2"),
        ]
    } else if all(VIDEOS) {
        vec![
            action("to-gif", "Convertir a GIF", "Requiere FFmpeg", "Ctrl+1"),
            action("to-mp3", "Extraer audio (MP3)", "Requiere FFmpeg", "Ctrl+2"),
        ]
    } else if files.is_empty() {
        vec![]
    } else {
        vec![action("reveal", "Abrir ubicación", "Explorador de Windows", "Ctrl+1")]
    };

    ContextPlan { files, actions }
}