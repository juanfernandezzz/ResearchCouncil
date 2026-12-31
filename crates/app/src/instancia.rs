//! ARR-014: una sola app abierta por carpeta de datos. Dos escribirían en el mismo registro y usarían el mismo perfil de
//! navegador. La marca es un mutex con nombre: si la app se cierra de golpe, Windows lo suelta solo.

use std::path::Path;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{
    CloseHandle, ERROR_ACCESS_DENIED, ERROR_ALREADY_EXISTS, GetLastError, HANDLE, HWND, LPARAM,
};
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetPropW, IsHungAppWindow, IsIconic, MB_ICONWARNING, MB_OK, MessageBoxW,
    SW_RESTORE, SetForegroundWindow, SetPropW, ShowWindowAsync,
};
use windows::core::{BOOL, HSTRING, w};

/// Cuánto se espera a que la otra muestre su ventana o termine de cerrarse.
const ESPERA: Duration = Duration::from_secs(5);

const NO_RESPONDE: &str = "ResearchCouncil ya está abierta con esta carpeta de datos, pero su ventana todavía no aparece o no responde.\n\nPuede estar terminando de abrirse: espera un momento y vuelve a intentarlo. Si pasa un minuto y sigue igual, ciérrala desde el Administrador de tareas; lo que ya está en el registro no se pierde.";

/// Mientras vive, esta carpeta de datos está tomada.
pub struct Unica(HANDLE);

impl Drop for Unica {
    fn drop(&mut self) {
        // SAFETY: el handle lo abrió `tomar` y se cierra una sola vez.
        let _ = unsafe { CloseHandle(self.0) };
    }
}

/// El nombre del mutex y de la marca de la ventana: el mismo para la misma carpeta, se escriba como se escriba.
fn nombre(datos: &Path) -> HSTRING {
    // La primera vez la carpeta no existe, y sin ella su ruta real no se puede leer.
    let _ = std::fs::create_dir_all(datos);
    let ruta = std::fs::canonicalize(datos).unwrap_or_else(|_| datos.to_path_buf());
    let sha = nucleo::archivos::sha256_hex(ruta.to_string_lossy().to_lowercase().as_bytes());
    HSTRING::from(format!("Local\\ResearchCouncil-{}", &sha[..32]))
}

/// None si otra app abierta la tiene.
fn tomar(nombre: &HSTRING) -> Result<Option<Unica>, windows::core::Error> {
    // SAFETY: `nombre` vive durante la llamada; GetLastError se lee justo después, en el mismo hilo.
    let (r, ultimo) = unsafe { (CreateMutexW(None, false, nombre), GetLastError()) };
    match r {
        Ok(h) => {
            let unica = Unica(h);
            Ok((ultimo != ERROR_ALREADY_EXISTS).then_some(unica))
        }
        // La abrió un proceso con más permisos: existe igual.
        Err(e) if e.code() == ERROR_ACCESS_DENIED.to_hresult() => Ok(None),
        Err(e) => Err(e),
    }
}

/// Marca la ventana de esta app para que otra que se abra con la misma carpeta la encuentre.
pub fn marcar(ventana: isize, datos: &Path) {
    // SAFETY: el HWND es el de la ventana de la app, viva; el valor de la propiedad es el mismo HWND y nadie lo desreferencia.
    let _ = unsafe {
        SetPropW(
            HWND(ventana as *mut _),
            &nombre(datos),
            Some(HANDLE(ventana as *mut _)),
        )
    };
}

/// La ventana de la app que está abierta con esa carpeta.
pub fn ventana_de(datos: &Path) -> Option<isize> {
    buscar(&nombre(datos))
}

fn buscar(nombre: &HSTRING) -> Option<isize> {
    struct Busca<'a>(&'a HSTRING, Option<isize>);
    unsafe extern "system" fn cada(h: HWND, p: LPARAM) -> BOOL {
        // SAFETY: `p` es el `Busca` de abajo, que vive mientras dura EnumWindows.
        let b = unsafe { &mut *(p.0 as *mut Busca) };
        // SAFETY: `h` lo da EnumWindows; si la ventana ya murió, GetPropW devuelve nulo.
        if !unsafe { GetPropW(h, b.0) }.is_invalid() {
            b.1 = Some(h.0 as isize);
            return BOOL(0);
        }
        BOOL(1)
    }
    let mut b = Busca(nombre, None);
    // SAFETY: `cada` solo corre durante esta llamada. Cortar la enumeración da un error que no lo es.
    let _ = unsafe { EnumWindows(Some(cada), LPARAM(&raw mut b as isize)) };
    b.1
}

/// Al abrir la app: la marca que hay que conservar hasta cerrar, o None si ya había otra y quedó al frente (o avisó que
/// no responde). Un error de Windows al pedir la marca no impide abrir la app: queda en fallos.log.
pub fn abrir(datos: &Path) -> Result<Option<Unica>, ()> {
    let nombre = nombre(datos);
    let limite = Instant::now() + ESPERA;
    loop {
        match tomar(&nombre) {
            Ok(Some(u)) => return Ok(Some(u)),
            Ok(None) => {}
            Err(e) => {
                crate::anotar_fallo(datos, &format!("instancia única: {}", e.code()));
                return Ok(None);
            }
        }
        // SAFETY: consultas y pedidos sobre un HWND que puede morir en el medio: en ese caso no hacen nada.
        if let Some(h) = buscar(&nombre).map(|h| HWND(h as *mut _))
            && !unsafe { IsHungAppWindow(h) }.as_bool()
        {
            unsafe {
                if IsIconic(h).as_bool() {
                    let _ = ShowWindowAsync(h, SW_RESTORE);
                }
                let _ = SetForegroundWindow(h);
            }
            return Err(());
        }
        if Instant::now() > limite {
            // SAFETY: textos que viven durante la llamada; sin ventana dueña.
            unsafe {
                MessageBoxW(
                    None,
                    &HSTRING::from(NO_RESPONDE),
                    w!("ResearchCouncil"),
                    MB_OK | MB_ICONWARNING,
                )
            };
            return Err(());
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn una_carpeta_la_tiene_una_sola_app_y_se_suelta_al_cerrar() {
        let base = std::env::temp_dir().join(format!("rc-unica-{}", std::process::id()));
        let (a, b) = (base.join("Datos"), base.join("otra"));
        let primera = tomar(&nombre(&a)).unwrap();
        assert!(primera.is_some());
        // La misma carpeta escrita de otra manera sigue siendo la misma.
        let igual = base.join("otra").join("..").join("DATOS");
        assert!(tomar(&nombre(&b)).unwrap().is_some());
        assert!(tomar(&nombre(&igual)).unwrap().is_none());
        drop(primera);
        assert!(tomar(&nombre(&a)).unwrap().is_some());
        let _ = std::fs::remove_dir_all(base);
    }
}
