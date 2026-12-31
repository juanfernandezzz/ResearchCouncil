//! AJU-011 (PART-080): copia las investigaciones a otra carpeta, sin las sesiones de las cuentas.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

pub const BOTON: &str = "Respaldar investigaciones";
pub const TITULO_SELECTOR: &str = "Elige dónde guardar el respaldo";
pub const COPIANDO: &str = "Copiando tus investigaciones…";
pub const SIN_INVESTIGACIONES: &str = "Todavía no hay investigaciones que respaldar.";
pub const CARPETA_PROPIA: &str = "Elige una carpeta fuera de la de ResearchCouncil.";

/// Lo único que se copia de la carpeta de datos. Es una lista cerrada, y no «todo menos navegador», para que nada
/// que se agregue después salga sin decidirlo. Las conversaciones van primero: lo que una de ellas nombra ya está en
/// las demás carpetas cuando les toca.
const CARPETAS: [&str; 5] = [
    "conversaciones",
    "archivos",
    "informes",
    "revisiones-pares",
    "redactor",
];

#[derive(Debug, PartialEq)]
pub struct Respaldo {
    pub carpeta: PathBuf,
    pub copiados: usize,
    /// Lo que no se pudo copiar, por su ruta dentro de la carpeta de datos.
    pub fallaron: Vec<String>,
}

/// Copia las investigaciones de `datos` a una carpeta nueva dentro de `destino`. Lo que falla no corta el resto.
pub fn respaldar(datos: &Path, destino: &Path, sello: &str) -> Result<Respaldo, String> {
    // Sin seguir enlaces, ni siquiera para mirar: uno puede llevar a las sesiones.
    let hay = |c: &str| {
        let d = datos.join(c);
        fs::symlink_metadata(&d).is_ok_and(|m| m.is_dir())
            && fs::read_dir(d).is_ok_and(|mut e| e.next().is_some())
    };
    if !CARPETAS.iter().any(|c| hay(c)) {
        return Err(SIN_INVESTIGACIONES.into());
    }
    let no_se_pudo = |e: io::Error| format!("No se pudo hacer el respaldo: {e}");
    let real = destino.canonicalize().map_err(no_se_pudo)?;
    if real.starts_with(datos.canonicalize().map_err(no_se_pudo)?) {
        return Err(CARPETA_PROPIA.into());
    }
    let entera = destino.join(format!("ResearchCouncil - respaldo {sello}"));
    if entera.exists() {
        return Err(no_se_pudo(io::ErrorKind::AlreadyExists.into()));
    }
    // Lleva la marca hasta que está entero: si la app se cierra a mitad de la copia, el nombre lo dice.
    let mut carpeta = destino.join(format!("ResearchCouncil - respaldo {sello} (incompleto)"));
    fs::create_dir(&carpeta).map_err(no_se_pudo)?;
    let (copiados, fallaron) = copiar(datos, &carpeta, &mut |desde, hasta| {
        fs::copy(desde, hasta).map(|_| ())
    });
    if fallaron.is_empty() {
        // En Windows, un antivirus con un archivo recién copiado abierto frena el cambio de nombre por un momento.
        let mut intentos = 0;
        while let Err(e) = fs::rename(&carpeta, &entera) {
            intentos += 1;
            if intentos == 10 {
                return Err(no_se_pudo(e));
            }
            std::thread::sleep(Duration::from_millis(200));
        }
        carpeta = entera;
    }
    Ok(Respaldo {
        carpeta,
        copiados,
        fallaron,
    })
}

/// Copia cada carpeta de la lista con `copiar_archivo`: cuántos archivos llegaron y cuáles no.
fn copiar(
    datos: &Path,
    carpeta: &Path,
    copiar_archivo: &mut dyn FnMut(&Path, &Path) -> io::Result<()>,
) -> (usize, Vec<String>) {
    let (mut copiados, mut fallaron) = (0, Vec::new());
    for c in CARPETAS {
        let mut pendientes = vec![PathBuf::from(c)];
        while let Some(ruta) = pendientes.pop() {
            let (desde, hasta) = (datos.join(&ruta), carpeta.join(&ruta));
            let r = fs::symlink_metadata(&desde).and_then(|m| {
                if m.is_dir() {
                    fs::create_dir(&hasta)?;
                    for e in fs::read_dir(&desde)? {
                        let nombre = e?.file_name();
                        // Las descargas a medio guardar de un panel y los PDF a medio escribir de un informe.
                        let n = nombre.to_string_lossy();
                        if n != ".parcial" && !(n.starts_with('~') && n.ends_with(".tmp")) {
                            pendientes.push(ruta.join(nombre));
                        }
                    }
                } else if m.is_file() {
                    copiar_archivo(&desde, &hasta).inspect_err(|_| {
                        let _ = fs::remove_file(&hasta);
                    })?;
                    copiados += 1;
                } else {
                    // Un enlace puede llevar a las sesiones: no se sigue.
                    return Err(io::Error::other("es un enlace"));
                }
                Ok(())
            });
            match r {
                // Una carpeta de la lista que todavía no se usó.
                Err(e) if e.kind() == io::ErrorKind::NotFound && ruta == Path::new(c) => {}
                Err(_) => fallaron.push(ruta.to_string_lossy().replace('\\', "/")),
                Ok(()) => {}
            }
        }
    }
    fallaron.sort();
    (copiados, fallaron)
}

/// Lo que se le dice a la persona, y si es un problema.
pub fn resultado(r: &Result<Respaldo, String>) -> (String, bool) {
    const NOMBRADOS: usize = 3;
    let r = match r {
        Err(e) => return (e.clone(), true),
        Ok(r) => r,
    };
    let (n, carpeta, faltan) = (r.copiados, r.carpeta.display(), r.fallaron.len());
    if faltan == 0 {
        return (
            format!(
                "Respaldo listo: {n} archivos en {carpeta}. No lleva las sesiones de tus cuentas."
            ),
            false,
        );
    }
    let mut nombres = r.fallaron[..faltan.min(NOMBRADOS)].join(", ");
    if faltan > NOMBRADOS {
        nombres.push_str(&format!(" y {} más", faltan - NOMBRADOS));
    }
    (
        format!(
            "El respaldo quedó incompleto: se copiaron {n} archivos en {carpeta} y no se pudo con {faltan}: {nombres}."
        ),
        true,
    )
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// La carpeta de datos de una persona que ya investigó, y otra vacía para el respaldo.
    struct Prueba(PathBuf);

    impl Prueba {
        fn nueva(nombre: &str) -> Prueba {
            let p =
                std::env::temp_dir().join(format!("cc-respaldo-{nombre}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&p);
            fs::create_dir_all(p.join("otro disco")).unwrap();
            let s = Prueba(p);
            for ruta in [
                "conversaciones/c1.v2.jsonl",
                "archivos/r1/abc.pdf",
                "archivos/r1/etapas/P1-1.pdf",
                "archivos/r1/.parcial/grok-1.parcial",
                "informes/2026-12-31 1830 - Título/~4120-3.tmp",
                "informes/2026-12-31 1830 - Título/Respuestas de los investigadores/1 - Claude.md",
                "revisiones-pares/revision.txt",
                "redactor/redactor.txt",
                "navegador/Default/Network/Cookies",
                "diagnosticos/claude.json",
                "fallos.log",
                "seleccion-proveedores.json",
            ] {
                s.escribir(ruta);
            }
            s
        }

        fn datos(&self) -> PathBuf {
            self.0.join("ResearchCouncil")
        }

        fn destino(&self) -> PathBuf {
            self.0.join("otro disco")
        }

        fn escribir(&self, ruta: &str) {
            let r = self.datos().join(ruta);
            fs::create_dir_all(r.parent().unwrap()).unwrap();
            fs::write(r, ruta).unwrap();
        }
    }

    impl Drop for Prueba {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    /// Los archivos de una carpeta, por su ruta con «/», en orden.
    fn archivos(raiz: &Path) -> Vec<String> {
        let (mut v, mut pendientes) = (Vec::new(), vec![raiz.to_path_buf()]);
        while let Some(d) = pendientes.pop() {
            for e in fs::read_dir(d).unwrap().flatten() {
                if e.path().is_dir() {
                    pendientes.push(e.path());
                } else {
                    let r = e.path().strip_prefix(raiz).unwrap().to_path_buf();
                    v.push(r.to_string_lossy().replace('\\', "/"));
                }
            }
        }
        v.sort();
        v
    }

    const SELLO: &str = "2026-12-31 183005";

    // AJU-011: van las investigaciones, y ni las sesiones ni nada que no esté en la lista.
    #[test]
    fn respaldo_lleva_las_investigaciones_y_nunca_las_sesiones() {
        let p = Prueba::nueva("completo");
        let r = respaldar(&p.datos(), &p.destino(), SELLO).unwrap();
        assert_eq!(
            r.carpeta,
            p.destino()
                .join("ResearchCouncil - respaldo 2026-12-31 183005")
        );
        let esperados = [
            "archivos/r1/abc.pdf",
            "archivos/r1/etapas/P1-1.pdf",
            "conversaciones/c1.v2.jsonl",
            "informes/2026-12-31 1830 - Título/Respuestas de los investigadores/1 - Claude.md",
            "redactor/redactor.txt",
            "revisiones-pares/revision.txt",
        ];
        assert_eq!(archivos(&r.carpeta), esperados);
        assert_eq!((r.copiados, r.fallaron.len()), (6, 0));
        for ruta in esperados {
            assert_eq!(fs::read_to_string(r.carpeta.join(ruta)).unwrap(), ruta);
        }
    }

    // Un enlace puede llevar a cualquier parte, también a las sesiones: no se sigue, y se dice.
    #[cfg(unix)]
    #[test]
    fn respaldo_no_sigue_enlaces() {
        let p = Prueba::nueva("enlaces");
        let navegador = p.datos().join("navegador");
        fs::remove_dir_all(p.datos().join("redactor")).unwrap();
        std::os::unix::fs::symlink(&navegador, p.datos().join("redactor")).unwrap();
        std::os::unix::fs::symlink(&navegador, p.datos().join("informes/enlace")).unwrap();
        let r = respaldar(&p.datos(), &p.destino(), SELLO).unwrap();
        assert_eq!(r.fallaron, ["informes/enlace", "redactor"]);
        assert!(!archivos(&r.carpeta).iter().any(|a| a.contains("Cookies")));

        // Tampoco para saber si hay algo que copiar.
        for c in ["conversaciones", "archivos", "informes", "revisiones-pares"] {
            fs::remove_dir_all(p.datos().join(c)).unwrap();
        }
        assert_eq!(
            respaldar(&p.datos(), &p.destino(), "otro"),
            Err(SIN_INVESTIGACIONES.to_string())
        );
    }

    // Un respaldo cortado o al que le falta algo no se confunde con uno entero.
    #[cfg(unix)]
    #[test]
    fn respaldo_solo_el_entero_pierde_la_marca_de_incompleto() {
        let p = Prueba::nueva("marca");
        std::os::unix::fs::symlink("/", p.datos().join("redactor/enlace")).unwrap();
        let r = respaldar(&p.datos(), &p.destino(), SELLO).unwrap();
        assert!(r.carpeta.is_dir());
        assert!(
            r.carpeta
                .ends_with("ResearchCouncil - respaldo 2026-12-31 183005 (incompleto)"),
            "{:?}",
            r.carpeta
        );
    }

    // Lo que no se puede leer se nombra, no deja un archivo a medias y no corta lo demás.
    #[test]
    fn respaldo_un_archivo_que_falla_se_nombra_y_los_demas_van() {
        let p = Prueba::nueva("falla");
        let r = copiar(&p.datos(), &p.destino(), &mut |desde, hasta| {
            if desde.ends_with("abc.pdf") {
                fs::write(hasta, "a medias")?;
                return Err(io::Error::other("disco lleno"));
            }
            fs::copy(desde, hasta).map(|_| ())
        });
        assert_eq!((r.0, r.1), (5, vec!["archivos/r1/abc.pdf".to_string()]));
        assert!(!p.destino().join("archivos/r1/abc.pdf").exists());
    }

    // No se pisa un respaldo anterior ni se copia la carpeta de datos dentro de sí misma.
    #[test]
    fn respaldo_no_pisa_otro_ni_se_guarda_en_la_carpeta_de_datos() {
        let p = Prueba::nueva("lugar");
        respaldar(&p.datos(), &p.destino(), SELLO).unwrap();
        assert!(respaldar(&p.datos(), &p.destino(), SELLO).is_err());
        for dentro in [p.datos(), p.datos().join("informes")] {
            assert_eq!(
                respaldar(&p.datos(), &dentro, SELLO),
                Err(CARPETA_PROPIA.to_string())
            );
            assert!(!archivos(&dentro).iter().any(|a| a.contains("respaldo")));
        }
    }

    #[test]
    fn respaldo_sin_investigaciones_no_deja_carpeta() {
        let p = Prueba::nueva("vacio");
        for c in CARPETAS {
            fs::remove_dir_all(p.datos().join(c)).unwrap();
        }
        assert_eq!(
            respaldar(&p.datos(), &p.destino(), SELLO),
            Err(SIN_INVESTIGACIONES.to_string())
        );
        assert_eq!(fs::read_dir(p.destino()).unwrap().count(), 0);
    }

    #[test]
    fn respaldo_dice_como_quedo() {
        let con = |fallaron: &[&str]| {
            Ok(Respaldo {
                carpeta: PathBuf::from("D:/r"),
                copiados: 6,
                fallaron: fallaron.iter().map(|s| s.to_string()).collect(),
            })
        };
        assert_eq!(
            resultado(&con(&[])),
            (
                "Respaldo listo: 6 archivos en D:/r. No lleva las sesiones de tus cuentas.".into(),
                false
            )
        );
        assert_eq!(
            resultado(&con(&["a", "b"])),
            (
                "El respaldo quedó incompleto: se copiaron 6 archivos en D:/r y no se pudo con 2: a, b.".into(),
                true
            )
        );
        assert_eq!(
            resultado(&con(&["a", "b", "c", "d", "e"])).0,
            "El respaldo quedó incompleto: se copiaron 6 archivos en D:/r y no se pudo con 5: a, b, c y 2 más."
        );
        assert_eq!(resultado(&Err("x".into())), ("x".into(), true));
    }
}
