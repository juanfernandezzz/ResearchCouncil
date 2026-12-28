# HANDOFF PARA EL PRÓXIMO LOTE

Escrito al cerrar el lote 2 (PART-076 y PART-075), el 2026-12-28. Cada hecho trae el comando o el archivo de donde sale.

## Estado

- Rama `part-075`, PR 4 en borrador, sin fusionar. Trae main hasta `a6ae968` (lote 1). `git log --oneline origin/main..part-075`.
- PART-076 cerrada. PART-075 queda abierta: le faltan los AC 6 y 7, que son en vivo (lote 3). Su evidencia está en PLAN_EVIDENCE.md.
- El motor apunta al commit `83939d7718e0cdce6b7ecddb298a7e01a44964fe` de ChatCOG (rama consensus), no a un tag: `grep chatcog Cargo.toml`. AGENTS.md pide volver a un tag antes del merge (lote 4).
- En ese commit, el selector de la respuesta de Consensus es provisional, `[data-por-medir]`: hoy la app no puede capturar en la página real de Consensus. La página falsa de pruebaronda usa el mismo (`spec_de` en crates/app/src/interfaz.rs); los dos cambian juntos.
- El ejecutable para el lote 3 es el artefacto `ResearchCouncil-exe` de la última corrida de `ci` del PR 4: `gh api "repos/juanfernandezzz/ResearchCouncil/actions/runs?branch=part-075"`.

## Lo que el lote 3 tiene que mirar

- Si a mitad de una ronda se actualiza desde una versión con MiniMax, su lugar en esa ronda lo toma Consensus, sin respuesta. Medido con el núcleo:
  - Siete respuestas y seis revisiones (la ronda del 2026-12-27): el paso queda en «Pegar la revisión de pares en los paneles»; con «Seguir sin Consensus» pasa a «Pegar el prompt del integrador», que se arma, y los códigos P no cambian. La respuesta de MiniMax queda en el registro y no llega al integrador.
  - Siete respuestas y siete revisiones: el prompt del integrador no se arma («no está en el pool de investigadores»). Queda abandonar la ronda, o terminarla antes de actualizar.
- Qué lee Consensus en el PDF cuando otra respuesta trae emojis o letras chinas: en el PDF son un cuadro. pdftotext recupera casi todos y pypdf ninguno. Un texto con `✅ ❌ 漢字` lo responde.
- Con «Pegarla como texto, sin archivo», la revisión de pares nunca le cabe a Consensus (unos 110.000 caracteres contra 10.000). El camino es el archivo.
- La plantilla de la revisión con archivo ocupa 5.889 unidades, así que con una pregunta de más de 4.111 no cabe. Si además pasan archivos PDF de las respuestas, el mensaje suma unos 540 más, que el aviso previo no cuenta.

## Mañas del entorno (nube)

- Como root fallan dos pruebas de nucleo que también fallan en main: root escribe en archivos de solo lectura. Con otro usuario pasan las 290.
- crates/app se revisa de tipos y con clippy desde Linux con `--target x86_64-pc-windows-msvc`, con los encabezados simulados que describe ESTADO.md («truco de tipos»). pruebaronda y pruebainterfaz corren solo en el CI, y dejan su salida en los artefactos `salidas-interfaz` y `salidas-release`.
- clippy con el destino Linux marca un aviso anterior a este lote en crates/nucleo/src/puerta.rs (`i64::from(tm.gmtoff)`). El CI no lo ve porque corre en Windows.
