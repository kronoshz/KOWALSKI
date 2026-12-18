//! O seletor de pastas e de arquivos do Windows (IFileOpenDialog), sem plugin.

#[cfg(windows)]
pub fn pick_folder(title: &str, start: Option<&str>) -> Option<String> {
    let title = title.to_owned();
    let start = start.map(str::to_owned);
    // COM em apartamento próprio: os comandos do Tauri rodam em threads de trabalho.
    std::thread::spawn(move || unsafe { pick(&title, start.as_deref()) })
        .join()
        .ok()
        .flatten()
}

#[cfg(windows)]
unsafe fn pick(title: &str, start: Option<&str>) -> Option<String> {
    use windows::{
        core::HSTRING,
        Win32::System::Com::{
            CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_INPROC_SERVER,
            COINIT_APARTMENTTHREADED,
        },
        Win32::UI::Shell::{
            FileOpenDialog, IFileOpenDialog, IShellItem, SHCreateItemFromParsingName,
            FOS_FORCEFILESYSTEM, FOS_PICKFOLDERS, SIGDN_FILESYSPATH,
        },
    };
    unsafe {
        let init = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let result = (|| {
            let dialog: IFileOpenDialog =
                CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?;
            let options = dialog.GetOptions().ok()?;
            dialog
                .SetOptions(options | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM)
                .ok()?;
            let _ = dialog.SetTitle(&HSTRING::from(title));
            if let Some(start) = start.filter(|s| std::path::Path::new(s).is_dir()) {
                if let Ok(item) =
                    SHCreateItemFromParsingName::<_, _, IShellItem>(&HSTRING::from(start), None)
                {
                    let _ = dialog.SetFolder(&item);
                }
            }
            dialog.Show(None).ok()?;
            let item = dialog.GetResult().ok()?;
            let name = item.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
            let path = name.to_string().ok();
            CoTaskMemFree(Some(name.0 as _));
            path
        })();
        if init.is_ok() {
            CoUninitialize();
        }
        result
    }
}

#[cfg(not(windows))]
pub fn pick_folder(_: &str, _: Option<&str>) -> Option<String> {
    None
}

/// Escolhe um ou mais arquivos (`filter`: nome e padrão, como `("Mods", "*.dll;*.asi")`);
/// vazio se a pessoa cancelar.
#[cfg(windows)]
pub fn pick_files(title: &str, filter: (&str, &str)) -> Vec<String> {
    let title = title.to_owned();
    let (name, spec) = (filter.0.to_owned(), filter.1.to_owned());
    std::thread::spawn(move || unsafe { pick_many(&title, &name, &spec) })
        .join()
        .unwrap_or_default()
}

#[cfg(windows)]
unsafe fn pick_many(title: &str, name: &str, spec: &str) -> Vec<String> {
    use windows::{
        core::{HSTRING, PCWSTR},
        Win32::System::Com::{
            CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_INPROC_SERVER,
            COINIT_APARTMENTTHREADED,
        },
        Win32::UI::Shell::{
            Common::COMDLG_FILTERSPEC, FileOpenDialog, IFileOpenDialog, FOS_ALLOWMULTISELECT,
            FOS_FILEMUSTEXIST, FOS_FORCEFILESYSTEM, SIGDN_FILESYSPATH,
        },
    };
    unsafe {
        let init = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let result = (|| {
            let dialog: IFileOpenDialog =
                CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?;
            let options = dialog.GetOptions().ok()?;
            dialog
                .SetOptions(options | FOS_ALLOWMULTISELECT | FOS_FILEMUSTEXIST | FOS_FORCEFILESYSTEM)
                .ok()?;
            let _ = dialog.SetTitle(&HSTRING::from(title));
            let (name, spec) = (HSTRING::from(name), HSTRING::from(spec));
            let (all_name, all_spec) = (HSTRING::from("*.*"), HSTRING::from("*.*"));
            let filters = [
                COMDLG_FILTERSPEC { pszName: PCWSTR(name.as_ptr()), pszSpec: PCWSTR(spec.as_ptr()) },
                COMDLG_FILTERSPEC { pszName: PCWSTR(all_name.as_ptr()), pszSpec: PCWSTR(all_spec.as_ptr()) },
            ];
            let _ = dialog.SetFileTypes(&filters);
            dialog.Show(None).ok()?;
            let items = dialog.GetResults().ok()?;
            let mut paths = Vec::new();
            for i in 0..items.GetCount().ok()? {
                let Ok(item) = items.GetItemAt(i) else { continue };
                let Ok(name) = item.GetDisplayName(SIGDN_FILESYSPATH) else { continue };
                if let Ok(path) = name.to_string() {
                    paths.push(path);
                }
                CoTaskMemFree(Some(name.0 as _));
            }
            Some(paths)
        })();
        if init.is_ok() {
            CoUninitialize();
        }
        result.unwrap_or_default()
    }
}

#[cfg(not(windows))]
pub fn pick_files(_: &str, _: (&str, &str)) -> Vec<String> {
    Vec::new()
}
