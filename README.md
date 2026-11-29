# JB Launcher

**JB Launcher** es una barra de comandos contextual para Windows 10/11: selecciona un archivo en el Explorador, pulsa un atajo y ejecuta acciones instantáneas (convertir imágenes, limpiar EXIF, extraer archivos, convertir vídeo/audio) sin abrir otra aplicación.

> Producto de **JB Software** — https://www.getjbsoftware.com/es/downloads

---

## Características del MVP

- Vive en la **bandeja del sistema** consumiendo muy pocos recursos.
- Atajo global **`Alt + Space`**.
- Detecta automáticamente los archivos seleccionados en el Explorador de Windows.
- Acciones contextuales por tipo de archivo:
  - Imágenes: `Convertir a PNG`, `Convertir a JPG`, `Limpiar metadatos (EXIF)`
  - Archivos comprimidos: `Extraer aquí`, `Extraer en carpeta`
  - Vídeo: `Convertir a GIF`, `Extraer audio (MP3)`
- Progreso mínimo, feedback sonoro sutil y cierre automático.
- Drag & drop directo sobre la barra.
- Firma discreta: `JB Launcher · by JB Software`.

---

## Stack tecnológico

- **Tauri v2** (Rust + React/TypeScript/TailwindCSS)
- Procesamiento local:
  - Imágenes: crate `image` (PNG, JPG, WEBP, ICO; re-encode elimina EXIF)
  - Archivos: `zip` / `7z` (Fase 2)
  - Vídeo/audio: wrapper sobre FFmpeg (Fase 2)

---

## Requisitos

- Windows 10/11
- Node.js 20 o superior
- Rust 1.90 o superior (`rustup`)
- (Opcional para vídeo) FFmpeg en `PATH` o en `%APPDATA%\JBLauncher\bin\ffmpeg.exe`

### Instalar Rust (si no lo tienes)

```powershell
winget install Rustlang.Rustup --silent --accept-package-agreements --accept-source-agreements
```

Cierra y vuelve a abrir la terminal para que `cargo` quede en el PATH.

---

## Instalación del proyecto

```powershell
cd D:\TechJBSoftware\JBLauncher
npm install
```

---

## Ejecutar en modo desarrollo

```powershell
cd D:\TechJBSoftware\JBLauncher
npm run tauri dev
```

Qué ocurre:
1. Se inicia Vite en `http://localhost:1420`.
2. Se compila y ejecuta la app Rust.
3. La app se queda en la **bandeja del sistema** (sin ventana visible).

Para probar:
1. Selecciona un archivo (o varios del mismo tipo) en el Explorador.
2. Pulsa **`Alt + Space`**.
3. La barra aparece centrada con las acciones disponibles.
4. Navega con `↑/↓`, ejecuta con `Enter` o `Ctrl+1/2/3`.
5. `Esc` cierra la barra.

---

## Ejecutar el binario ya compilado

```powershell
D:\TechJBSoftware\JBLauncher\src-tauri\target\debug\jb-launcher.exe
```

Se ejecuta en segundo plano. Usa `Alt + Space` para abrir la barra.

---

## Compilar release (instalador)

```powershell
cd D:\TechJBSoftware\JBLauncher
npm run tauri build
```

Salidas:
- Ejecutable: `src-tauri\target\release\jb-launcher.exe`
- Instalador MSI: `src-tauri\target\release\bundle\msi\`
- Instalador NSIS: `src-tauri\target\release\bundle\nsis\`

---

## Cómo usar JB Launcher

### Flujo básico
1. Selecciona un archivo en el Explorador de Windows.
2. Pulsa `Alt + Space`.
3. Elige una acción:
   - Con flechas `↑/↓` + `Enter`
   - O `Ctrl+1`, `Ctrl+2`, `Ctrl+3`
4. Se muestra una barra de progreso mínima.
5. El resultado se guarda **junto al archivo original**.
6. La barra se oculta automáticamente.

### Modo sin selección
Si pulsas `Alt + Space` sin archivo seleccionado:
- Verás el mensaje: *“Selecciona un archivo en tu explorador o arrástralo aquí”*.
- Puedes **arrastrar y soltar** archivos directamente sobre la barra.

### Tray (bandeja del sistema)
- Clic en el icono: abre la barra.
- Menú: **Abrir JB Launcher** / **Salir**.

---

## Atajos de teclado

| Tecla | Acción |
|---|---|
| `Alt + Space` | Abrir barra con la selección actual |
| `↑` / `↓` | Navegar acciones |
| `Enter` | Ejecutar acción seleccionada |
| `Ctrl + 1/2/3` | Ejecutar acción por posición |
| `Esc` | Cerrar barra |

---

## Solución de problemas

### `cargo` no se reconoce
Cierra y vuelve a abrir la terminal. Si persiste:
```powershell
$env:Path = "C:\Users\$env:USERNAME\.cargo\bin;" + $env:Path
```

### La app no aparece
- Revisa la **bandeja del sistema** (flecha `^`).
- El atajo `Alt + Space` puede estar capturado por otra app. Dime y lo cambio.

### Error de WebView2
Instala **Microsoft Edge WebView2 Runtime** (normal en Windows 10/11).

### No detecta la selección
- Asegúrate de que el Explorador tenga el foco y un archivo seleccionado **antes** de pulsar `Alt + Space`.
- Si usas paneles de terceros (Total Commander, etc.), la detección COM puede no aplicar.

---

## Desarrollo

### Estructura
```
src/              # React + TS + Tailwind
src-tauri/        # Rust + Tauri
CBAR/             # placeholder (no borrar sin confirmar)
```

### Comandos útiles
```powershell
npm run dev          # solo Vite
npm run build        # build frontend
npm run tauri dev    # app completa en dev
npm run tauri build  # release
```

---

## Marca

**JB Launcher · by JB Software**  
https://www.getjbsoftware.com/es/downloads