#![cfg(windows)]

use std::thread;

use windows::core::{GUID, Interface};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_ALL, COINIT_APARTMENTTHREADED,
};
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Shell::{
    FolderItem, FolderItems, IShellFolderViewDual2, IShellWindows, IWebBrowser2,
};
use windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow;

const CLSID_SHELL_WINDOWS: GUID =
    GUID::from_u128(0x9ba05972_f6a8_11cf_a442_00a0c90a8f39);

pub fn selected_files() -> Result<Vec<String>, String> {
    let handle = thread::spawn(|| unsafe { read_selection_sta() });
    handle
        .join()
        .unwrap_or_else(|_| Err("El hilo COM terminó de forma inesperada".into()))
}

unsafe fn read_selection_sta() -> Result<Vec<String>, String> {
    let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);

    let result = (|| -> Result<Vec<String>, String> {
        let shell: IShellWindows = CoCreateInstance(&CLSID_SHELL_WINDOWS, None, CLSCTX_ALL)
            .map_err(|e| format!("CoCreateInstance(ShellWindows): {e}"))?;

        let foreground = GetForegroundWindow().0 as isize;
        let count = shell.Count().map_err(|e| e.to_string())?;
        let mut fallback: Option<Vec<String>> = None;

        for i in 0..count {
            let dispatch = shell.Item(&VARIANT::from(i)).map_err(|e| e.to_string())?;
            let browser: IWebBrowser2 = match dispatch.cast() {
                Ok(b) => b,
                Err(_) => continue,
            };

            let hwnd = browser.HWND().unwrap_or_default();
            let document = match browser.Document() {
                Ok(d) => d,
                Err(_) => continue,
            };

            let view: IShellFolderViewDual2 = match document.cast() {
                Ok(v) => v,
                Err(_) => continue,
            };

            let items: FolderItems = view.SelectedItems().map_err(|e| e.to_string())?;
            let total = items.Count().unwrap_or(0);
            if total <= 0 {
                continue;
            }

            let mut paths = Vec::with_capacity(total as usize);
            for j in 0..total {
                let item: FolderItem =
                    items.Item(&VARIANT::from(j)).map_err(|e| e.to_string())?;

                if item.IsFileSystem().unwrap_or_default().0 == 0 {
                    continue;
                }

                let path = item.Path().map_err(|e| e.to_string())?;
                let text = path.to_string();
                if !text.is_empty() {
                    paths.push(text);
                }
            }

            if paths.is_empty() {
                continue;
            }

            if hwnd.0 == foreground {
                return Ok(paths);
            }

            if fallback.is_none() {
                fallback = Some(paths);
            }
        }

        Ok(fallback.unwrap_or_default())
    })();

    CoUninitialize();
    result
}