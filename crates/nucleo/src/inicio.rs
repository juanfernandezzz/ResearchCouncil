//! La pantalla de inicio (RON-023 a RON-026): quién hace qué en la ronda que se va a empezar, los movimientos entre
//! puestos, lo que impide o avisa cada página y las distribuciones con nombre. Dibujarla es de la interfaz.

use std::io;
use std::path::Path;

use chatcog::json::{self, Value};
use chatcog::specs::provider_name;

use crate::ajustes;
use crate::datos;
use crate::ronda::{self, RolesElegidos};

pub const ARCHIVO_DISTRIBUCIONES: &str = "distribuciones.json";
pub const RECOMENDADA: &str = "Recomendada";
pub const LA_QUE_USABAS: &str = "La que usabas";
pub const MAX_VERIFICADORES: usize = 3;
pub const MIN_VERIFICADORES: usize = 2;

pub const CON_SKILLS: &str = "Con skills";
pub const SIN_SKILLS: &str = "Sin skills";
pub const SKILLS_SIN_COMPROBAR: &str = "Skills sin comprobar";
pub const SIMBOLOGIA: &str = "Con skills: este proveedor permite usar skills en su página. No indica cuáles tienes instaladas.";

pub const FLUJO: &str = "Investigación completa";
pub const FLUJO_DETALLE: &str = "Siete modelos investigan, se revisan entre sí y otros integran, verifican y redactan. Para preguntas que exigen fuentes.";
pub const SIN_GUARDAR: &str = "Sin guardar";
pub const CONFIRMAR_TITULO: &str = "¿Seguro que quieres empezar con Investigación completa?";
pub const CONFIRMAR_BOTON: &str = "Sí, empezar";
pub const CONFIRMAR_VOLVER: &str = "Volver";
pub const VOLVER_A_LOS_PUESTOS: &str = "Volver a los puestos";
pub const EMPEZAR_OTRA: &str = "Empezar otra ronda";
pub const EN_ACCION: &str =
    "La app está terminando una acción de esta ronda. Espera a que termine.";
pub const RONDA_SIN_TERMINAR: &str = "Solo antes de pegar la pregunta o con el informe ya armado. Si no vas a terminarla, abandónala.";
pub const GUARDAR_TITULO: &str = "Guardar esta distribución";
pub const GUARDAR_TEXTO: &str =
    "Escribe un nombre. Guarda quién investiga y quién tiene cada puesto; no guarda la pregunta.";

/// Quienes abrieron su página sin mostrar dónde escribir.
pub fn aviso_sin_sesion(ids: &[String]) -> String {
    let (verbo, donde) = if ids.len() == 1 {
        ("no muestra", "su página")
    } else {
        ("no muestran", "sus páginas")
    };
    format!(
        "{} {verbo} dónde escribir. Entra a tu cuenta en {donde}, o cambia los puestos con «Ronda…» → «{VOLVER_A_LOS_PUESTOS}».",
        en_lista(ids)
    )
}

pub const YA_SON_SIETE: &str = "Ya hay siete investigadores: elige en lugar de quién.";
pub const YA_SON_TRES: &str = "Ya hay tres verificadores: elige en lugar de quién.";

/// Los lugares de la pantalla, en su orden.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Grupo {
    Investigan,
    Integra,
    Verifican,
    Redacta,
    Fuera,
}

pub const GRUPOS: [Grupo; 5] = [
    Grupo::Investigan,
    Grupo::Integra,
    Grupo::Verifican,
    Grupo::Redacta,
    Grupo::Fuera,
];

impl Grupo {
    /// Cómo lo nombra la ventana.
    pub fn clave(self) -> &'static str {
        match self {
            Grupo::Investigan => "investigan",
            Grupo::Integra => "integra",
            Grupo::Verifican => "verifican",
            Grupo::Redacta => "redacta",
            Grupo::Fuera => "fuera",
        }
    }

    pub fn titulo(self, cuantos: usize) -> String {
        let t = match self {
            Grupo::Investigan => "Investigan",
            Grupo::Integra => return "Integra".into(),
            Grupo::Verifican => "Verifican",
            Grupo::Redacta => return "Redacta".into(),
            Grupo::Fuera => "No participan",
        };
        format!("{t} ({cuantos})")
    }

    pub fn ayuda(self) -> &'static str {
        match self {
            Grupo::Investigan => {
                "De dos a siete. Responden la pregunta y después se revisan entre sí a ciegas."
            }
            Grupo::Integra => "Lee los hallazgos y escribe la integración.",
            Grupo::Verifican => "Dos o tres. Revisan las fuentes por separado.",
            Grupo::Redacta => "Escribe la respuesta final. Puede ser quien integra.",
            Grupo::Fuera => "Su página no se abre en esta ronda.",
        }
    }

    /// «Kimi integra.»
    pub fn hace(self) -> &'static str {
        match self {
            Grupo::Investigan => "investiga",
            Grupo::Integra => "integra",
            Grupo::Verifican => "verifica",
            Grupo::Redacta => "redacta",
            Grupo::Fuera => "no participa",
        }
    }

    /// El renglón de «Mover a…».
    fn destino(self) -> &'static str {
        match self {
            Grupo::Investigan => "Investigar",
            Grupo::Integra => "Integrar",
            Grupo::Verifican => "Verificar",
            Grupo::Redacta => "Redactar",
            Grupo::Fuera => "No participar",
        }
    }
}

/// Un cambio pedido con el ratón o con el menú.
#[derive(Debug, Clone, PartialEq)]
pub enum Movimiento {
    A(Grupo),
    /// En lugar de otro, que toma el lugar que se deja.
    PorOtro(String),
    /// Quien integra redacta también, o deja de hacerlo.
    TambienRedacta(bool),
}

/// Quién hace qué. Un puesto vacío es «»; quien no está en ninguno no participa.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Reparto {
    pub investigan: Vec<String>,
    pub integra: String,
    pub verifican: Vec<String>,
    pub redacta: String,
}

/// Por qué la página de ese proveedor no sirve para ese puesto, según las specs. RON-022 usa la misma regla.
pub fn impedimento(specs: &str, id: &str, grupo: Grupo) -> Option<String> {
    let n = provider_name(id);
    if matches!(grupo, Grupo::Investigan | Grupo::Fuera) {
        return None;
    }
    if let Some(tope) = chatcog::specs::max_message_chars(specs, id) {
        return Some(format!(
            "{n} no puede tener un puesto: su página admite {} caracteres por mensaje.",
            crate::puerta::con_miles(tope)
        ));
    }
    let que = match grupo {
        Grupo::Integra => "integrar",
        Grupo::Redacta => "redactar",
        _ => return None,
    };
    if chatcog::specs::attachments(specs, id, false).0 == Some(0) {
        return Some(format!(
            "{n} no puede {que}: la app no le manda archivos, y el material va en uno."
        ));
    }
    (grupo == Grupo::Redacta && chatcog::specs::max_file_bytes(specs, id).is_some())
        .then(|| format!("{n} no puede redactar aquí: el material no cabe en su archivo."))
}

pub fn texto_de_skills(skills: Option<bool>) -> &'static str {
    match skills {
        Some(true) => CON_SKILLS,
        Some(false) => SIN_SKILLS,
        None => SKILLS_SIN_COMPROBAR,
    }
}

fn en_lista(ids: &[String]) -> String {
    let nombres: Vec<String> = ids.iter().map(|id| provider_name(id)).collect();
    ronda::lista_con_y(&nombres)
}

impl Reparto {
    pub fn de(investigadores: &[String], roles: &RolesElegidos) -> Self {
        Reparto {
            investigan: investigadores.to_vec(),
            integra: roles.integrador.clone(),
            verifican: roles
                .verificadores()
                .into_iter()
                .map(String::from)
                .collect(),
            redacta: roles.redactor.clone(),
        }
    }

    /// RON-002: la que existe siempre.
    pub fn recomendado(conocidos: &[&str]) -> Self {
        let roles = ronda::leer_roles(None, conocidos);
        Self::de(
            &ronda::investigadores_por_defecto(conocidos, &roles),
            &roles,
        )
    }

    /// Los mismos lugares, sin mirar el orden dentro de cada uno.
    pub fn igual_que(&self, otro: &Reparto) -> bool {
        let ordenado = |r: &Reparto| {
            let mut r = r.clone();
            r.investigan.sort();
            r.verifican.sort();
            r
        };
        ordenado(self) == ordenado(otro)
    }

    pub fn roles(&self) -> RolesElegidos {
        let v = |n: usize| self.verifican.get(n).map_or("", String::as_str);
        RolesElegidos::new(&self.integra, v(0), v(1), &self.redacta).con_verificador3(v(2))
    }

    /// Quienes están en ese lugar; en `Fuera`, los de `conocidos` que no tienen ninguno.
    pub fn en(&self, grupo: Grupo, conocidos: &[&str]) -> Vec<String> {
        let uno = |id: &String| (!id.is_empty()).then(|| id.clone()).into_iter().collect();
        match grupo {
            Grupo::Investigan => self.investigan.clone(),
            Grupo::Integra => uno(&self.integra),
            Grupo::Verifican => self.verifican.clone(),
            Grupo::Redacta => uno(&self.redacta),
            Grupo::Fuera => conocidos
                .iter()
                .filter(|id| self.lugares(id) == [Grupo::Fuera])
                .map(|id| id.to_string())
                .collect(),
        }
    }

    /// Los lugares de ese proveedor: uno, o dos si integra y redacta.
    pub fn lugares(&self, id: &str) -> Vec<Grupo> {
        let mut v = Vec::new();
        if self.investigan.iter().any(|x| x == id) {
            v.push(Grupo::Investigan);
        }
        if self.integra == id {
            v.push(Grupo::Integra);
        }
        if self.verifican.iter().any(|x| x == id) {
            v.push(Grupo::Verifican);
        }
        if self.redacta == id {
            v.push(Grupo::Redacta);
        }
        if v.is_empty() {
            v.push(Grupo::Fuera);
        }
        v
    }

    fn sacar(&mut self, id: &str) {
        self.investigan.retain(|x| x != id);
        self.verifican.retain(|x| x != id);
        for puesto in [&mut self.integra, &mut self.redacta] {
            if puesto == id {
                puesto.clear();
            }
        }
    }

    /// Los dos cambian de lugar, también si uno no participa.
    fn intercambiar(&mut self, a: &str, b: &str) {
        for x in self
            .investigan
            .iter_mut()
            .chain(&mut self.verifican)
            .chain([&mut self.integra, &mut self.redacta])
        {
            if x == a {
                *x = b.into();
            } else if x == b {
                *x = a.into();
            }
        }
    }

    /// RON-024: el reparto con ese movimiento, o por qué no se puede. Si uno de los dos lados no puede tomar el lugar que
    /// le toca, no se mueve nadie.
    pub fn mover(&self, specs: &str, id: &str, que: &Movimiento) -> Result<Reparto, String> {
        let mut r = self.clone();
        match que {
            Movimiento::PorOtro(otro) => r.intercambiar(id, otro),
            Movimiento::TambienRedacta(si) => {
                r.redacta = if *si {
                    r.integra.clone()
                } else {
                    String::new()
                }
            }
            Movimiento::A(g) if self.lugares(id).contains(g) => {}
            Movimiento::A(Grupo::Fuera) => r.sacar(id),
            Movimiento::A(Grupo::Investigan) => {
                r.sacar(id);
                r.investigan.push(id.into());
            }
            Movimiento::A(Grupo::Verifican) => {
                r.sacar(id);
                r.verifican.push(id.into());
            }
            Movimiento::A(Grupo::Integra) if !self.integra.is_empty() => {
                r.intercambiar(id, &self.integra)
            }
            // Quien integra y redacta sigue integrando.
            Movimiento::A(Grupo::Redacta)
                if !self.redacta.is_empty() && self.redacta != self.integra =>
            {
                r.intercambiar(id, &self.redacta)
            }
            Movimiento::A(Grupo::Integra) => {
                r.sacar(id);
                r.integra = id.into();
            }
            Movimiento::A(Grupo::Redacta) => {
                r.sacar(id);
                r.redacta = id.into();
            }
        }
        if r.investigan.len() > ronda::MAX_INVESTIGADORES {
            return Err(YA_SON_SIETE.into());
        }
        if r.verifican.len() > MAX_VERIFICADORES {
            return Err(YA_SON_TRES.into());
        }
        if r.investigan.len() < ronda::MIN_INVESTIGADORES
            && r.investigan.len() < self.investigan.len()
        {
            return Err(ronda::RETIRO_QUEDAN_DOS.into());
        }
        for g in GRUPOS {
            for quien in r.en(g, &[]) {
                if !self.lugares(&quien).contains(&g)
                    && let Some(e) = impedimento(specs, &quien, g)
                {
                    return Err(e);
                }
            }
        }
        Ok(r)
    }

    /// Soltar a `id` en un lugar: si está lleno, por quien quedó debajo; si no, se suma. En un puesto único es siempre
    /// un intercambio. None: no cambia nada, o el lugar está lleno y no quedó sobre nadie.
    pub fn al_soltar(&self, id: &str, g: Grupo, sobre: &str) -> Option<Movimiento> {
        let lleno = match g {
            Grupo::Investigan => self.investigan.len() >= ronda::MAX_INVESTIGADORES,
            Grupo::Verifican => self.verifican.len() >= MAX_VERIFICADORES,
            _ => false,
        };
        if self.lugares(id).contains(&g) || sobre == id {
            None
        } else if lleno && !sobre.is_empty() {
            Some(Movimiento::PorOtro(sobre.into()))
        } else {
            Some(Movimiento::A(g))
        }
    }

    /// Por qué no se puede empezar todavía.
    pub fn falta(&self) -> Option<&'static str> {
        if self.investigan.len() < ronda::MIN_INVESTIGADORES {
            Some(ronda::ERROR_POCOS_INVESTIGADORES)
        } else if self.integra.is_empty() {
            Some("Falta quien integra.")
        } else if self.verifican.len() < MIN_VERIFICADORES {
            Some("Faltan verificadores: son dos o tres.")
        } else if self.redacta.is_empty() {
            Some("Falta quien redacta.")
        } else {
            None
        }
    }

    /// Los renglones de «Mover a…»: el texto, por qué no se puede si es el caso, y el movimiento.
    pub fn destinos(&self, specs: &str, id: &str) -> Vec<(String, Option<String>, Movimiento)> {
        let mut v = Vec::new();
        let lugares = self.lugares(id);
        for g in GRUPOS.into_iter().filter(|g| !lugares.contains(g)) {
            let lleno: &[String] = match g {
                Grupo::Investigan if self.investigan.len() >= ronda::MAX_INVESTIGADORES => {
                    &self.investigan
                }
                Grupo::Verifican if self.verifican.len() >= MAX_VERIFICADORES => &self.verifican,
                _ => &[],
            };
            if lleno.is_empty() {
                v.push((g.destino().to_string(), Movimiento::A(g)));
            }
            v.extend(lleno.iter().map(|otro| {
                (
                    format!("{} en lugar de {}", g.destino(), provider_name(otro)),
                    Movimiento::PorOtro(otro.clone()),
                )
            }));
        }
        if lugares.contains(&Grupo::Integra) {
            let tambien = lugares.contains(&Grupo::Redacta);
            v.push((
                if tambien {
                    "Dejar de redactar"
                } else {
                    "También redacta"
                }
                .into(),
                Movimiento::TambienRedacta(!tambien),
            ));
        }
        v.into_iter()
            .map(|(t, m)| (t, self.mover(specs, id, &m).err(), m))
            .collect()
    }

    /// Lo que cambió, para decirlo: «GLM integra. Kimi redacta.»
    pub fn dicho(&self, despues: &Reparto, conocidos: &[&str]) -> String {
        conocidos
            .iter()
            .filter(|id| self.lugares(id) != despues.lugares(id))
            .map(|id| {
                let hace: Vec<String> = despues
                    .lugares(id)
                    .into_iter()
                    .map(|g| g.hace().to_string())
                    .collect();
                format!("{} {}.", provider_name(id), ronda::lista_con_y(&hace))
            })
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// Cuántos mensajes tiene la ronda si nadie se retira: dos por investigador y uno por cada puesto.
    pub fn mensajes(&self) -> usize {
        2 * self.investigan.len() + self.verifican.len() + 2
    }

    /// Lo que conviene saber antes de empezar. Un reparto guardado antes de estas reglas puede traer un puesto que hoy
    /// no se podría dar: se respeta y se avisa.
    pub fn avisos(&self, specs: &str) -> Vec<String> {
        let mut v = Vec::new();
        for g in GRUPOS {
            v.extend(
                self.en(g, &[])
                    .iter()
                    .filter_map(|id| impedimento(specs, id, g)),
            );
        }
        let de = |f: &dyn Fn(&String) -> bool| -> Vec<String> {
            self.investigan.iter().filter(|id| f(id)).cloned().collect()
        };
        let sin = de(&|id| datos::skills(specs, id) == Some(false));
        if !sin.is_empty() {
            let verbo = if sin.len() == 1 {
                "investigará"
            } else {
                "investigarán"
            };
            v.push(format!(
                "Sin skills: {} {verbo} sin tu skill research-protocol.",
                en_lista(&sin)
            ));
        }
        let mut en_puestos: Vec<String> = Vec::new();
        for id in [Grupo::Integra, Grupo::Verifican, Grupo::Redacta]
            .into_iter()
            .flat_map(|g| self.en(g, &[]))
        {
            if datos::skills(specs, &id) == Some(false) && !en_puestos.contains(&id) {
                en_puestos.push(id);
            }
        }
        if !en_puestos.is_empty() {
            v.push(format!(
                "Sin skills en los demás puestos: {}.",
                en_lista(&en_puestos)
            ));
        }
        for id in de(&|id| chatcog::specs::max_file_bytes(specs, id).is_some()) {
            let kb = chatcog::specs::max_file_bytes(specs, &id).unwrap_or(0) / 1000;
            v.push(format!(
                "{} lee archivos de hasta {kb} KB: las respuestas que debe revisar pueden no caber.",
                provider_name(&id)
            ));
        }
        v
    }

    /// El texto de la ventana de confirmación. `sesiones` dice, por proveedor, si está iniciada; None, sin comprobar.
    pub fn resumen(&self, specs: &str, sesiones: &dyn Fn(&str) -> Option<bool>) -> String {
        let mut todos: Vec<String> = Vec::new();
        for id in GRUPOS.into_iter().flat_map(|g| self.en(g, &[])) {
            if !todos.contains(&id) {
                todos.push(id);
            }
        }
        let con = |estado: Option<bool>| -> Vec<String> {
            todos
                .iter()
                .filter(|id| sesiones(id) == estado)
                .cloned()
                .collect()
        };
        let mut v = vec![format!(
            "Investigan ({}): {}.",
            self.investigan.len(),
            en_lista(&self.investigan)
        )];
        if self.integra == self.redacta {
            v.push(format!(
                "Integra y redacta: {}.",
                provider_name(&self.integra)
            ));
        } else {
            v.push(format!("Integra: {}.", provider_name(&self.integra)));
        }
        v.push(format!(
            "Verifican ({}): {}.",
            self.verifican.len(),
            en_lista(&self.verifican)
        ));
        if self.integra != self.redacta {
            v.push(format!("Redacta: {}.", provider_name(&self.redacta)));
        }
        v.push(format!(
            "Mensajes en total: {}, si nadie se retira.",
            self.mensajes()
        ));
        let (si, no, sin) = (con(Some(true)), con(Some(false)), con(None));
        let s = if si.len() == 1 { "" } else { "s" };
        let mut partes = vec![format!("{} iniciada{s}", si.len())];
        if !no.is_empty() {
            partes.push(format!("sin iniciar: {}", en_lista(&no)));
        }
        if !sin.is_empty() {
            partes.push(format!("{} sin comprobar", sin.len()));
        }
        v.push(format!("Sesiones: {}.", partes.join("; ")));
        let avisos = self.avisos(specs);
        if !avisos.is_empty() {
            v.push(String::new());
            v.extend(avisos);
        }
        v.push(String::new());
        v.push("Los puestos quedan fijos en esta ronda. Todavía no se envía nada.".into());
        v.join("\n")
    }
}

// ---------------------------------------------------------------- distribuciones (RON-025)

/// Una distribución guardada; `faltan`, los que nombra y ya no están: su puesto queda vacío.
#[derive(Debug, Clone, PartialEq)]
pub struct Distribucion {
    pub nombre: String,
    pub reparto: Reparto,
    pub faltan: Vec<String>,
}

const CLAVE: &str = "distribuciones";

fn campo<'a>(v: &'a Value, clave: &str) -> Option<&'a Value> {
    match v {
        Value::Object(o) => o
            .iter()
            .find(|(k, _)| k.as_str() == Some(clave))
            .map(|(_, v)| v),
        _ => None,
    }
}

fn cadena(v: Option<&Value>) -> String {
    match v {
        Some(Value::Text(t)) => t.as_str().unwrap_or("").to_string(),
        _ => String::new(),
    }
}

/// Lo que hay en el archivo, tal cual. Uno ilegible es un error: escribir encima perdería lo guardado.
fn leer_crudas(carpeta: &Path) -> io::Result<Vec<Value>> {
    let Some(contenido) = ajustes::leer_si_existe(&carpeta.join(ARCHIVO_DISTRIBUCIONES))? else {
        return Ok(Vec::new());
    };
    match json::parse(&contenido)
        .as_ref()
        .and_then(|v| campo(v, CLAVE))
    {
        Some(Value::List(l)) => Ok(l.clone()),
        _ => Err(io::Error::other(format!(
            "{ARCHIVO_DISTRIBUCIONES} no se puede leer"
        ))),
    }
}

/// Las guardadas de Investigación completa, en su orden. Las de otro flujo quedan en el archivo y no se muestran.
pub fn leer_distribuciones(carpeta: &Path, conocidos: &[&str]) -> io::Result<Vec<Distribucion>> {
    Ok(leer_crudas(carpeta)?
        .iter()
        .filter(|v| cadena(campo(v, "flujo")) == ronda::INVESTIGACION_COMPLETA)
        .map(|v| {
            let lista = |clave: &str| -> Vec<String> {
                match campo(v, clave) {
                    Some(Value::List(l)) => l.iter().map(|x| cadena(Some(x))).collect(),
                    _ => Vec::new(),
                }
            };
            let mut reparto = Reparto {
                investigan: lista("investigadores"),
                integra: cadena(campo(v, "integrador")),
                verifican: lista("verificadores"),
                redacta: cadena(campo(v, "redactor")),
            };
            let mut faltan: Vec<String> = Vec::new();
            for id in GRUPOS.into_iter().flat_map(|g| reparto.en(g, &[])) {
                if !conocidos.contains(&id.as_str()) && !faltan.contains(&id) {
                    faltan.push(id);
                }
            }
            for id in &faltan {
                reparto.sacar(id);
            }
            Distribucion {
                nombre: cadena(campo(v, "nombre")),
                reparto,
                faltan,
            }
        })
        .collect())
}

fn escribir(carpeta: &Path, v: Vec<Value>) -> io::Result<()> {
    let mut b = Vec::new();
    json::write(&Value::Object(vec![(CLAVE.into(), Value::List(v))]), &mut b);
    ajustes::reemplazar(&carpeta.join(ARCHIVO_DISTRIBUCIONES), |f| {
        io::Write::write_all(f, &b)
    })
}

/// Guarda o reemplaza la de ese nombre. Devuelve el nombre como quedó.
pub fn guardar_distribucion(
    carpeta: &Path,
    nombre: &str,
    reparto: &Reparto,
) -> Result<String, String> {
    let nombre = nombre.split_whitespace().collect::<Vec<_>>().join(" ");
    if nombre.is_empty() {
        return Err("Escribe un nombre para la distribución.".into());
    }
    if nombre.chars().count() > 40 {
        return Err("El nombre puede tener hasta 40 caracteres.".into());
    }
    if mismo_nombre(&nombre, RECOMENDADA) {
        return Err(
            "«Recomendada» existe siempre y no se puede cambiar. Elige otro nombre.".into(),
        );
    }
    let texto = |s: &str| Value::Text(s.into());
    let lista = |v: &[String]| Value::List(v.iter().map(|x| texto(x)).collect());
    let nueva = Value::Object(vec![
        ("nombre".into(), texto(&nombre)),
        ("flujo".into(), texto(ronda::INVESTIGACION_COMPLETA)),
        ("investigadores".into(), lista(&reparto.investigan)),
        ("integrador".into(), texto(&reparto.integra)),
        ("verificadores".into(), lista(&reparto.verifican)),
        ("redactor".into(), texto(&reparto.redacta)),
    ]);
    let mut v = leer_crudas(carpeta).map_err(no_se_guardo)?;
    match v.iter_mut().find(|x| es_de_nombre(x, &nombre)) {
        Some(vieja) => *vieja = nueva,
        None => v.push(nueva),
    }
    escribir(carpeta, v).map_err(no_se_guardo)?;
    Ok(nombre)
}

/// Sin mirar mayúsculas ni espacios de más.
pub fn mismo_nombre(a: &str, b: &str) -> bool {
    let limpio = |s: &str| {
        s.split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .to_lowercase()
    };
    limpio(a) == limpio(b)
}

fn es_de_nombre(v: &Value, nombre: &str) -> bool {
    mismo_nombre(&cadena(campo(v, "nombre")), nombre)
        && cadena(campo(v, "flujo")) == ronda::INVESTIGACION_COMPLETA
}

fn no_se_guardo(e: io::Error) -> String {
    format!("No se pudo guardar la distribución: {e}.")
}

pub fn borrar_distribucion(carpeta: &Path, nombre: &str) -> Result<(), String> {
    let mut v = leer_crudas(carpeta).map_err(no_se_guardo)?;
    v.retain(|x| !es_de_nombre(x, nombre));
    escribir(carpeta, v).map_err(no_se_guardo)
}

/// La primera vez, lo elegido en Ajustes hasta la 0.3.5 queda como «La que usabas», si no era la recomendada.
pub fn conservar_la_de_antes(
    carpeta: &Path,
    usada: &Reparto,
    conocidos: &[&str],
) -> Result<(), String> {
    if carpeta.join(ARCHIVO_DISTRIBUCIONES).exists() {
        return Ok(());
    }
    if *usada == Reparto::recomendado(conocidos) {
        return escribir(carpeta, Vec::new()).map_err(no_se_guardo);
    }
    guardar_distribucion(carpeta, LA_QUE_USABAS, usada).map(|_| ())
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use std::path::PathBuf;

    fn conocidos() -> Vec<String> {
        datos::ids_de_la_ronda(&datos::SPECS_JSON)
    }

    fn recomendado() -> Reparto {
        let c = conocidos();
        Reparto::recomendado(&c.iter().map(String::as_str).collect::<Vec<_>>())
    }

    /// «Integra | verifican | redacta» y cuántos investigan.
    fn puestos(r: &Reparto) -> String {
        format!(
            "{}|{}|{}|{}",
            r.integra,
            r.verifican.join(","),
            r.redacta,
            r.investigan.len()
        )
    }

    fn mover(r: &Reparto, id: &str, que: Movimiento) -> Result<Reparto, String> {
        r.mover(&datos::SPECS_JSON, id, &que)
    }

    use Grupo::*;
    use Movimiento::*;

    // Cada fila de la tabla de movimientos del diseño que vale en Investigación completa.
    #[test]
    fn cada_movimiento_de_la_tabla() {
        let r = recomendado();
        assert_eq!(puestos(&r), "kimi|qwen,deepseek,perplexity|glm|7");
        assert_eq!(r.falta(), None);

        // A un puesto único ocupado: intercambio en un solo paso, y siguen siendo siete.
        let x = mover(&r, "claude", A(Integra)).unwrap();
        assert_eq!(puestos(&x), "claude|qwen,deepseek,perplexity|glm|7");
        // El que sale toma el lugar exacto que dejó el que entró.
        assert_eq!(x.investigan[2], "kimi");
        let x = mover(&r, "glm", A(Integra)).unwrap();
        assert_eq!(puestos(&x), "glm|qwen,deepseek,perplexity|kimi|7");
        let x = mover(&r, "qwen", A(Redacta)).unwrap();
        assert_eq!(puestos(&x), "kimi|glm,deepseek,perplexity|qwen|7");

        // Cruzar un investigador y un verificador, por cualquiera de los dos lados.
        let x = mover(&r, "grok", PorOtro("qwen".into())).unwrap();
        assert_eq!(x, mover(&r, "qwen", PorOtro("grok".into())).unwrap());
        assert_eq!(puestos(&x), "kimi|grok,deepseek,perplexity|glm|7");
        assert!(x.investigan.contains(&"qwen".to_string()));

        // Quitar investigadores, hasta que quedan dos.
        let mut x = r.clone();
        for id in ["chatgpt", "gemini", "claude", "grok", "mistral"] {
            x = mover(&x, id, A(Fuera)).unwrap();
        }
        assert_eq!(x.investigan, ["muse", "consensus"]);
        assert_eq!(
            mover(&x, "muse", A(Fuera)),
            Err(ronda::RETIRO_QUEDAN_DOS.into())
        );
        assert_eq!(
            mover(&x, "muse", PorOtro("grok".into()))
                .unwrap()
                .investigan,
            ["grok", "consensus"]
        );

        // El tercer verificador se quita; sin el segundo no se puede empezar.
        let x = mover(&r, "perplexity", A(Fuera)).unwrap();
        assert_eq!(puestos(&x), "kimi|qwen,deepseek|glm|7");
        assert_eq!(x.falta(), None);
        assert_eq!(x.roles().verificador3, "");
        // Volver a ponerlo da la misma distribución.
        assert!(mover(&x, "perplexity", A(Verifican)).unwrap().igual_que(&r));
        assert!(!x.igual_que(&r));
        let x = mover(&x, "qwen", A(Fuera)).unwrap();
        assert_eq!(x.falta(), Some("Faltan verificadores: son dos o tres."));

        // Quien integra también redacta: el redactor anterior no participa. Y al revés, el puesto queda vacío.
        let x = mover(&r, "kimi", TambienRedacta(true)).unwrap();
        assert_eq!(puestos(&x), "kimi|qwen,deepseek,perplexity|kimi|7");
        assert_eq!(x.lugares("glm"), [Fuera]);
        assert_eq!(x.lugares("kimi"), [Integra, Redacta]);
        // Con los dos puestos en uno, tomar la redacción no le quita la integración.
        let y = mover(&x, "glm", A(Redacta)).unwrap();
        assert_eq!(y, r);
        // Cambiarlo por otro le pasa los dos.
        let y = mover(&x, "claude", A(Integra)).unwrap();
        assert_eq!(puestos(&y), "claude|qwen,deepseek,perplexity|claude|7");
        let y = mover(&x, "kimi", TambienRedacta(false)).unwrap();
        assert_eq!(y.falta(), Some("Falta quien redacta."));

        // Sacar a alguien de un puesto obligatorio lo deja vacío, y «Empezar» dice qué falta.
        let x = mover(&r, "kimi", A(Fuera)).unwrap();
        assert_eq!(x.falta(), Some("Falta quien integra."));
        // Desde «No participan» entra al puesto vacío, y uno que ya participa deja el suyo.
        assert_eq!(mover(&x, "kimi", A(Integra)).unwrap(), r);
        assert_eq!(
            puestos(&mover(&x, "claude", A(Integra)).unwrap()),
            "claude|qwen,deepseek,perplexity|glm|6"
        );

        // Nunca más de siete ni de tres: hay que decir en lugar de quién.
        assert_eq!(mover(&r, "glm", A(Investigan)), Err(YA_SON_SIETE.into()));
        assert_eq!(mover(&r, "grok", A(Verifican)), Err(YA_SON_TRES.into()));
        // A su propio lugar no cambia nada.
        assert_eq!(mover(&r, "grok", A(Investigan)).unwrap(), r);
    }

    #[test]
    fn los_limites_de_cada_pagina_impiden_y_no_se_mueve_nadie() {
        let r = recomendado();
        for m in [A(Integra), A(Redacta), PorOtro("qwen".into())] {
            let e = mover(&r, "consensus", m).unwrap_err();
            assert_eq!(
                e,
                "Consensus no puede tener un puesto: su página admite 10.000 caracteres por mensaje."
            );
        }
        // El intercambio revisa los dos lados: el que falla puede ser el que sale.
        assert!(
            mover(&r, "perplexity", PorOtro("consensus".into()))
                .unwrap_err()
                .starts_with("Consensus no puede")
        );
        assert_eq!(
            mover(&r, "deepseek", A(Redacta)),
            Err("DeepSeek no puede redactar aquí: el material no cabe en su archivo.".into())
        );
        assert_eq!(
            mover(&r, "perplexity", A(Integra)),
            Err("Perplexity no puede integrar: la app no le manda archivos, y el material va en uno.".into())
        );
        // DeepSeek integra, y no puede además redactar.
        let x = mover(&r, "deepseek", A(Integra)).unwrap();
        assert!(mover(&x, "deepseek", TambienRedacta(true)).is_err());
        // Pasar los dos puestos a quien solo puede con uno tampoco.
        let x = mover(&r, "kimi", TambienRedacta(true)).unwrap();
        assert!(mover(&x, "deepseek", A(Integra)).is_err());
    }

    #[test]
    fn mover_a_ofrece_cada_destino_con_su_motivo() {
        let r = recomendado();
        let de = |r: &Reparto, id: &str| -> Vec<String> {
            r.destinos(&datos::SPECS_JSON, id)
                .into_iter()
                .map(|(t, no, _)| if no.is_some() { format!("{t} (no)") } else { t })
                .collect()
        };
        assert_eq!(
            de(&r, "deepseek"),
            [
                "Investigar en lugar de ChatGPT",
                "Investigar en lugar de Gemini",
                "Investigar en lugar de Claude",
                "Investigar en lugar de Grok",
                "Investigar en lugar de Mistral",
                "Investigar en lugar de Muse",
                "Investigar en lugar de Consensus (no)",
                "Integrar",
                "Redactar (no)",
                "No participar",
            ]
        );
        assert_eq!(
            de(&r, "claude"),
            [
                "Integrar",
                "Verificar en lugar de Qwen",
                "Verificar en lugar de DeepSeek",
                "Verificar en lugar de Perplexity",
                "Redactar",
                "No participar",
            ]
        );
        assert_eq!(de(&r, "kimi").last().unwrap(), "También redacta");
        let seis = mover(&r, "grok", A(Fuera)).unwrap();
        assert_eq!(de(&seis, "grok")[0], "Investigar");
        // Todo lo que se ofrece sin motivo se puede hacer.
        for id in conocidos() {
            for (t, no, m) in r.destinos(&datos::SPECS_JSON, &id) {
                assert_eq!(mover(&r, &id, m).err(), no, "{id}: {t}");
            }
        }
    }

    #[test]
    fn soltar_en_un_lugar_lleno_intercambia_y_con_cupo_suma() {
        let r = recomendado();
        assert_eq!(
            r.al_soltar("grok", Verifican, "qwen"),
            Some(PorOtro("qwen".into()))
        );
        assert_eq!(r.al_soltar("grok", Verifican, ""), Some(A(Verifican)));
        assert_eq!(r.al_soltar("grok", Integra, "kimi"), Some(A(Integra)));
        assert_eq!(r.al_soltar("grok", Investigan, "muse"), None);
        let seis = mover(&r, "grok", A(Fuera)).unwrap();
        assert_eq!(
            seis.al_soltar("grok", Investigan, "muse"),
            Some(A(Investigan))
        );
        assert_eq!(seis.al_soltar("muse", Fuera, "grok"), Some(A(Fuera)));
    }

    #[test]
    fn el_resumen_dice_quien_hace_que_los_mensajes_y_los_avisos() {
        let r = recomendado();
        let sesiones = |id: &str| match id {
            "muse" => Some(false),
            "claude" | "grok" => Some(true),
            _ => None,
        };
        assert_eq!(r.mensajes(), 19);
        assert_eq!(
            r.resumen(&datos::SPECS_JSON, &sesiones),
            "Investigan (7): ChatGPT, Gemini, Claude, Grok, Mistral, Muse y Consensus.\n\
             Integra: Kimi.\n\
             Verifican (3): Qwen, DeepSeek y Perplexity.\n\
             Redacta: GLM.\n\
             Mensajes en total: 19, si nadie se retira.\n\
             Sesiones: 2 iniciadas; sin iniciar: Muse; 9 sin comprobar.\n\
             \n\
             Sin skills: Consensus investigará sin tu skill research-protocol.\n\
             Sin skills en los demás puestos: Qwen, DeepSeek, Perplexity y GLM.\n\
             \n\
             Los puestos quedan fijos en esta ronda. Todavía no se envía nada."
        );
        let x = mover(&r, "deepseek", PorOtro("grok".into())).unwrap();
        assert_eq!(
            x.avisos(&datos::SPECS_JSON),
            [
                "Sin skills: DeepSeek y Consensus investigarán sin tu skill research-protocol.",
                "Sin skills en los demás puestos: Qwen, Perplexity y GLM.",
                "DeepSeek lee archivos de hasta 90 KB: las respuestas que debe revisar pueden no caber.",
            ]
        );
        // Lo guardado antes de estas reglas se respeta, y se avisa.
        let viejo = Reparto {
            redacta: "deepseek".into(),
            ..mover(&r, "deepseek", A(Integra)).unwrap()
        };
        assert_eq!(viejo.falta(), None);
        assert!(viejo.avisos(&datos::SPECS_JSON)[0].starts_with("DeepSeek no puede redactar"));
        assert!(
            viejo
                .resumen(&datos::SPECS_JSON, &sesiones)
                .contains("Integra y redacta: DeepSeek.")
        );
        let c = conocidos();
        let c: Vec<&str> = c.iter().map(String::as_str).collect();
        let con_dos = mover(&r, "kimi", TambienRedacta(true)).unwrap();
        assert_eq!(
            r.dicho(&con_dos, &c),
            "GLM no participa. Kimi integra y redacta."
        );
    }

    #[test]
    fn las_skills_salen_de_los_datos() {
        let c = conocidos();
        let sin: Vec<&String> = c
            .iter()
            .filter(|id| datos::skills(&datos::SPECS_JSON, id) == Some(false))
            .collect();
        assert_eq!(sin, ["glm", "qwen", "deepseek", "perplexity", "consensus"]);
        assert_eq!(datos::skills(&datos::SPECS_JSON, "claude"), Some(true));
        assert_eq!(
            texto_de_skills(datos::skills(&datos::SPECS_JSON, "nuevo")),
            SKILLS_SIN_COMPROBAR
        );
    }

    #[test]
    fn el_aviso_de_sesion_nombra_a_quienes_faltan() {
        assert!(aviso_sin_sesion(&["muse".into()]).starts_with("Muse no muestra dónde escribir."));
        assert!(
            aviso_sin_sesion(&["muse".into(), "grok".into()])
                .starts_with("Muse y Grok no muestran dónde escribir.")
        );
    }

    fn carpeta(nombre: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("cc-inicio-{nombre}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn las_distribuciones_se_guardan_se_reemplazan_y_se_borran() {
        let d = carpeta("distribuciones");
        let c = conocidos();
        let c: Vec<&str> = c.iter().map(String::as_str).collect();
        let r = recomendado();
        let nombres = || -> Vec<String> {
            let v = leer_distribuciones(&d, &c).unwrap();
            v.into_iter().map(|x| x.nombre).collect()
        };
        assert!(nombres().is_empty());
        let sin_tercero = mover(&r, "perplexity", A(Fuera)).unwrap();
        assert_eq!(
            guardar_distribucion(&d, "  Con   dos ", &sin_tercero).as_deref(),
            Ok("Con dos")
        );
        guardar_distribucion(&d, "Otra", &r).unwrap();
        // El mismo nombre reemplaza, sin importar las mayúsculas, y conserva su lugar.
        guardar_distribucion(&d, "con dos", &sin_tercero).unwrap();
        assert_eq!(nombres(), ["con dos", "Otra"]);
        assert_eq!(leer_distribuciones(&d, &c).unwrap()[0].reparto, sin_tercero);
        for (nombre, error) in [
            (" ", "Escribe un nombre"),
            ("recomendada", "«Recomendada» existe siempre"),
            (&"x".repeat(41), "El nombre puede tener"),
        ] {
            let e = guardar_distribucion(&d, nombre, &r).unwrap_err();
            assert!(e.starts_with(error), "{e}");
        }
        borrar_distribucion(&d, "Otra").unwrap();
        assert_eq!(nombres(), ["con dos"]);

        // Un proveedor que ya no está deja su puesto vacío y se dice cuál era.
        let sin_kimi: Vec<&str> = c.iter().copied().filter(|x| *x != "kimi").collect();
        let v = leer_distribuciones(&d, &sin_kimi).unwrap();
        assert_eq!(v[0].faltan, ["kimi"]);
        assert_eq!(v[0].reparto.falta(), Some("Falta quien integra."));

        // Lo de otro flujo no se muestra y no se pierde al guardar.
        let archivo = d.join(ARCHIVO_DISTRIBUCIONES);
        std::fs::write(
            &archivo,
            r#"{"distribuciones":[{"nombre":"Mía","flujo":"contraste","x":1}]}"#,
        )
        .unwrap();
        guardar_distribucion(&d, "Mía", &r).unwrap();
        assert_eq!(nombres(), ["Mía"]);
        assert!(
            std::fs::read_to_string(&archivo)
                .unwrap()
                .contains(r#""flujo":"contraste","x":1"#)
        );

        // Un archivo ilegible no se pisa.
        std::fs::write(&archivo, "roto").unwrap();
        assert!(guardar_distribucion(&d, "A", &r).is_err());
        assert_eq!(std::fs::read_to_string(&archivo).unwrap(), "roto");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn lo_elegido_en_ajustes_queda_como_la_que_usabas_una_sola_vez() {
        let c = conocidos();
        let c: Vec<&str> = c.iter().map(String::as_str).collect();
        let r = recomendado();
        let d = carpeta("la-de-antes");
        let usada = mover(&r, "claude", A(Fuera)).unwrap();
        conservar_la_de_antes(&d, &usada, &c).unwrap();
        let v = leer_distribuciones(&d, &c).unwrap();
        assert_eq!(
            (v[0].nombre.as_str(), &v[0].reparto),
            (LA_QUE_USABAS, &usada)
        );
        // Borrada, no vuelve.
        borrar_distribucion(&d, LA_QUE_USABAS).unwrap();
        conservar_la_de_antes(&d, &usada, &c).unwrap();
        assert!(leer_distribuciones(&d, &c).unwrap().is_empty());
        // Si era la recomendada, no hace falta otra.
        let d2 = carpeta("la-de-antes-2");
        conservar_la_de_antes(&d2, &r, &c).unwrap();
        assert!(leer_distribuciones(&d2, &c).unwrap().is_empty());
        for d in [d, d2] {
            let _ = std::fs::remove_dir_all(d);
        }
    }
}
