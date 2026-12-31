//! PRU-T19: `-pruebainterfaz RUTA -fase N`, el port de PruebaInterfaz.cs. Maneja los controles reales
//! de la interfaz sobre una carpeta de prueba (-datos), nunca la real, con páginas locales en lugar de
//! los proveedores. Tres fases, cada una en un arranque distinto con la misma carpeta:
//! 1, primer arranque: la sesión se deduce del compositor; en la pantalla de inicio se mueve a un proveedor con el
//!    ratón y con el teclado, un puesto que no se puede dar dice por qué, sin un puesto no se empieza y las
//!    distribuciones se guardan y se borran; se confirma y se empieza, y se siembra una ronda en el registro.
//! 2, al reabrir: vuelve a la ronda en curso con su consejo; un reparto nuevo se guarda, no toca la ronda abierta y se
//!    aplica al empezar la siguiente.
//! 3, al reabrir sin una ronda en curso: la pantalla de inicio, con lo elegido y sin abrir páginas.

use std::path::Path;
use std::rc::Rc;
use std::time::{Duration, Instant};

use nucleo::ajustes;
use nucleo::inicio::{self, Reparto};
use nucleo::ronda;
use slint::platform::{Key, PointerEventButton, WindowEvent};
use slint::{ComponentHandle, Model, SharedString};

use crate::autoprueba::Anotador;
use crate::interfaz::Interfaz;

// En un orden distinto al de la lista: el elegido es el que se guarda y el de la ronda.
const INVESTIGADORES_ESPERADOS: [&str; 6] =
    ["gemini", "chatgpt", "claude", "grok", "mistral", "muse"];

async fn esperar(ms: u64) {
    let _ = chatcog::sleep(Duration::from_millis(ms)).await;
}

/// Espera hasta que la condición se cumpla o pase el límite.
async fn hasta(segundos: u64, mut condicion: impl FnMut() -> bool) {
    let limite = Instant::now() + Duration::from_secs(segundos);
    while Instant::now() < limite && !condicion() {
        esperar(100).await;
    }
}

pub async fn correr(i: Rc<Interfaz>, salida: &Path, fase: u32) -> i32 {
    let mut a = Anotador::default();
    a.linea(format!(
        "Prueba de la interfaz (T19), fase {fase}, {}, {}, {}",
        crate::ahora_local(),
        std::env::consts::OS,
        env!("CARGO_PKG_VERSION")
    ));
    esperar(300).await; // que se arme el diseño
    let r = match fase {
        1 => fase1(&mut a, &i).await,
        2 => fase2(&mut a, &i).await,
        _ => fase3(&mut a, &i).await,
    };
    a.grupo("prueba", r);
    let (texto, mut codigo) = a.cerrar();
    if let Err(e) = std::fs::write(salida, texto) {
        eprintln!("No se pudo escribir {}: {e}", salida.display());
        codigo = 1;
    }
    codigo
}

fn seleccion(i: &Interfaz) -> std::path::PathBuf {
    i.datos.join(ronda::ARCHIVO_SELECCION)
}

fn reparto_de(investigan: &[&str], integra: &str, verifican: &[&str], redacta: &str) -> Reparto {
    let lista = |v: &[&str]| v.iter().map(|id| id.to_string()).collect();
    Reparto {
        investigan: lista(investigan),
        integra: integra.into(),
        verifican: lista(verifican),
        redacta: redacta.into(),
    }
}

/// Los puestos de esta prueba, con dos verificadores (PART-056): Kimi integra y redacta.
fn esperado(investigan: &[&str]) -> Reparto {
    reparto_de(investigan, "kimi", &["qwen", "deepseek"], "kimi")
}

/// Cada caja de la pantalla de inicio, como la ve la persona: «Integra: Kimi».
fn cajas(i: &Interfaz) -> String {
    let ui = &i.ui;
    ui.get_grupos_izquierda()
        .iter()
        .chain(ui.get_grupos_derecha().iter())
        .map(|g| {
            let gente: Vec<String> = g.gente.iter().map(|p| p.nombre.to_string()).collect();
            format!("{}: {}", g.titulo, gente.join(","))
        })
        .collect::<Vec<_>>()
        .join(" | ")
}

/// El consejo que quedó escrito en el archivo.
fn guardado(i: &Interfaz) -> Option<Reparto> {
    let contenido = std::fs::read_to_string(seleccion(i)).ok()?;
    let c: Vec<&str> = i.conocidos.iter().map(String::as_str).collect();
    let roles = ronda::leer_roles(Some(&contenido), &c);
    let investigan = ronda::leer_investigadores(Some(&contenido), &c, &c, &roles);
    Some(Reparto::de(&investigan, &roles))
}

/// «Empezar con Investigación completa» y «Sí, empezar»; dice si quedó en la Ronda.
async fn empezar_y_confirmar(i: &Rc<Interfaz>) -> bool {
    let ui = &i.ui;
    ui.invoke_pedir_empezar();
    hasta(5, || ui.get_capa_abierta()).await;
    if ui.get_dialogo_titulo() != inicio::CONFIRMAR_TITULO {
        return false;
    }
    ui.invoke_dialogo_aceptar();
    hasta(30, || ui.get_seccion() == "ronda" && !ui.get_ocupado()).await;
    ui.get_seccion() == "ronda"
}

fn estado_cuenta(i: &Interfaz, id: &str) -> String {
    i.cuentas
        .iter()
        .find(|c| c.id == id)
        .map(|c| c.estado.to_string())
        .unwrap_or_default()
}

/// Como el toque en «Entrar»: espera hasta que el estado deje de ser provisional (60 s, como la Unity).
async fn entrar_y_esperar(i: &Rc<Interfaz>, id: &str) -> String {
    i.ui.invoke_entrar(SharedString::from(id));
    let provisional = |t: &str| {
        t == ajustes::SIN_COMPROBAR || t == ajustes::ABRIENDO || t == ajustes::COMPROBANDO
    };
    hasta(60, || !provisional(&estado_cuenta(i, id))).await;
    estado_cuenta(i, id)
}

fn opcion(m: slint::ModelRc<SharedString>, indice: i32) -> String {
    usize::try_from(indice)
        .ok()
        .and_then(|n| m.row_data(n))
        .map(|s| s.to_string())
        .unwrap_or_default()
}

fn comprobar_ronda(a: &mut Anotador, i: &Interfaz, nombre: &str, investigadores: &[&str]) {
    // D62: las filas de los roles son las tres del consejo (la Unity esperaba solo claude y grok).
    let esperadas: Vec<&str> = investigadores
        .iter()
        .copied()
        .chain(["kimi", "qwen", "deepseek"])
        .collect();
    let filas: Vec<String> = i.filas.iter().map(|f| f.id.to_string()).collect();
    let integrador = i
        .filas
        .iter()
        .find(|f| f.id == "kimi")
        .map(|f| f.estado.to_string())
        .unwrap_or_default();
    a.anotar(
        filas == esperadas && integrador == "Integra y redacta",
        nombre,
        &format!("filas [{}], Kimi: \"{integrador}\"", filas.join(",")),
    );
}

async fn tecla(ui: &crate::ventana::Ventana, k: Key) {
    let t: SharedString = k.into();
    ui.window()
        .dispatch_event(WindowEvent::KeyPressed { text: t.clone() });
    ui.window()
        .dispatch_event(WindowEvent::KeyReleased { text: t });
    esperar(50).await;
}

/// Pulsa en un punto, mueve el puntero hasta otro y suelta.
async fn arrastrar(ui: &crate::ventana::Ventana, desde: (f32, f32), a: (f32, f32)) {
    let w = ui.window();
    let en = |(x, y): (f32, f32)| slint::LogicalPosition::new(x, y);
    let button = PointerEventButton::Left;
    w.dispatch_event(WindowEvent::PointerMoved {
        position: en(desde),
    });
    w.dispatch_event(WindowEvent::PointerPressed {
        position: en(desde),
        button,
    });
    w.dispatch_event(WindowEvent::PointerMoved {
        position: en((desde.0, desde.1 + 10.0)),
    });
    w.dispatch_event(WindowEvent::PointerMoved { position: en(a) });
    // Lo que queda debajo del puntero se resuelve en la vuelta siguiente, como con un ratón de verdad.
    esperar(100).await;
    w.dispatch_event(WindowEvent::PointerReleased {
        position: en(a),
        button,
    });
    esperar(200).await;
}

/// El motivo de un renglón de «Mover a…»; vacío si se puede y None si no se ofrece.
fn motivo_de(i: &Rc<Interfaz>, id: &str, renglon: &str) -> Option<String> {
    i.abrir_menu(&format!("puesto:{id}"));
    let motivo = i
        .menu
        .iter()
        .find(|r| r.texto == renglon)
        .map(|r| r.motivo.to_string());
    i.ui.set_menu_abierto(false);
    motivo
}

/// RON-023 a RON-026: la pantalla de inicio, con el ratón, con el teclado y con el menú.
async fn comprobar_el_inicio(a: &mut Anotador, i: &Rc<Interfaz>) {
    let ui = &i.ui;
    let recomendada = "Investigan (7): ChatGPT,Gemini,Claude,Grok,Mistral,Muse,Consensus | Integra: Kimi | Verifican (3): Qwen,DeepSeek,Perplexity | Redacta: GLM | No participan (0): ";
    a.anotar(
        cajas(i) == recomendada
            && ui.get_distribucion() == "Recomendada"
            && ui.get_falta().is_empty()
            && ui.get_flujo_nombre() == "Investigación completa",
        "la pantalla de inicio abre con la distribución «Recomendada»",
        &format!("{}; «{}»", cajas(i), ui.get_distribucion()),
    );
    // RON-026: la marca de cada proveedor dice con palabras lo que dice el color.
    let sin: Vec<String> = ui
        .get_grupos_izquierda()
        .iter()
        .chain(ui.get_grupos_derecha().iter())
        .flat_map(|g| g.gente.iter().collect::<Vec<_>>())
        .filter(|p| p.marca == "Sin skills" && p.skills == "no")
        .map(|p| p.nombre.to_string())
        .collect();
    a.anotar(
        sin == ["Consensus", "Qwen", "DeepSeek", "Perplexity", "GLM"],
        "cada proveedor dice si es con skills o sin skills",
        &format!("sin skills [{}]", sin.join(",")),
    );

    // RON-024, con el ratón: ChatGPT sobre Kimi se intercambian en un solo paso.
    ui.window()
        .set_size(slint::LogicalSize::new(1280.0, 1000.0));
    esperar(400).await;
    let (x, y, ancho) = (ui.get_grupos_x(), ui.get_grupos_y(), ui.get_grupos_ancho());
    arrastrar(ui, (x + 60.0, y + 80.0), (x + ancho * 0.75, y + 60.0)).await;
    let r = i.reparto.borrow().clone();
    a.anotar(
        r.integra == "chatgpt"
            && r.investigan.first().map(String::as_str) == Some("kimi")
            && ui.get_mensaje_inicio() == "ChatGPT integra. Kimi investiga."
            && ui.get_distribucion() == "Sin guardar"
            && guardado(i).as_ref() == Some(&r),
        "arrastrar a un proveedor sobre otro los intercambia y queda guardado",
        &format!(
            "cajas en {x},{y} de {ancho}; «{}»; {}",
            ui.get_mensaje_inicio(),
            cajas(i)
        ),
    );

    // Soltar sobre el pie fijo, con una caja tapada debajo, no mueve a nadie.
    ui.window().set_size(slint::LogicalSize::new(1280.0, 600.0));
    esperar(400).await;
    let (x, y, ancho) = (ui.get_grupos_x(), ui.get_grupos_y(), ui.get_grupos_ancho());
    arrastrar(ui, (x + 60.0, y + 80.0), (x + ancho * 0.75, 585.0)).await;
    a.anotar(
        *i.reparto.borrow() == r,
        "soltar donde no se ve ningún lugar no mueve a nadie",
        &cajas(i),
    );
    ui.window()
        .set_size(slint::LogicalSize::new(1280.0, 1000.0));
    esperar(400).await;

    // Con el teclado: F4 lleva a «Distribución», dos Tab a «Mover a…» de Kimi, el primero de los que investigan. Al
    // elegir, el foco sigue al proveedor a su lugar nuevo.
    ui.invoke_enfocar(SharedString::from("inicio"));
    esperar(100).await;
    for k in [Key::Tab, Key::Tab, Key::Return] {
        tecla(ui, k).await;
    }
    hasta(5, || ui.get_menu_abierto()).await;
    let abrio = ui.get_menu_abierto();
    let primero = i.menu.row_data(0).map(|r| (r.grupo, r.texto));
    esperar(200).await;
    for k in [Key::Tab, Key::Return] {
        tecla(ui, k).await;
    }
    hasta(5, || !ui.get_menu_abierto()).await;
    esperar(300).await;
    let despues = cajas(i);
    tecla(ui, Key::Return).await;
    hasta(5, || ui.get_menu_abierto()).await;
    let vuelve = i.menu.row_data(0).map(|r| r.grupo.to_string());
    tecla(ui, Key::Escape).await;
    hasta(5, || !ui.get_menu_abierto()).await;
    a.anotar(
        abrio
            && primero
                .as_ref()
                .is_some_and(|(g, t)| g == "Mover a Kimi" && t == "Integrar")
            && despues == recomendada
            && ui.get_distribucion() == "Recomendada"
            && vuelve.as_deref() == Some("Mover a Kimi"),
        "con el teclado, «Mover a…» hace lo mismo y el foco sigue al proveedor",
        &format!("menú {abrio} {primero:?}; {despues}; al volver, {vuelve:?}"),
    );

    // RON-024: un puesto que la página no puede tomar se ofrece apagado, con el motivo, y no mueve a nadie.
    let antes = i.reparto.borrow().clone();
    let motivo = motivo_de(i, "consensus", "Integrar").unwrap_or_default();
    i.mover_puesto("consensus", &inicio::Movimiento::A(inicio::Grupo::Integra));
    a.anotar(
        motivo
            == "Consensus no puede tener un puesto: su página admite 10.000 caracteres por mensaje."
            && ui.get_mensaje_inicio() == motivo.as_str()
            && ui.get_mensaje_inicio_problema()
            && *i.reparto.borrow() == antes
            && motivo_de(i, "claude", "Integrar").as_deref() == Some(""),
        "un puesto que no se puede dar dice por qué y no mueve a nadie",
        &format!("«{motivo}»; {}", cajas(i)),
    );

    // RON-023: sin un puesto no se empieza ni se guarda, y se dice cuál falta.
    let archivo = guardado(i);
    let mut casos = Vec::new();
    let dos = ["chatgpt", "gemini"];
    for (r, falta) in [
        (
            reparto_de(&[], "kimi", &["qwen", "glm"], "kimi"),
            ronda::ERROR_POCOS_INVESTIGADORES,
        ),
        (
            reparto_de(&["chatgpt"], "kimi", &["qwen", "glm"], "kimi"),
            ronda::ERROR_POCOS_INVESTIGADORES,
        ),
        (
            reparto_de(&dos, "", &["qwen", "glm"], "kimi"),
            "Falta quien integra.",
        ),
        (
            reparto_de(&dos, "kimi", &["qwen"], "kimi"),
            "Faltan verificadores: son dos o tres.",
        ),
        (
            reparto_de(&dos, "kimi", &["qwen", "glm"], ""),
            "Falta quien redacta.",
        ),
    ] {
        i.poner_reparto(r, "");
        ui.invoke_pedir_empezar();
        esperar(50).await;
        let dicho = ui.get_falta().to_string();
        casos.push((
            dicho == falta && !ui.get_capa_abierta() && guardado(i) == archivo,
            dicho,
        ));
    }
    a.anotar(
        archivo.is_some() && casos.iter().all(|(bien, _)| *bien),
        "con un puesto vacío no se empieza ni se guarda, y dice cuál falta",
        &format!("{casos:?}"),
    );

    // RON-025: guardar con nombre, volver a «Recomendada», usar la guardada, reemplazarla solo con permiso y borrarla.
    let mio = esperado(&INVESTIGADORES_ESPERADOS);
    i.poner_reparto(mio.clone(), "");
    let guardar = async |nombre: &str| {
        ui.invoke_guardar_distribucion();
        hasta(5, || ui.get_capa_abierta() && ui.get_dialogo_con_campo()).await;
        ui.set_dialogo_campo(nombre.into());
        ui.invoke_dialogo_aceptar();
        esperar(200).await;
    };
    let elegir = async |renglon: &str| {
        i.abrir_menu("distribucion");
        let fila = i.menu.iter().position(|r| r.texto == renglon);
        ui.set_menu_abierto(false);
        if let Some(f) = fila {
            i.menu_item(f as i32);
        }
        esperar(100).await;
        fila.is_some()
    };
    guardar("De la prueba").await;
    let con_nombre = ui.get_distribucion().to_string();
    let vuelve = elegir("Recomendada").await && cajas(i) == recomendada;
    let usa = elegir("De la prueba").await && *i.reparto.borrow() == mio;
    a.anotar(
        con_nombre == "De la prueba"
            && vuelve
            && usa
            && ui.get_mensaje_inicio() == "Distribución «De la prueba» en uso.",
        "una distribución se guarda con nombre y se vuelve a usar",
        &format!(
            "«{con_nombre}»; vuelve {vuelve}; la usa {usa}; «{}»",
            ui.get_mensaje_inicio()
        ),
    );
    elegir("Recomendada").await;
    guardar("de la  PRUEBA").await;
    let pregunta = ui.get_dialogo_titulo().to_string();
    let abierto = ui.get_capa_abierta();
    // El foco pasa al diálogo nuevo, en «Cancelar»: Enter no reemplaza nada.
    tecla(ui, Key::Return).await;
    hasta(5, || !ui.get_capa_abierta()).await;
    let abierto = abierto && !ui.get_capa_abierta();
    let intacta = elegir("De la prueba").await && *i.reparto.borrow() == mio;
    let borra = elegir("Borrar «De la prueba»…").await && ui.get_capa_abierta();
    ui.invoke_dialogo_aceptar();
    esperar(200).await;
    let borrada = !elegir("De la prueba").await;
    a.anotar(
        abierto
            && pregunta == "Ya existe «De la prueba»"
            && intacta
            && borra
            && borrada
            && *i.reparto.borrow() == mio
            && ui.get_distribucion() == "Sin guardar",
        "reemplazar una distribución se pregunta, y borrarla no cambia los puestos",
        &format!(
            "«{pregunta}»; intacta {intacta}; borra {borra}, borrada {borrada}; {}",
            cajas(i)
        ),
    );
    ui.window().set_size(slint::LogicalSize::new(1280.0, 800.0));
    esperar(200).await;
}

/// PART-044 (C4): con el riel a la vista hay un primario, y se pinta #00FFFF, no con el acento de Windows.
fn comprobar_enfasis(a: &mut Anotador, i: &Rc<Interfaz>) {
    let (cian, detalle) = match i.ui.window().take_snapshot() {
        Ok(foto) => {
            let n = foto
                .as_slice()
                .iter()
                .filter(|p| (p.r, p.g, p.b) == (0, 255, 255))
                .count();
            (n > 500, format!("{n} píxeles #00FFFF"))
        }
        Err(e) => (false, format!("sin foto: {e}")),
    };
    a.anotar(cian, "el énfasis de los primarios es #00FFFF", &detalle);
}

// ---------------------------------------------------------------- fase 1

async fn fase1(a: &mut Anotador, i: &Rc<Interfaz>) -> Result<(), String> {
    let ui = &i.ui;
    a.anotar(
        !seleccion(i).exists()
            && ui.get_primer_arranque()
            && ui.get_seccion() == "ajustes"
            && !ui.get_riel_visible(),
        "primer arranque",
        &format!(
            "sin archivo de selección arranca la bienvenida, sin riel (sección visible: {})",
            if ui.get_seccion() == "ajustes" {
                "configuración"
            } else {
                "ronda"
            }
        ),
    );
    a.anotar(
        ui.get_titulo_ajustes() == ajustes::TITULO_BIENVENIDA
            && i.cuentas.row_count() >= i.conocidos.len(),
        "la bienvenida pide entrar a la cuenta de cada proveedor",
        &format!(
            "«{}», {} cuentas",
            ui.get_titulo_ajustes(),
            i.cuentas.row_count()
        ),
    );

    // T24: F1 llevaba a la Ayuda, y en la clase ancha, sin riel, la persona quedaba sin salida.
    let f1: SharedString = Key::F1.into();
    ui.window()
        .dispatch_event(WindowEvent::KeyPressed { text: f1.clone() });
    ui.window()
        .dispatch_event(WindowEvent::KeyReleased { text: f1 });
    esperar(100).await;
    a.anotar(
        ui.get_seccion() == "ajustes",
        "F1 en la guía no la deja",
        &format!(
            "configuración visible: {}; ayuda visible: {}",
            ui.get_seccion() == "ajustes",
            ui.get_seccion() == "ayuda"
        ),
    );

    let con_sesion = entrar_y_esperar(i, "chatgpt").await;
    a.anotar(
        con_sesion == "Sesión abierta",
        "sesión deducida, con compositor",
        &con_sesion,
    );
    ui.invoke_volver();
    let sin_sesion = entrar_y_esperar(i, "claude").await;
    a.anotar(
        sin_sesion.starts_with("Sin sesión"),
        "sesión deducida, sin compositor",
        &sin_sesion,
    );
    ui.invoke_volver();

    ui.invoke_empezar();
    hasta(30, || ui.get_seccion() == "inicio" && !ui.get_ocupado()).await;
    // En la clase compacta (el teléfono) no hay riel: se navega con el botón Menú, que abre el cajón (D3).
    let compacta = ui.get_compacta();
    let navegacion = compacta || ui.get_riel_visible();
    let abiertas = i.ronda.borrow().as_ref().map(|r| r.paneles().len());
    a.anotar(
        ui.get_seccion() == "inicio"
            && !ui.get_primer_arranque()
            && navegacion
            && abiertas == Some(0)
            && seleccion(i).exists(),
        "fin de la bienvenida",
        &format!(
            "la pantalla de inicio queda a la vista, con {} y sin abrir páginas ({abiertas:?})",
            if compacta {
                "el botón del cajón"
            } else {
                "el riel"
            }
        ),
    );
    ui.invoke_ir(SharedString::from("ronda"));
    esperar(100).await;
    a.anotar(
        ui.get_seccion() == "inicio",
        "sin una ronda empezada, «Ronda» es la pantalla de inicio",
        &ui.get_seccion(),
    );
    comprobar_el_inicio(a, i).await;

    // RON-023: el resumen antes de empezar; «Volver» no empieza nada.
    let mio = esperado(&INVESTIGADORES_ESPERADOS);
    ui.invoke_pedir_empezar();
    hasta(5, || ui.get_capa_abierta()).await;
    let resumen = ui.get_dialogo_texto().to_string();
    let (titulo, volver) = (
        ui.get_dialogo_titulo().to_string(),
        ui.get_dialogo_cancelar_texto().to_string(),
    );
    ui.invoke_dialogo_cancelar();
    esperar(200).await;
    a.anotar(
        titulo == "¿Seguro que quieres empezar con Investigación completa?"
            && volver == "Volver"
            && resumen.starts_with("Investigan (6): Gemini, ChatGPT, Claude, Grok, Mistral y Muse.\nIntegra y redacta: Kimi.\nVerifican (2): Qwen y DeepSeek.\nMensajes en total: 16, si nadie se retira.\nSesiones: 1 iniciada; sin iniciar: Claude; 7 sin comprobar.")
            && resumen.ends_with("Todavía no se envía nada.")
            && ui.get_seccion() == "inicio"
            && *i.reparto.borrow() == mio
            && guardado(i).as_ref() == Some(&mio),
        "la confirmación resume los puestos y «Volver» no empieza nada",
        &format!("«{titulo}», «{volver}»: {}", resumen.replace('\n', " / ")),
    );
    let en_la_ronda = empezar_y_confirmar(i).await;
    a.anotar(
        en_la_ronda && ui.get_paso_texto() == "Pegar la pregunta en los paneles",
        "«Sí, empezar» lleva a la Ronda",
        &format!("sección «{}», «{}»", ui.get_seccion(), ui.get_paso_texto()),
    );
    comprobar_enfasis(a, i);
    comprobar_ronda(
        a,
        i,
        "ronda con los puestos recién elegidos",
        &INVESTIGADORES_ESPERADOS,
    );

    // Una ronda en el registro, para que el arranque siguiente la restaure.
    let r = i.ronda.borrow().clone().ok_or("sin ronda")?;
    r.nucleo
        .pedir(|p| p.abrir_ronda("Pregunta de prueba de T19").map(|_| ()))
        .await
        .and_then(|v| v.map_err(|e| e.to_string()))
        .map_err(|e| format!("no se pudo sembrar la ronda: {e}"))?;

    // IFZ-014: la ronda sembrada aparece en el historial, sin informe.
    ui.invoke_ir(SharedString::from("historial"));
    hasta(10, || ui.get_anteriores().row_count() > 0).await;
    let filas: Vec<_> = ui.get_anteriores().iter().collect();
    let pregunta = filas
        .first()
        .map(|f| f.pregunta.to_string())
        .unwrap_or_default();
    let detalle = filas
        .first()
        .map(|f| f.detalle.to_string())
        .unwrap_or_default();
    a.anotar(
        filas.len() == 1
            && pregunta == "Pregunta de prueba de T19"
            && detalle.ends_with(" · llegó a Investigación · sin informe"),
        "historial con la ronda sembrada",
        &format!("{} filas; \"{pregunta}\", \"{detalle}\"", filas.len()),
    );
    ui.invoke_ir(SharedString::from("ronda"));
    // Para la fase 2: unas preferencias con un tamaño que no es un número (T24: la app no arrancaba).
    std::fs::write(
        i.datos.join(ajustes::ARCHIVO_APARIENCIA),
        "{\"tema\":\"oscuro\",\"texto\":\"abc\"}",
    )
    .map_err(|e| e.to_string())
}

// ---------------------------------------------------------------- fase 2

async fn fase2(a: &mut Anotador, i: &Rc<Interfaz>) -> Result<(), String> {
    let ui = &i.ui;
    hasta(30, || ui.get_seccion() == "ronda").await;
    a.anotar(
        !ui.get_primer_arranque() && ui.get_seccion() == "ronda",
        "reabrir",
        "con una ronda en curso arranca en la Ronda, sin la bienvenida",
    );
    let tema = opcion(ui.get_nombres_tema(), ui.get_idx_tema());
    let tamano = opcion(ui.get_nombres_tamano(), ui.get_idx_tamano());
    a.anotar(
        tema == "Oscuro" && tamano == "El del sistema",
        "un tamaño ilegible: el del sistema, y el tema se conserva",
        &format!("tema «{tema}», texto «{tamano}»"),
    );
    comprobar_ronda(
        a,
        i,
        "la ronda en curso vuelve con sus puestos",
        &INVESTIGADORES_ESPERADOS,
    );
    hasta(10, || ui.get_paso_texto() == "Capturar todos (0)").await;
    let titulo = ui.get_barra_titulo();
    let paso = ui.get_paso_texto();
    a.anotar(
        titulo == "Investigación · 2 de 7" && paso == "Capturar todos (0)",
        "ronda activa restaurada",
        &format!("\"{titulo}\", \"{paso}\""),
    );

    ui.invoke_ir(SharedString::from("ajustes"));
    esperar(50).await;
    let ruta = ui.get_ruta_datos();
    a.anotar(
        ui.get_seccion() == "ajustes" && ruta == i.datos.display().to_string(),
        "carpeta de datos",
        &ruta,
    );

    // RON-023: los puestos elegidos quedan para la ronda siguiente.
    let elegido = i.reparto.borrow().clone();
    let sin_grok = sin_grok();
    let nuevo = esperado(&sin_grok);
    i.poner_reparto(nuevo.clone(), "");
    a.anotar(
        elegido == esperado(&INVESTIGADORES_ESPERADOS) && guardado(i) == Some(nuevo),
        "al reabrir siguen los puestos elegidos, y un cambio se guarda",
        &format!("al reabrir {elegido:?}; guardado {:?}", guardado(i)),
    );

    // D25: un cambio de apariencia se guarda y avisa; el tema no cambia antes de reabrir.
    let antes = ui.get_oscuro_aplicado();
    ui.set_idx_tema(1);
    ui.invoke_apariencia_elegida();
    esperar(50).await;
    let aviso = ui.get_mensaje_apariencia();
    let despues = ui.get_oscuro_aplicado();
    a.anotar(
        aviso == ajustes::GUARDADO && antes && despues,
        "un cambio de apariencia no se aplica antes de reabrir",
        &format!("\"{aviso}\"; oscuro antes {antes}, después {despues}"),
    );

    ui.invoke_ir(SharedString::from("ronda"));
    esperar(50).await;
    comprobar_ronda(
        a,
        i,
        "con una ronda abierta, los puestos nuevos no la cambian",
        &INVESTIGADORES_ESPERADOS,
    );
    // Para la fase 3: un archivo con el tema y sin el tamaño; el tema se conserva.
    std::fs::write(
        i.datos.join(ajustes::ARCHIVO_APARIENCIA),
        "{\"tema\":\"oscuro\"}",
    )
    .map_err(|e| e.to_string())?;
    // RON-021: al abandonar la ronda se vuelve a la pantalla de inicio, y la siguiente lleva los puestos nuevos.
    hasta(30, || !ui.get_ocupado()).await;
    i.dialogo_abandonar();
    ui.invoke_dialogo_aceptar();
    hasta(30, || ui.get_seccion() == "inicio" && !ui.get_ocupado()).await;
    let al_inicio = ui.get_seccion() == "inicio" && ui.get_mensaje_inicio() == ronda::ABANDONADA;
    let empezo = empezar_y_confirmar(i).await;
    a.anotar(
        al_inicio && empezo,
        "al abandonar la ronda se vuelve a la pantalla de inicio",
        &format!("inicio {al_inicio}; empezó otra {empezo}"),
    );
    // La fila al frente se marca en el refresco que sigue a las filas nuevas.
    let lista = |i: &Interfaz| {
        i.filas.iter().filter(|f| !f.rol).count() == sin_grok.len()
            && i.filas.iter().any(|f| f.actual)
    };
    hasta(30, || lista(i) && !ui.get_ocupado()).await;
    // En la etapa Pregunta aparece el campo de la pregunta y baja la lista: se arrastra cuando ya está en su sitio.
    esperar(300).await;
    comprobar_ronda(
        a,
        i,
        "la ronda siguiente lleva los puestos nuevos",
        &sin_grok,
    );
    arrastrar_una_fila(a, i).await;
    Ok(())
}

/// PART-059 (AC5): arrastra la primera fila de los investigadores una fila hacia abajo con el puntero de Slint; un
/// clic corto, aunque el puntero se corra 3 px, selecciona. El orden queda en apariencia.json sin tocar el tema; la
/// fase 3 lo comprueba al reabrir.
async fn arrastrar_una_fila(a: &mut Anotador, i: &Rc<Interfaz>) {
    let ui = &i.ui;
    let w = ui.window();
    let x = ui.get_filas_x() + 40.0;
    let y = ui.get_filas_y() + 24.0;
    let en = |y: f32| slint::LogicalPosition::new(x, y);
    let izquierdo = PointerEventButton::Left;
    let investigadores = |i: &Interfaz| -> Vec<String> {
        i.filas
            .iter()
            .filter(|f| !f.rol)
            .map(|f| f.id.to_string())
            .collect()
    };
    let actual = |i: &Interfaz| {
        i.filas
            .iter()
            .find(|f| f.actual)
            .map(|f| f.id.to_string())
            .unwrap_or_default()
    };
    let antes = investigadores(i);
    let actual_antes = actual(i);
    w.dispatch_event(WindowEvent::PointerMoved { position: en(y) });
    w.dispatch_event(WindowEvent::PointerPressed {
        position: en(y),
        button: izquierdo,
    });
    w.dispatch_event(WindowEvent::PointerMoved {
        position: en(y + 10.0),
    });
    w.dispatch_event(WindowEvent::PointerMoved {
        position: en(y + 50.0),
    });
    w.dispatch_event(WindowEvent::PointerReleased {
        position: en(y + 50.0),
        button: izquierdo,
    });
    esperar(200).await;
    let despues = investigadores(i);
    let actual_despues = actual(i);
    let archivo =
        std::fs::read_to_string(i.datos.join(ajustes::ARCHIVO_APARIENCIA)).unwrap_or_default();
    let mut esperado = antes.clone();
    esperado.swap(0, 1);
    a.anotar(
        despues == esperado
            && actual_despues == actual_antes
            && archivo.starts_with(&format!(
                r#"{{"tema":"oscuro","orden":["{}","{}","#,
                esperado[0], esperado[1]
            )),
        "arrastrar una fila la mueve y guarda el orden",
        &format!(
            "antes [{}], después [{}]; al frente «{actual_antes}» y después «{actual_despues}»; la lista en y {}, y al terminar en {}; apariencia.json {archivo}",
            antes.join(","),
            despues.join(","),
            y - 24.0,
            ui.get_filas_y()
        ),
    );
    // Una fila que no está al frente: así el clic tiene algo que cambiar.
    let k = usize::from(despues.first() == Some(&actual_despues));
    let objetivo = despues.get(k).cloned().unwrap_or_default();
    let yk = y + 50.0 * k as f32;
    w.dispatch_event(WindowEvent::PointerMoved { position: en(yk) });
    w.dispatch_event(WindowEvent::PointerPressed {
        position: en(yk),
        button: izquierdo,
    });
    w.dispatch_event(WindowEvent::PointerMoved {
        position: en(yk + 3.0),
    });
    w.dispatch_event(WindowEvent::PointerReleased {
        position: en(yk + 3.0),
        button: izquierdo,
    });
    hasta(10, || actual(i) == objetivo).await;
    a.anotar(
        actual(i) == objetivo && investigadores(i) == esperado,
        "un clic corto en una fila la selecciona",
        &format!(
            "al frente «{}», se esperaba «{objetivo}»; filas [{}]",
            actual(i),
            investigadores(i).join(",")
        ),
    );
}

// ---------------------------------------------------------------- fase 3

fn sin_grok() -> Vec<&'static str> {
    INVESTIGADORES_ESPERADOS
        .iter()
        .copied()
        .filter(|id| *id != "grok")
        .collect()
}

async fn fase3(a: &mut Anotador, i: &Rc<Interfaz>) -> Result<(), String> {
    let ui = &i.ui;
    // RON-023: sin una ronda en curso, la app abre en la pantalla de inicio, con lo elegido y sin ninguna página.
    hasta(30, || ui.get_seccion() == "inicio" && !ui.get_ocupado()).await;
    let abiertas = i.ronda.borrow().as_ref().map(|r| r.paneles().len());
    let puestos = i.reparto.borrow().clone();
    a.anotar(
        ui.get_seccion() == "inicio"
            && abiertas == Some(0)
            && puestos == esperado(&sin_grok())
            && !ui.get_primer_arranque(),
        "al reabrir sin una ronda en curso, la pantalla de inicio sin abrir páginas",
        &format!(
            "sección «{}»; páginas {abiertas:?}; {puestos:?}",
            ui.get_seccion()
        ),
    );
    let empezo = empezar_y_confirmar(i).await;
    a.anotar(empezo, "y desde ahí se empieza", &ui.get_seccion());
    // RON-023: las páginas sin dónde escribir se avisan todas juntas, antes de pegar.
    let aviso = || ui.get_resultado().contains("dónde escribir");
    hasta(60, aviso).await;
    a.anotar(
        aviso(),
        "al empezar se dice en qué páginas falta la sesión",
        &ui.get_resultado(),
    );
    // PART-059 (AC5): la fase 2 arrastró Gemini debajo de ChatGPT; el orden vale al reabrir.
    let mut en_su_orden = sin_grok();
    en_su_orden.swap(0, 1);
    comprobar_ronda(
        a,
        i,
        "los puestos y el orden siguen al reabrir",
        &en_su_orden,
    );
    let investigadores: Vec<String> = i
        .filas
        .iter()
        .filter(|f| !f.rol)
        .map(|f| f.id.to_string())
        .collect();
    a.anotar(
        investigadores == en_su_orden,
        "el orden arrastrado vale al reabrir",
        &investigadores.join(","),
    );
    let tema = opcion(ui.get_nombres_tema(), ui.get_idx_tema());
    let tamano = opcion(ui.get_nombres_tamano(), ui.get_idx_tamano());
    a.anotar(
        tema == "Oscuro" && tamano == "El del sistema",
        "preferencias sin el tamaño: el tema se conserva",
        &format!("tema «{tema}», texto «{tamano}»"),
    );
    let oscuro = ui.get_oscuro_aplicado();
    a.anotar(
        oscuro,
        "el tema guardado se aplica al reabrir",
        &format!("oscuro: {oscuro}"),
    );

    // D26: el contenido llena la ventana en las tres clases, sin banda vacía abajo ni a la derecha. En la
    // compacta, además, no se sale: la sección más ancha, aun oculta, estiraba a todas.
    for (w, h) in [(1280.0, 800.0), (1000.0, 700.0), (500.0, 800.0)] {
        ui.window().set_size(slint::LogicalSize::new(w, h));
        esperar(300).await;
        let (aw, ah) = (ui.get_ancho_contenido(), ui.get_alto_contenido());
        let riel = if ui.get_riel_visible() { 128.0 } else { 0.0 };
        a.anotar(
            (aw + riel - w).abs() < 1.0 && (ah - h).abs() < 1.0,
            "el contenido llena la ventana",
            &format!("ventana {w}x{h}: contenido {aw}x{ah}, riel {riel}"),
        );
    }

    // E9: la barra de versión nueva mide lo de su botón más un poco de aire (antes sumaba 64 px por el botón de 48).
    ui.window().set_size(slint::LogicalSize::new(1280.0, 800.0));
    esperar(300).await;
    let sin_barra = ui.get_area_alto();
    ui.set_aviso_texto(SharedString::from(nucleo::actualizacion::aviso(
        "0.2.7", "0.2.1",
    )));
    ui.set_aviso_boton(SharedString::from(nucleo::actualizacion::BOTON_ACTUALIZAR));
    ui.set_aviso_visible(true);
    esperar(300).await;
    let barra = sin_barra - ui.get_area_alto();
    ui.set_aviso_visible(false);
    a.anotar(
        barra > 0.0 && barra <= 48.0,
        "la barra de versión nueva no pasa de 48 px",
        &format!("alto de la barra: {barra} px"),
    );

    // PART-027 (E6): la ventana de «Buscar actualizaciones» abre con el foco en «Más tarde», Esc la cierra sin
    // instalar y «Actualizar ahora» es solo del botón. El texto nombra lo que se pierde.
    i.dialogo_version_nueva("0.2.99");
    esperar(100).await;
    // PART-028 (C6): los textos van literales, no por sus constantes: si alguien las cambia, la prueba lo dice.
    let actual = env!("CARGO_PKG_VERSION");
    let cuerpo = format!(
        "Hay una versión nueva (0.2.99); tienes la {actual}. Al actualizar, la app se cierra y se vuelve a abrir. Lo que ya capturaste queda guardado; se pierde la pregunta que hayas escrito sin pegar y la respuesta que un panel siga generando sin capturar. Si un panel está respondiendo, espera, captura y actualiza después."
    );
    let abierta = ui.get_capa_abierta()
        && ui.get_dialogo_titulo() == "Hay una versión nueva"
        && ui.get_dialogo_aceptar_texto() == "Actualizar ahora"
        && ui.get_dialogo_cancelar_texto() == "Más tarde"
        && ui.get_dialogo_foco_en_cancelar()
        && ui.get_dialogo_texto() == cuerpo.as_str();
    let esc: SharedString = Key::Escape.into();
    ui.window()
        .dispatch_event(WindowEvent::KeyPressed { text: esc.clone() });
    ui.window()
        .dispatch_event(WindowEvent::KeyReleased { text: esc });
    esperar(100).await;
    a.anotar(
        abierta
            && !ui.get_capa_abierta()
            && !ui.get_aviso_visible()
            && ui.get_aviso_progreso() < 0.0,
        "la ventana de versión nueva: foco en Más tarde y Esc no instala",
        &format!(
            "abierta con sus textos: {abierta}; sigue abierta tras Esc: {}; descargando: {}",
            ui.get_capa_abierta(),
            ui.get_aviso_visible()
        ),
    );

    // PART-028 (C6, hallazgo 4): con otro diálogo abierto la versión nueva no pisa la ventana: se ofrece en el
    // aviso de arriba, con «Actualizar», sin descargar nada. Esc cierra el diálogo que estaba y no instala.
    i.dialogo_version_nueva("0.2.99");
    esperar(100).await;
    i.dialogo_version_nueva("0.2.98");
    esperar(100).await;
    let ofrecida = ui.get_dialogo_titulo() == "Hay una versión nueva"
        && ui.get_aviso_visible()
        && ui.get_aviso_boton() == "Actualizar"
        && ui.get_aviso_progreso() < 0.0
        && ui.get_aviso_texto()
            == format!(
                "Hay una versión nueva (0.2.98); tienes la {actual}. Lo capturado queda guardado; antes de actualizar, captura lo que un panel siga generando."
            )
            .as_str();
    let esc: SharedString = Key::Escape.into();
    ui.window()
        .dispatch_event(WindowEvent::KeyPressed { text: esc.clone() });
    ui.window()
        .dispatch_event(WindowEvent::KeyReleased { text: esc });
    esperar(100).await;
    let sin_instalar = !ui.get_capa_abierta() && ui.get_aviso_progreso() < 0.0;
    ui.set_aviso_visible(false);
    ui.set_aviso_texto(SharedString::new());
    ui.set_aviso_boton(SharedString::new());
    ui.set_aviso_nueva(SharedString::new());
    a.anotar(
        ofrecida && sin_instalar,
        "con otro diálogo abierto, la versión nueva se ofrece arriba y no instala",
        &format!("ofrecida en el aviso: {ofrecida}; sin instalar tras Esc: {sin_instalar}"),
    );

    // D27, A3: el asa no deja el panel por debajo de su alto mínimo; con lugar de sobra, el tope es 600.
    for (h, tope) in [(600.0, false), (1400.0, true)] {
        ui.window().set_size(slint::LogicalSize::new(1280.0, h));
        ui.set_etapa_pregunta(true);
        ui.set_alto_pregunta(96.0);
        esperar(100).await;
        let m = ui.invoke_maximo_del_asa();
        let resta = ui.get_area_alto() - (m - 96.0);
        let ok = if tope {
            (m - 600.0).abs() < 0.5
        } else {
            m < 600.0 && (resta - crate::ventana::ALTO_MINIMO_PANEL).abs() < 1.0
        };
        a.anotar(
            ok,
            "el asa respeta el alto mínimo del panel",
            &format!("ventana 1280x{h}: máximo {m}, al panel le quedarían {resta}"),
        );
    }

    // IFZ-013: en la clase compacta no hay riel; el cajón aparta la página y se cierra al elegir.
    hasta(30, || i.panel_visible().is_some()).await;
    ui.window().set_size(slint::LogicalSize::new(500.0, 800.0));
    hasta(5, || ui.get_compacta()).await;
    let sin_riel = ui.get_compacta() && !ui.get_riel_visible();
    ui.set_cajon_abierto(true);
    esperar(200).await;
    let apartada = i.panel_visible().is_some_and(|p| p.real_rect().0 < 0);
    ui.invoke_ir(SharedString::from("historial"));
    esperar(50).await;
    a.anotar(
        sin_riel && apartada && !ui.get_cajon_abierto() && ui.get_seccion() == "historial",
        "cajón en la clase compacta",
        &format!(
            "compacta sin riel: {sin_riel}; página apartada: {apartada}; cajón abierto: {}; sección: {}",
            ui.get_cajon_abierto(),
            ui.get_seccion()
        ),
    );

    // PART-028 (C3, hallazgo 6): «Buscando actualizaciones…» no se queda pegado. Una búsqueda que no vuelve
    // (hilo colgado, red sin respuesta) pasa, al vencer el techo, a la falla; y cuando el hilo por fin
    // termine, su resultado tardío no pisa esa línea.
    let sin_revision =
        "No se pudo revisar si hay una versión nueva. Revisa tu conexión e inténtalo otra vez.";
    ui.set_busqueda_estado(SharedString::new());
    crate::actualizador::buscar_con(ui, Duration::from_millis(300), || {
        std::thread::sleep(Duration::from_millis(1500));
        nucleo::actualizacion::Busqueda::AlDia
    });
    let buscando = ui.get_busqueda_estado() == "Buscando actualizaciones…";
    esperar(800).await;
    let vencida = ui.get_busqueda_estado() == sin_revision;
    esperar(1500).await;
    let tardia = ui.get_busqueda_estado() == sin_revision;
    a.anotar(
        buscando && vencida && tardia,
        "Buscar actualizaciones no se queda en «Buscando…»",
        &format!(
            "buscando: {buscando}; a los 800 ms dice la falla: {vencida}; el resultado tardío no la pisa: {tardia}; línea: «{}»",
            ui.get_busqueda_estado()
        ),
    );

    // PART-028 (C4, hallazgo 7): la línea de estado se limpia al salir de Ayuda.
    ui.invoke_ir(SharedString::from("ayuda"));
    ui.set_busqueda_estado(SharedString::from("Tienes la última versión (0.2.5)."));
    ui.invoke_ir(SharedString::from("ajustes"));
    esperar(50).await;
    let limpia = ui.get_busqueda_estado().is_empty();
    // Una búsqueda en curso al salir de Ayuda tampoco pinta su resultado cuando llega tarde.
    ui.invoke_ir(SharedString::from("ayuda"));
    crate::actualizador::buscar_con(ui, Duration::from_secs(30), || {
        std::thread::sleep(Duration::from_millis(500));
        nucleo::actualizacion::Busqueda::AlDia
    });
    ui.invoke_ir(SharedString::from("ajustes"));
    esperar(1200).await;
    let tarde_limpia = ui.get_busqueda_estado().is_empty();
    ui.invoke_ir(SharedString::from("ayuda"));
    esperar(50).await;
    a.anotar(
        limpia && tarde_limpia && ui.get_busqueda_estado().is_empty(),
        "la línea de Buscar actualizaciones se limpia al salir de Ayuda",
        &format!(
            "tras salir: «{}»; resultado tardío no la pisa: {tarde_limpia}; al volver: «{}»",
            if limpia { "" } else { "con texto" },
            ui.get_busqueda_estado()
        ),
    );
    // PART-037 (B3): en Ayuda los créditos de terceros quedan plegados detrás de un botón, y se pliegan al salir.
    let w = crate::lector::hwnd_de(ui.window()).ok_or("sin el HWND de la ventana")?;
    let nombres = |w: isize| {
        let h = crate::lector::en_hilo(w, |u| {
            Ok(u.nodos()?.into_iter().map(|n| n.nombre).collect::<Vec<_>>())
        });
        async move {
            hasta(60, || h.is_finished()).await;
            if !h.is_finished() {
                return Vec::new();
            }
            h.join().ok().and_then(Result::ok).unwrap_or_default()
        }
    };
    // La lista de accesibilidad solo trae lo que cabe en la ventana: se alarga para ver Ayuda entera.
    ui.window()
        .set_size(slint::LogicalSize::new(1280.0, 4000.0));
    ui.invoke_ir(SharedString::from("ayuda"));
    esperar(500).await;
    let plegada = nombres(w).await;
    let tiene = |v: &[String], t: &str| v.iter().any(|n| n == t);
    a.anotar(
        tiene(&plegada, "Acerca de ResearchCouncil")
            && tiene(&plegada, "Buscar actualizaciones")
            && tiene(&plegada, "Mostrar los créditos")
            && !tiene(&plegada, "Licencias de terceros"),
        "Ayuda abre con los créditos plegados",
        &format!("nodos: {plegada:?}"),
    );
    ui.set_creditos_abiertos(true);
    esperar(300).await;
    let abierta = nombres(w).await;
    a.anotar(
        tiene(&abierta, "Ocultar los créditos") && tiene(&abierta, "Licencias de terceros"),
        "«Mostrar los créditos» despliega las licencias",
        &format!("nodos: {abierta:?}"),
    );
    ui.invoke_ir(SharedString::from("ajustes"));
    ui.invoke_ir(SharedString::from("ayuda"));
    esperar(300).await;
    let vuelta = nombres(w).await;
    a.anotar(
        !ui.get_creditos_abiertos() && !tiene(&vuelta, "Licencias de terceros"),
        "al salir de Ayuda y volver, los créditos están plegados",
        &format!("creditos-abiertos: {}", ui.get_creditos_abiertos()),
    );

    // PART-039 (E, D61): en la vista ancha la página empieza a la altura de la lista, sin fila de cabecera encima.
    ui.window().set_size(slint::LogicalSize::new(1280.0, 800.0));
    ui.invoke_ir(SharedString::from("ronda"));
    let t_ronda = Instant::now();
    hasta(30, || i.panel_visible().is_some()).await;
    esperar(400).await;
    let (pagina_y, lista_y) = (ui.get_pagina_y(), ui.get_lista_y());
    a.anotar(
        i.panel_visible().is_some() && (pagina_y - lista_y).abs() <= 1.0,
        "la página empieza a la altura de la lista",
        &format!(
            "página en y {pagina_y}, lista en y {lista_y}, diferencia {} px",
            pagina_y - lista_y
        ),
    );

    // «Más…» y la acción del panel están en la fila de la guía; F4 y F5 llegan a «Más…» (enfocar("cabecera")).
    let id_visible = i
        .filas
        .iter()
        .find(|f| f.actual)
        .map(|f| f.id.to_string())
        .unwrap_or_default();
    // (El foco de F4 y F5 sobre «Más…» lo comprueba la prueba de la Ronda con teclas de verdad.)
    let titulo_fila = ui.get_cabecera_titulo().to_string();
    // PART-048 (E-5): si falta un nombre, lo que listó UIA y a los cuántos ms aparece; el error ya no se pierde.
    let buscado = format!("Más acciones del panel {titulo_fila}");
    let h = crate::lector::en_hilo(w, move |u| {
        let e = u.esperar_nodos(
            |v| v.iter().any(|n| n.nombre == buscado) && v.iter().any(|n| n.nombre == "Ronda"),
            t_ronda,
        )?;
        Ok((
            e.primeros.into_iter().map(|n| n.nombre).collect::<Vec<_>>(),
            e.medido,
        ))
    });
    hasta(60, || h.is_finished()).await;
    let leido_mas = if h.is_finished() {
        h.join()
            .unwrap_or_else(|_| Err("el hilo de UIA se cayó".into()))
    } else {
        Err("UIA no respondió en 60 s".into())
    };
    let error_mas = leido_mas.as_ref().err().cloned();
    let (mas, medido_mas) = leido_mas.unwrap_or_default();
    a.anotar(
        !titulo_fila.is_empty()
            && tiene(&mas, &format!("Más acciones del panel {titulo_fila}"))
            && tiene(&mas, "Ronda"),
        "«Más…» lleva el nombre del panel y está junto a «Ronda…» en la fila de la guía",
        // E-5: lo que leyó el lector y el título después de leerlo, para ver cuál de los dos cambió.
        &format!(
            "título «{titulo_fila}»; después «{}»; {} nombres; Ronda {}; {:?}; error {error_mas:?}{}",
            ui.get_cabecera_titulo(),
            mas.len(),
            tiene(&mas, "Ronda"),
            mas.iter()
                .filter(|n| n.starts_with("Más"))
                .collect::<Vec<_>>(),
            if medido_mas.is_empty() {
                String::new()
            } else {
                format!("; {medido_mas}")
            }
        ),
    );

    // El problema del panel se ve en la columna de la frase y desaparece cuando se vacía.
    let titulo = ui.get_cabecera_titulo().to_string();
    let con_problema = format!("{titulo}: no se pudo pegar");
    // El sondeo de la Ronda reescribe el problema cada 1,5 s: se reintenta hasta que una lectura lo alcance.
    let mut con = Vec::new();
    for _ in 0..8 {
        ui.set_cabecera_problema(SharedString::from("no se pudo pegar"));
        esperar(30).await;
        con = nombres(w).await;
        if tiene(&con, &con_problema) {
            break;
        }
    }
    ui.set_cabecera_problema(SharedString::new());
    esperar(100).await;
    let sin = nombres(w).await;
    a.anotar(
        !titulo.is_empty() && tiene(&con, &con_problema) && !tiene(&sin, &con_problema),
        "el problema del panel se ve en la columna de la frase y se va al vaciarse",
        &format!(
            "título «{titulo}»; con problema: {}; vacío: {}",
            tiene(&con, &con_problema),
            tiene(&sin, &con_problema)
        ),
    );

    // PART-040 (B): con el aviso del panel en cero, una y dos líneas, la página nativa queda sobre el área de la
    // interfaz (±1 px), también cuando el aviso cambia en el mismo panel.
    #[cfg(windows)]
    {
        let id = id_visible.clone();
        let escala = f64::from(ui.window().scale_factor());
        for (lineas, texto) in [
            (0, String::new()),
            (1, "no se pudo pegar".to_string()),
            (2, "x ".repeat(400)),
            (0, String::new()),
        ] {
            let mut resto = f64::MAX;
            let mut detalle = String::new();
            for _ in 0..12 {
                ui.set_cabecera_problema(SharedString::from(texto.as_str()));
                esperar(200).await;
                let (px, py, pw, ph) = (
                    f64::from(ui.get_area_x()) * escala,
                    f64::from(ui.get_area_y()) * escala,
                    f64::from(ui.get_area_ancho()) * escala,
                    f64::from(ui.get_area_alto()) * escala,
                );
                if let Some((_, (nx, ny, nw, nh))) = i.nativo_de(&id) {
                    let d = [
                        px - f64::from(nx),
                        py - f64::from(ny),
                        pw - f64::from(nw),
                        ph - f64::from(nh),
                    ]
                    .iter()
                    .fold(0.0_f64, |m, v| m.max(v.abs()));
                    detalle = format!(
                        "pagina ({px:.0},{py:.0},{pw:.0},{ph:.0}) nativa ({nx},{ny},{nw},{nh})"
                    );
                    resto = d;
                    if d <= 1.5 {
                        break;
                    }
                }
            }
            a.anotar(
                resto <= 1.5,
                &format!("la página nativa sigue al área con el aviso de {lineas} línea(s)"),
                &detalle,
            );
        }
        ui.set_cabecera_problema(SharedString::new());
    }

    // El zoom distinto de 100 % va en el estado de la fila del panel; en 100 % no.
    let estado_fila = |i: &Interfaz| {
        i.filas
            .iter()
            .find(|f| f.actual)
            .map(|f| f.estado.to_string())
            .unwrap_or_default()
    };
    // La página informa outerWidth / innerWidth: se fijan los dos y el sondeo de la Ronda (cada 1,5 s) lo lee.
    let con_ancho = async |afuera: i64, ve: &dyn Fn(&str) -> bool| {
        if let Some(p) = i.panel_de(&id_visible) {
            let js = format!(
                "window.__anchos ??= ['outerWidth', 'innerWidth'].map((k) => [k, Object.getOwnPropertyDescriptor(window, k)]); Object.defineProperty(window, 'outerWidth', {{ value: {afuera}, configurable: true }}); Object.defineProperty(window, 'innerWidth', {{ value: 100, configurable: true }}); 'ok'"
            );
            let _ = p.run_script(&js).await;
        }
        let mut estado = String::new();
        for _ in 0..50 {
            esperar(200).await;
            estado = estado_fila(i);
            if ve(&estado) {
                break;
            }
        }
        estado
    };
    let con_zoom = con_ancho(110, &|e| e.ends_with(" · Zoom 110 %")).await;
    let sin_zoom = con_ancho(100, &|e| !e.contains("Zoom")).await;
    if let Some(p) = i.panel_de(&id_visible) {
        let _ = p
            .run_script("window.__anchos.forEach(([k, d]) => Object.defineProperty(window, k, d)); delete window.__anchos; 'ok'")
            .await;
    }
    a.anotar(
        con_zoom.ends_with(" · Zoom 110 %") && !sin_zoom.contains("Zoom"),
        "el zoom distinto de 100 % se ve en el estado de la fila del panel",
        &format!("con 110: «{con_zoom}»; con 100: «{sin_zoom}»"),
    );
    Ok(())
}
