//! D97: la lógica central que decide el anonimato y los roles de una ronda, sin dependencias. Lo que promete cada
//! función lo comprueban las pruebas de aquí y las de nucleo (ADR-0015).

/// Un paso de mulberry32 (Math.imul y >>> de JS son la aritmética de u32 con desborde): el estado nuevo y la
/// salida, que antes se dividía por 2^32 en f64.
pub fn mulberry32(estado: u32) -> (u32, u32) {
    let a = estado.wrapping_add(0x6d2b79f5);
    let mut t = a;
    t = (t ^ (t >> 15u32)).wrapping_mul(t | 1);
    t ^= t.wrapping_add((t ^ (t >> 7u32)).wrapping_mul(t | 61));
    (a, t ^ (t >> 14u32))
}

/// floor(t / 2^32 · (i + 1)) en enteros: (t · (i + 1)) >> 32. Es lo mismo que en f64 porque con i < 2^21 el
/// producto queda bajo 2^53 y f64 lo representa exacto.
fn indice(t: u32, i: usize) -> usize {
    let k: u64 = (i + 1) as u64;
    let tt: u64 = t as u64;
    let x: u64 = tt * k;
    (x >> 32u64) as usize
}

/// PART-062 (AC2): Fisher-Yates con mulberry32 sobre 0..n, siempre en el mismo orden de sorteos. Da una
/// permutación de 0..n: el largo es n, cada valor es menor que n y no hay repetidos. Vale para
/// n menor que 2^21 (ver indice). Que el orden no cambie lo prueba barajar_indices_da_lo_mismo_que_la_version_f64.
pub fn barajar_indices(n: usize, semilla: u32) -> Vec<usize> {
    let mut r: Vec<usize> = Vec::new();
    let mut k: usize = 0;
    while k < n {
        r.push(k);
        k += 1;
    }
    let mut estado = semilla;
    let mut i = n;
    while i > 1 {
        i -= 1;
        let (nuevo, t) = mulberry32(estado);
        estado = nuevo;
        let j = indice(t, i);
        r.swap(i, j);
    }
    r
}

/// PART-062 (AC3), RON-003 e INV-RON-001 sobre índices: los índices libres (no ocupados por un rol), en su orden.
/// Ningún índice ocupado está, todo índice libre está y el orden de entrada se conserva.
pub fn libres(ocupado: &[bool]) -> Vec<usize> {
    let mut r: Vec<usize> = Vec::new();
    let mut i: usize = 0;
    while i < ocupado.len() {
        if !ocupado[i] {
            r.push(i);
        }
        i += 1;
    }
    r
}

/// PART-062 (AC4): qué archivos van a la página de un destino. duenos[i] es la posición en el pool del investigador
/// del archivo i; destino, la del destino (una fuera del pool si no investiga). Ningún archivo de un investigador
/// va a su propio destino y todo archivo de otro investigador va; lo que pasó el anonimato y entra en el tope de la
/// página lo decide después filtrar_para_la_pagina. Las posiciones las calcula Puerta::adjuntos_para y
/// las prueba su test de nucleo.
pub fn van_al_destino(duenos: &[usize], destino: usize) -> Vec<bool> {
    let mut van: Vec<bool> = Vec::new();
    let mut i: usize = 0;
    while i < duenos.len() {
        van.push(duenos[i] != destino);
        i += 1;
    }
    van
}

/// PART-063 (AC1): la clase \s de JS sobre una unidad UTF-16 (Js.EsBlanco); un surrogate nunca es blanco.
pub fn es_blanco(c: u16) -> bool {
    (0x9..=0xd).contains(&c)
        || c == 0x20
        || c == 0xa0
        || c == 0x1680
        || (0x2000..=0x200a).contains(&c)
        || c == 0x2028
        || c == 0x2029
        || c == 0x202f
        || c == 0x205f
        || c == 0x3000
        || c == 0xfeff
}

/// PART-063 (AC1): desde i, el primer índice que no es blanco, o el largo. No pasa del largo (salvo que i ya
/// estuviera fuera, y entonces lo devuelve tal cual) y todo lo que salta es blanco.
pub fn saltar_blancos(s: &[u16], i: usize) -> usize {
    let mut r = i;
    while r < s.len() && es_blanco(s[r]) {
        r += 1;
    }
    r
}

/// PART-063 (AC1), Js.Trim: el trozo [i, j) de s sin los blancos de los extremos. Lo que quita es blanco y el
/// trozo, si no está vacío, no empieza ni termina en blanco.
pub fn trim(s: &[u16]) -> (usize, usize) {
    let i = saltar_blancos(s, 0);
    let mut j = s.len();
    while j > i && es_blanco(s[j - 1]) {
        j -= 1;
    }
    (i, j)
}

/// PART-063 (AC2), IndexOf ordinal desde `desde`: si devuelve una posición, la aguja está ahí y no está antes,
/// desde `desde`; si no devuelve nada, la aguja no está desde ese punto. Con una aguja vacía devuelve `desde`, aunque
/// pase del largo (como el IndexOf de antes).
pub fn buscar(t: &[u16], aguja: &[u16], desde: usize) -> Option<usize> {
    if aguja.is_empty() {
        return Some(desde);
    }
    let n = t.len();
    if desde > n || aguja.len() > n - desde {
        return None;
    }
    let mut p = desde;
    while p <= n - aguja.len() {
        let mut k: usize = 0;
        while k < aguja.len() && t[p + k] == aguja[k] {
            k += 1;
        }
        if k == aguja.len() {
            return Some(p);
        }
        p += 1;
    }
    None
}

/// PART-063 (AC3), String.Split ordinal por un separador no vacío: los trozos [a, b) de t. Unidos con el
/// separador rehacen t (el primero empieza en 0, el último termina en el largo y entre un trozo y el siguiente
/// está el separador) y en ningún trozo empieza el separador. Con un separador vacío no termina.
pub fn partir(t: &[u16], separador: &[u16]) -> Vec<(usize, usize)> {
    let mut r: Vec<(usize, usize)> = Vec::new();
    let mut desde: usize = 0;
    loop {
        let encontrado = buscar(t, separador, desde);
        let fin = encontrado.unwrap_or(t.len());
        r.push((desde, fin));
        match encontrado {
            Some(_) => {
                desde = fin + separador.len();
            }
            None => {
                return r;
            }
        }
    }
}

/// Quita el \r final de cada trozo [a, b) de s, salvo del último.
fn quitar_cr_final(s: &[u16], trozos: Vec<(usize, usize)>) -> Vec<(usize, usize)> {
    let mut r = trozos;
    let n = r.len();
    let mut j: usize = 0;
    while j < n {
        let trozo = r[j];
        let a = trozo.0;
        let b = trozo.1;
        if j + 1 < n && a < b && s[b - 1] == 13 {
            r[j] = (a, b - 1);
        }
        j += 1;
    }
    r
}

/// PART-063 (AC3), SaltoDeLinea.Split por \r?\n: las líneas [a, b) de s. Unidas con sus saltos rehacen s (la
/// primera empieza en 0, la última termina en el largo y entre una y la siguiente hay un \n o un \r\n) y ninguna
/// tiene un \n. Un \r justo antes del \n va con el salto: si el salto es un \n solo, la línea no termina en \r.
/// Son los trozos de partir por \n, sin su \r final salvo en el último (E1 de la Serie E: A).
pub fn lineas(s: &[u16]) -> Vec<(usize, usize)> {
    quitar_cr_final(s, partir(s, &[10]))
}

/// PART-063 (AC3), SeparadorDeParrafos.Split: los párrafos [a, b) de s, cortados en cada tramo en blanco con dos
/// saltos o más. Unidos con sus cortes rehacen s (el primero empieza en 0, el último termina en el largo y entre
/// uno y el siguiente hay un corte) y ningún párrafo contiene un corte. Cada corte es el tramo en blanco entero:
/// antes y después de él no hay blanco.
pub fn parrafos(s: &[u16]) -> Vec<(usize, usize)> {
    let mut r: Vec<(usize, usize)> = Vec::new();
    let mut desde: usize = 0;
    let mut i: usize = 0;
    while i < s.len() {
        if es_blanco(s[i]) {
            let fin = saltar_blancos(s, i);
            // ¿Hay dos \n en el tramo [i, fin)?
            let mut saltos: usize = 0;
            let mut k: usize = i;
            while k < fin && saltos < 2 {
                if s[k] == 10 {
                    saltos += 1;
                }
                k += 1;
            }
            if saltos == 2 {
                r.push((desde, i));
                desde = fin;
            }
            i = fin;
        } else {
            i += 1;
        }
    }
    r.push((desde, s.len()));
    r
}

/// PART-063 (AC4), Parseos.SplitCampos: exactamente n campos [a, b) de l separados por "|" (uno si n es 0), el
/// último con el resto. Devuelve Some justo cuando l tiene al menos n - 1 barras; entonces los campos, unidos
/// con sus barras, rehacen l y ninguno antes del último tiene una barra.
pub fn campos(l: &[u16], n: usize) -> Option<Vec<(usize, usize)>> {
    let mut r: Vec<(usize, usize)> = Vec::with_capacity(n);
    let mut desde: usize = 0;
    let mut j: usize = 1;
    while j < n {
        let mut p = desde;
        while p < l.len() && l[p] != 124 {
            p += 1;
        }
        if p == l.len() {
            return None;
        }
        r.push((desde, p));
        desde = p + 1;
        j += 1;
    }
    r.push((desde, l.len()));
    Some(r)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// RON-003 e INV-RON-001: con toda combinación de ocupados hasta diez, salen justo los libres y en su orden.
    #[test]
    fn libres_da_justo_los_libres_en_su_orden() {
        for n in 0..=10 {
            for mascara in 0u32..1 << n {
                let ocupado: Vec<bool> = (0..n).map(|i| mascara >> i & 1 == 1).collect();
                let esperados: Vec<usize> = (0..n).filter(|i| mascara >> i & 1 == 0).collect();
                assert_eq!(libres(&ocupado), esperados, "{ocupado:?}");
            }
        }
    }

    /// PART-062 (AC4): con todo reparto de hasta seis archivos entre tres dueños y uno fuera del pool, a un destino
    /// le llegan todos los archivos menos los suyos.
    #[test]
    fn a_un_destino_le_llega_todo_menos_lo_suyo() {
        const DUENOS: [usize; 4] = [0, 1, 2, usize::MAX];
        for largo in 0..=6u32 {
            for k in 0..4usize.pow(largo) {
                let duenos: Vec<usize> = (0..largo).map(|i| DUENOS[k >> (2 * i) & 3]).collect();
                for destino in 0..=3 {
                    let van = van_al_destino(&duenos, destino);
                    assert_eq!(van.len(), duenos.len());
                    for (dueno, va) in duenos.iter().zip(van) {
                        assert_eq!(va, *dueno != destino, "{duenos:?} {destino}");
                    }
                }
            }
        }
    }

    /// El sorteo nunca sale de 0..=i: en el mayor t posible, con todo i que admite, y en los menores.
    #[test]
    fn indice_no_pasa_de_i() {
        for i in 0..0x20_0000 {
            assert_eq!(indice(u32::MAX, i), i);
            assert_eq!(indice(0, i), 0);
        }
    }

    /// PART-062 (AC2): barajar es una permutación de 0..n también con n grande, hasta el mayor que admite.
    #[test]
    fn barajar_indices_es_una_permutacion() {
        for n in [0, 1, 2, 7, 12, 1000, 65_536, 0x1f_ffff] {
            for semilla in [0, 1, 0x9e37_79b9, u32::MAX] {
                let mut r = barajar_indices(n, semilla);
                r.sort_unstable();
                assert!(r.into_iter().eq(0..n), "n={n} semilla={semilla}");
            }
        }
    }
}
