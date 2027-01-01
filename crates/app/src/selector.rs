//! AJU-011 (PART-080): el selector de carpetas de Windows.

use std::path::PathBuf;

use windows::Win32::Foundation::{ERROR_CANCELLED, HWND};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
    CoTaskMemFree, CoUninitialize,
};
use windows::Win32::UI::Shell::{
    FOS_FORCEFILESYSTEM, FOS_PICKFOLDERS, FileOpenDialog, IFileOpenDialog, SIGDN_FILESYSPATH,
};
use windows::core::{HRESULT, HSTRING, Result};

/// La carpeta que elige la persona, o None si cancela. Bloquea el hilo hasta que responde: se llama desde uno propio,
/// nunca desde el de la interfaz. `duena` es la ventana que queda detrás.
pub fn elegir_carpeta(
    titulo: &str,
    duena: Option<isize>,
) -> std::result::Result<Option<PathBuf>, String> {
    // SAFETY: COM se inicia y se cierra en este hilo, y todo lo que devuelve se suelta antes, dentro de `elegir`.
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED)
            .ok()
            .map_err(|e| e.message())?;
        let r = elegir(titulo, duena);
        CoUninitialize();
        r.map_err(|e| e.message())
    }
}

/// SAFETY: el hilo tiene COM iniciado.
unsafe fn elegir(titulo: &str, duena: Option<isize>) -> Result<Option<PathBuf>> {
    // SAFETY: cada llamada usa un objeto recién creado y cadenas que viven mientras dura; la ruta se libera una vez.
    unsafe {
        let d: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)?;
        d.SetOptions(d.GetOptions()? | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM)?;
        d.SetTitle(&HSTRING::from(titulo))?;
        match d.Show(duena.map(|h| HWND(h as *mut _))) {
            Err(e) if e.code() == HRESULT::from_win32(ERROR_CANCELLED.0) => return Ok(None),
            r => r?,
        }
        let ruta = d.GetResult()?.GetDisplayName(SIGDN_FILESYSPATH)?;
        let carpeta = PathBuf::from(HSTRING::from_wide(ruta.as_wide()).to_os_string());
        CoTaskMemFree(Some(ruta.as_ptr() as *const _));
        Ok(Some(carpeta))
    }
}
