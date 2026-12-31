# ADR-0015 · Verus, solo al demostrar
Fecha: 2026-12-31 · Estado: aceptada · Decide: Juan; el cómo, Claude
## Contexto
La lógica demostrada vivía dentro de `verus! { … }`, y esa macro sale de vstd. Por eso, compilar la app compilaba también vstd y las macros de Verus. Juan decidió que Verus sirva para programar sus apps y que ninguna quede obligada a traerlo.
## Decisión
1. En crates/verificado, vstd es opcional. La función `verus` del crate la enciende, y la usa solo el trabajo `verus` del CI.
2. Las funciones que corren son Rust normal, fuera de `verus!`. Sus contratos van en atributos `verus_spec`, y las pruebas, en bloques `proof!` y `proof_decl!`, todo con `cfg(verus_only)`: el compilador normal no los ve. Dentro de `verus!` quedan solo las funciones de especificación y los lemas.
3. Hay un solo texto. Verus demuestra las mismas líneas que compila la app: no hay copia ni código generado.
4. `scripts/check_verus.pl` corre en el trabajo `verus` y falla si una función no lleva `verus_spec`, si una línea que corre depende de que Verus esté presente, si la compilación normal de verificado trae alguna dependencia, o si otro crate enciende `verus`.
## Consecuencias
- Fuera de `verus!`, Verus se salta sin avisar una función sin `verus_spec`. Antes no podía pasar; ahora lo impide el punto 4.
- vstd sigue en Cargo.lock, porque Cargo anota también lo opcional. Lo que se compila lo dice `cargo tree`.
- ADR-0013, punto 3, sigue igual: este repo y ChatCOG fijan la misma vstd.
- Mientras ChatCOG traiga vstd en su compilación normal, la app la sigue compilando por ese camino.
## Qué la revisaría
Que Verus deje de aceptar `verus_spec` en funciones y bucles, o que una demostración necesite sintaxis que solo existe dentro de `verus!`.
