# JB Launcher v0.2.0 — Notas de versión

## Novedades
- Matriz completa de acciones contextuales por tipo de archivo: imágenes, archivos comprimidos, vídeo, audio, PDF, documentos, ejecutables y genéricos.
- Operaciones reales: SHA-256 (streaming), crear/extraer ZIP, extraer 7Z, convertir/comprimir/redimensionar imágenes (PNG/JPG/WEBP), limpiar EXIF, formatear/minificar JSON, contar palabras, convertir a UTF-8, limpiar nombres de archivo, información de archivos.
- Historial de operaciones persistente (hasta 200 entradas) con estado, duración y salida.
- Búsqueda instantánea de acciones por nombre, descripción e id.
- Cancelación de operaciones en curso.
- Progreso global y por archivo, feedback sonoro y toasts.
- Seguridad: CSP endurecido, streaming para archivos grandes, nombres de salida únicos (sin sobrescribir).
- Interfaz renovada: Image Studio, vistas por categoría, tema claro/oscuro.

## Pendiente (Fase 2)
- Vídeo/audio (FFmpeg), PDF (motor PDF), OCR, HEIC/AVIF.
- Procesamiento por lotes con cola global y cancelación por ítem.
- Sistema de plugins.

## Requisitos
- Windows 10/11
- Microsoft Edge WebView2 Runtime (incluido en Windows 11).

## Instalación
- Instalador MSI/NSIS en la carpeta incluida.
- Ejecutable portable `jb-launcher.exe` (no requiere instalación).