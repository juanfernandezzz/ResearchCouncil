# HANDOFF PARA EL PRÓXIMO LOTE

Escrito al cerrar la parte A del lote 4, el 2026-12-28. Cada hecho trae el comando o el archivo de donde sale.

## Estado

- Rama `part-075`, PR 4, listo para revisar y sin fusionar. Trae main hasta `a6ae968`. `git log --oneline origin/main..part-075`.
- El motor apunta al tag `v0.1.1` de ChatCOG, que es `08a6ac1409fa2563f8635f6f13d9e60abd1a7d60`: `grep chatcog Cargo.toml Cargo.lock`.
- El selector de la respuesta de Consensus es el medido, `main article .prose`. La página falsa de pruebaronda usa el mismo (`spec_de` en crates/app/src/interfaz.rs, y `responder` y `responder_en_parrafos` en crates/app/src/pruebaronda.rs). Si cambia en el motor, cambian juntos.
- PART-076 cerrada. PART-075 sigue sin marcar en MASTER_PLAN.md: el AC 7 está hecho y el AC 6, parcial. Lo medido y lo que falta está en PLAN_EVIDENCE.md; los números, en bench/resultados/consensus-75.json.
- La casilla de PART-077 también sigue sin marcar, aunque está en main (`a6ae968`): PLAN_EVIDENCE.md no tiene su sección.

## Lo que sigue, en el PC

- La parte B del lote 4: fusionar el PR 4 después de la auditoría, esperar `publicar` en main y correr `scripts/publicar.ps1`.
- Antes de actualizar la app de Juan: si hay una ronda abierta de una versión con MiniMax, su lugar lo toma Consensus, sin respuesta. Medido con el núcleo:
  - Siete respuestas y seis revisiones: con «Seguir sin Consensus», el prompt del integrador se arma, y la respuesta de MiniMax queda en el registro y no llega al integrador.
  - Siete respuestas y siete revisiones: el prompt del integrador no se arma («no está en el pool de investigadores»). Queda abandonar la ronda, o terminarla antes de actualizar.

## Lo que va en un PR posterior (D128)

- La línea ARCHIVO se busca solo en la primera línea con texto. Consensus puso antes un título, y la app avisó que no confirmó la lectura aunque las marcas eran correctas.
- En Investigación, si el pegado falla y después «Pegar la pregunta aquí» sí pega, el panel sigue «Con problema» y «Enviar a todos» lo salta. pruebaronda espera hoy ese comportamiento (`let parcial`, «Enviado en 2 de 6»): cambia con el arreglo.

## Lo que conviene saber de Consensus

- No se midió con más de un PDF: su selector de archivos recibe de a uno, y la app los suelta juntos. El resto de lo no medido está en PLAN_EVIDENCE.md, AC 6.
- Con «Pegarla como texto, sin archivo», la revisión de pares nunca le cabe (unos 110.000 caracteres contra 10.000). El camino es el archivo.
- La plantilla de la revisión con archivo ocupa 5.889 unidades, así que con una pregunta de más de 4.111 no cabe. Si además pasan archivos PDF de las respuestas, el mensaje suma unos 540 más, que el aviso previo no cuenta (D127: queda así).
- Los emojis y las letras chinas salen como un cuadro en el PDF. Consensus leyó ❌ y 漢字, y no ✅. Falta decidir qué hacer (D128).

## Mañas del entorno (nube)

- `cargo update -p chatcog` mueve además entradas de windows-sys y getrandom en Cargo.lock que no tienen que ver con el motor. En este PR se dejaron como estaban: cambian solo las dos líneas del motor, y `cargo metadata --locked` lo acepta.
- Como root fallan dos pruebas de nucleo que también fallan en main: root escribe en archivos de solo lectura. Con otro usuario pasan las 290.
- crates/app se revisa de tipos y con clippy desde Linux con `--target x86_64-pc-windows-msvc`, con los encabezados simulados del «truco de tipos» (ESTADO.md, en los archivos del proyecto de Claude). pruebaronda y pruebainterfaz corren solo en el CI, y dejan su salida en los artefactos `salidas-interfaz` y `salidas-release`.
- clippy con el destino Linux marca un aviso anterior a este lote en crates/nucleo/src/puerta.rs (`i64::from(tm.gmtoff)`). El CI no lo ve porque corre en Windows.

# LOTE 5 · Mejoras 5, 9 y 10 (2026-12-31)

- PART-078, 079 y 080, en un PR desde main `ef18085`. Entran antes los PR 6 y 7. Evidencia en PLAN_EVIDENCE.md; el lote, en los archivos del proyecto de Claude (`lotes/lote-5-mejoras-5-9-10.md`).
- Publicar: usa el `scripts/publicar.ps1` de este PR, no una copia anterior. Desde esta versión la app no se actualiza a un Release sin `sha256.txt`. La que está instalada hoy no la mira y se actualiza como siempre.
- En el PC, con un perfil de prueba: Ajustes, «Respaldar investigaciones», elegir una carpeta y cancelar. Ninguna prueba recorre el selector de Windows.
- Restaurar un respaldo no tiene botón: con la app cerrada, se copian sus carpetas a la carpeta de datos.
