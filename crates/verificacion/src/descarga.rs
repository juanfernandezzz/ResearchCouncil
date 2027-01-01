//! ARR-008 y ARR-009: version.txt y el instalador del Release, con el mismo agente que las URLs de los
//! verificadores (proxy del sistema, sin cookies), como el HttpClient de Actualizador.cs.

use crate::{HttpSinCookies, proxy_para};
use nucleo::{actualizacion, archivos};
use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;
use std::time::Duration;

/// PART-078: por qué no quedó un instalador que se pueda abrir.
#[derive(Debug, PartialEq)]
pub enum Falla {
    /// Sin red, sin la huella o con la descarga cortada.
    SinDescarga(String),
    /// Llegó entero, pero no es el que se publicó.
    NoCoincide,
}

impl HttpSinCookies {
    /// PART-078 (ARR-009): la huella primero y después el archivo; solo da Ok si el sha256 de lo que quedó en el
    /// disco es el publicado. Si no coincide, lo borra.
    pub fn descargar_comprobado(
        &self,
        url: &str,
        url_huella: &str,
        destino: &Path,
        tiempo: Duration,
        avance: impl FnMut(u64, u64),
    ) -> Result<(), Falla> {
        let publicada = self
            .texto(url_huella, tiempo)
            .and_then(|t| actualizacion::huella(&t))
            .ok_or_else(|| Falla::SinDescarga("no se pudo leer la huella publicada".into()))?;
        let r = self
            .descargar(url, destino, tiempo, avance)
            .and_then(|()| std::fs::read(destino).map_err(|e| e.to_string()))
            .map_err(Falla::SinDescarga)
            .and_then(|bytes| {
                (archivos::sha256_hex(&bytes) == publicada)
                    .then_some(())
                    .ok_or(Falla::NoCoincide)
            });
        if r.is_err() {
            let _ = std::fs::remove_file(destino);
        }
        r
    }

    /// GET que solo da el cuerpo de un 2xx; cualquier otra cosa es un error con su motivo.
    fn pedir_cuerpo(
        &self,
        url: &str,
        tiempo: Duration,
    ) -> Result<ureq::http::Response<ureq::Body>, String> {
        let proxy = proxy_para(&self.proxy, url)
            .map(|p| ureq::Proxy::new(&p).map_err(|e| format!("proxy inválido: {e}")))
            .transpose()?;
        let r = self
            .agente
            .get(url)
            .config()
            .timeout_global(Some(tiempo))
            .proxy(proxy)
            .build()
            .call()
            .map_err(|e| e.to_string())?;
        if r.status().is_success() {
            Ok(r)
        } else {
            Err(format!("HTTP {}", r.status().as_u16()))
        }
    }

    /// ARR-008: el texto de un archivo del Release. Sin red, sin Release o con una respuesta rota da
    /// None: no se le avisa a nadie.
    pub fn texto(&self, url: &str, tiempo: Duration) -> Option<String> {
        self.pedir_cuerpo(url, tiempo)
            .ok()?
            .into_body()
            .read_to_string()
            .ok()
    }

    /// ARR-009: baja el archivo a `destino` avisando `(leído, total)`; el total es 0 si el servidor no
    /// lo dijo. Una descarga que queda corta es un error.
    pub fn descargar(
        &self,
        url: &str,
        destino: &Path,
        tiempo: Duration,
        mut avance: impl FnMut(u64, u64),
    ) -> Result<(), String> {
        let r = self.pedir_cuerpo(url, tiempo)?;
        let total = r.body().content_length().unwrap_or(0);
        let mut origen = r.into_body().into_reader();
        let mut archivo = File::create(destino).map_err(|e| e.to_string())?;
        let mut bloque = vec![0u8; 81920];
        let mut leido = 0u64;
        loop {
            let n = origen.read(&mut bloque).map_err(|e| e.to_string())?;
            if n == 0 {
                break;
            }
            archivo.write_all(&bloque[..n]).map_err(|e| e.to_string())?;
            leido += n as u64;
            avance(leido, total);
        }
        if total > 0 && leido != total {
            return Err("descarga incompleta".into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use std::io::{BufRead, BufReader};
    use std::net::TcpListener;

    /// Un servidor en 127.0.0.1 que contesta con lo dado a cada pedido; ninguna prueba sale a internet.
    fn servidor(respuesta: &'static [u8]) -> String {
        let escucha = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", escucha.local_addr().unwrap());
        std::thread::spawn(move || {
            for mut c in escucha.incoming().flatten() {
                let mut lector = BufReader::new(c.try_clone().unwrap());
                let mut linea = String::new();
                while lector.read_line(&mut linea).is_ok_and(|n| n > 2) {
                    linea.clear();
                }
                let _ = c.write_all(respuesta);
            }
        });
        base
    }

    fn http() -> HttpSinCookies {
        HttpSinCookies::con_proxy(crate::ProxyDelSistema::default())
    }

    fn carpeta(nombre: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("cc-descarga-{nombre}-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    const SEG: Duration = Duration::from_secs(5);

    #[test]
    fn texto_trae_el_cuerpo_de_un_200() {
        let base =
            servidor(b"HTTP/1.1 200 OK\r\nContent-Length: 6\r\nConnection: close\r\n\r\n0.2.7\n");
        assert_eq!(
            http().texto(&format!("{base}/version.txt"), SEG).as_deref(),
            Some("0.2.7\n")
        );
    }

    // ARR-008: sin Release (404) o sin red no se muestra nada.
    #[test]
    fn texto_sin_release_o_sin_red_da_none() {
        let base =
            servidor(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
        assert_eq!(http().texto(&format!("{base}/version.txt"), SEG), None);
        // Un puerto donde nadie escucha.
        let libre = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/version.txt", libre.local_addr().unwrap());
        drop(libre);
        assert_eq!(http().texto(&url, SEG), None);
    }

    #[test]
    fn descargar_avisa_el_avance_y_deja_el_archivo() {
        let base = servidor(
            b"HTTP/1.1 200 OK\r\nContent-Length: 10\r\nConnection: close\r\n\r\n0123456789",
        );
        let d = carpeta("ok");
        let destino = d.join("instalador.exe");
        let mut vistos = Vec::new();
        http()
            .descargar(&format!("{base}/i.exe"), &destino, SEG, |l, t| {
                vistos.push((l, t))
            })
            .unwrap();
        assert_eq!(std::fs::read(&destino).unwrap(), b"0123456789");
        assert_eq!(vistos.last(), Some(&(10, 10)));
        let _ = std::fs::remove_dir_all(&d);
    }

    // ARR-009: una descarga que queda corta es un error, no un instalador a medias.
    #[test]
    fn descargar_incompleta_es_un_error() {
        let base =
            servidor(b"HTTP/1.1 200 OK\r\nContent-Length: 10\r\nConnection: close\r\n\r\n01234");
        let d = carpeta("corta");
        let r = http().descargar(&format!("{base}/i.exe"), &d.join("i.exe"), SEG, |_, _| {});
        assert!(r.is_err(), "{r:?}");
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Un servidor con dos archivos: el instalador en /i.exe y su huella en /sha256.txt. `pedidos` anota las rutas.
    fn release(huella: Option<String>) -> (String, std::sync::Arc<std::sync::Mutex<Vec<String>>>) {
        let escucha = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", escucha.local_addr().unwrap());
        let pedidos = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let anotar = pedidos.clone();
        std::thread::spawn(move || {
            for mut c in escucha.incoming().flatten() {
                let mut lector = BufReader::new(c.try_clone().unwrap());
                let mut primera = String::new();
                let _ = lector.read_line(&mut primera);
                let ruta = primera.split(' ').nth(1).unwrap_or("").to_string();
                let mut linea = String::new();
                while lector.read_line(&mut linea).is_ok_and(|n| n > 2) {
                    linea.clear();
                }
                let (estado, cuerpo) = match (ruta.as_str(), &huella) {
                    ("/i.exe", _) => ("200 OK", "0123456789".to_string()),
                    (_, Some(h)) => ("200 OK", h.clone()),
                    _ => ("404 Not Found", String::new()),
                };
                anotar.lock().unwrap().push(ruta);
                let _ = write!(
                    c,
                    "HTTP/1.1 {estado}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{cuerpo}",
                    cuerpo.len()
                );
            }
        });
        (base, pedidos)
    }

    fn bajar(nombre: &str, huella: Option<&str>) -> (Result<(), Falla>, bool, Vec<String>) {
        let (base, pedidos) = release(huella.map(str::to_string));
        let d = carpeta(nombre);
        let destino = d.join("i.exe");
        let r = http().descargar_comprobado(
            &format!("{base}/i.exe"),
            &format!("{base}/sha256.txt"),
            &destino,
            SEG,
            |_, _| {},
        );
        let quedo = destino.exists();
        let _ = std::fs::remove_dir_all(&d);
        let vistos = pedidos.lock().unwrap().clone();
        (r, quedo, vistos)
    }

    // El sha256 de «0123456789», como lo escribe Get-FileHash.
    const HUELLA: &str = "84D89877F0D4041EFB6BF91A16F0248F2FD573E6AF05C19F96BEDB9F882F7882";

    // PART-078 (ARR-009): solo queda para abrir el instalador que se publicó.
    #[test]
    fn el_instalador_publicado_queda_para_abrirlo() {
        let (r, quedo, _) = bajar("huella-buena", Some(HUELLA));
        assert_eq!((r, quedo), (Ok(()), true));
    }

    #[test]
    fn un_instalador_que_no_es_el_publicado_se_borra() {
        let otra = HUELLA.replace('8', "9");
        let (r, quedo, _) = bajar("huella-otra", Some(&otra));
        assert_eq!((r, quedo), (Err(Falla::NoCoincide), false));
    }

    #[test]
    fn sin_la_huella_publicada_no_se_baja_nada() {
        for huella in [None, Some("<html>error</html>")] {
            let (r, quedo, vistos) = bajar("sin-huella", huella);
            assert!(matches!(r, Err(Falla::SinDescarga(_))), "{r:?}");
            assert!(!quedo);
            assert_eq!(vistos, ["/sha256.txt"]);
        }
    }
}
