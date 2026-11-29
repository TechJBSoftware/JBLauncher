use crate::models::{ActionDef, ContextPlan, SelectedFile};

fn action(id: &str, label: &str, hint: &str, shortcut: &str) -> ActionDef {
    ActionDef {
        id: id.into(),
        label: label.into(),
        hint: hint.into(),
        shortcut: shortcut.into(),
    }
}

const IMAGES: &[&str] = &[
    "png", "jpg", "jpeg", "webp", "bmp", "tiff", "gif", "heic", "heif", "avif", "ico",
];
const ARCHIVES: &[&str] = &["zip", "rar", "7z", "tar", "gz", "bz2", "xz", "tgz"];
const VIDEOS: &[&str] = &["mp4", "mov", "mkv", "avi", "webm", "m4v", "mpg", "mpeg"];
const AUDIO: &[&str] = &["mp3", "wav", "flac", "aac", "ogg", "m4a", "wma"];
const DOCUMENTS: &[&str] = &["txt", "md", "json", "xml", "yaml", "yml", "csv", "log", "ini"];
const PDFS: &[&str] = &["pdf"];
const EXECUTABLES: &[&str] = &["exe", "dll", "msi", "bat", "cmd", "ps1"];

fn all_of(files: &[SelectedFile], set: &[&str]) -> bool {
    !files.is_empty() && files.iter().all(|f| set.contains(&f.ext.as_str()))
}

pub fn plan(files: Vec<SelectedFile>) -> ContextPlan {
    let actions = if files.is_empty() {
        vec![]
    } else if all_of(&files, IMAGES) {
        vec![
            action("convert-png", "Convertir a PNG", "PNG · sin metadatos", "Ctrl+1"),
            action("convert-jpg", "Convertir a JPG", "JPG · calidad 90", "Ctrl+2"),
            action("convert-webp", "Convertir a WEBP", "Optimización web", "Ctrl+3"),
            action("compress-image", "Comprimir imagen", "Reducir tamaño", "Ctrl+4"),
            action("resize-image", "Redimensionar", "Ancho máx. 1920 px", "Ctrl+5"),
            action("strip-exif", "Eliminar metadatos EXIF", "Privacidad", "Ctrl+6"),
            action("image-info", "Obtener información", "Resolución, peso y formato", "Ctrl+7"),
        ]
    } else if all_of(&files, ARCHIVES) {
        vec![
            action("extract-here", "Extraer aquí", "Mismo directorio", "Ctrl+1"),
            action("extract-folder", "Extraer en carpeta", "Crea /archivo", "Ctrl+2"),
            action("create-zip", "Crear ZIP", "Comprimir selección", "Ctrl+3"),
            action("archive-info", "Obtener información", "Contenido y tamaño", "Ctrl+4"),
        ]
    } else if all_of(&files, VIDEOS) {
        vec![
            action("to-gif", "Convertir a GIF", "Requiere FFmpeg", "Ctrl+1"),
            action("to-mp4", "Convertir a MP4", "Requiere FFmpeg", "Ctrl+2"),
            action("extract-audio-mp3", "Extraer audio (MP3)", "Requiere FFmpeg", "Ctrl+3"),
            action("compress-video", "Comprimir vídeo", "Requiere FFmpeg", "Ctrl+4"),
            action("video-info", "Obtener información", "Resolución, códec y duración", "Ctrl+5"),
        ]
    } else if all_of(&files, AUDIO) {
        vec![
            action("to-mp3", "Convertir a MP3", "Requiere FFmpeg", "Ctrl+1"),
            action("to-wav", "Convertir a WAV", "Requiere FFmpeg", "Ctrl+2"),
            action("normalize-audio", "Normalizar audio", "Requiere FFmpeg", "Ctrl+3"),
            action("audio-info", "Obtener información", "Duración y bitrate", "Ctrl+4"),
        ]
    } else if all_of(&files, PDFS) {
        vec![
            action("pdf-to-images", "Convertir a imágenes", "Una imagen por página", "Ctrl+1"),
            action("pdf-merge", "Unir PDFs", "Si hay varios seleccionados", "Ctrl+2"),
            action("pdf-split", "Dividir PDF", "Una página por archivo", "Ctrl+3"),
            action("pdf-compress", "Comprimir PDF", "Reducir tamaño", "Ctrl+4"),
            action("pdf-info", "Obtener información", "Páginas y metadatos", "Ctrl+5"),
        ]
    } else if all_of(&files, DOCUMENTS) {
        vec![
            action("pretty-json", "Formatear JSON", "Indentación limpia", "Ctrl+1"),
            action("minify-json", "Minificar JSON", "Una sola línea", "Ctrl+2"),
            action("count-words", "Contar palabras", "Estadísticas de texto", "Ctrl+3"),
            action("to-utf8", "Convertir a UTF-8", "Normalizar codificación", "Ctrl+4"),
            action("file-info", "Obtener información", "Tamaño y codificación", "Ctrl+5"),
        ]
    } else if all_of(&files, EXECUTABLES) {
        vec![
            action("hash-sha256", "Calcular SHA-256", "Huella del archivo", "Ctrl+1"),
            action("file-info", "Obtener información", "Tamaño y metadatos", "Ctrl+2"),
        ]
    } else {
        vec![
            action("hash-sha256", "Calcular SHA-256", "Huella del archivo", "Ctrl+1"),
            action("rename-clean", "Limpiar nombre", "Quitar caracteres problemáticos", "Ctrl+2"),
            action("file-info", "Obtener información", "Tamaño y formato", "Ctrl+3"),
        ]
    };

    ContextPlan { files, actions }
}