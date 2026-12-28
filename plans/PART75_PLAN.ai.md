@PlannablePlan v0.1

ID=PART-075
PH=División · etapa 4 · Consensus en el consejo
SCN=SCN-075
OUT=Consensus es el séptimo investigador: recibe la pregunta y la revisión de pares como su página permite, y la suya llega a los demás sin decir de quién es.
DEP=[]

DICT:
G=goal; CTX=context; C=constraint; F=file; T=task; AC=acceptance; V=verify; DONE=completion; S=stop

G:
- El mismo 7-1-3-1, con las mismas garantías de anonimato e integridad.

CTX:
- D112. Las tres fallas ya probadas en rojo están en QUÉ Y POR QUÉ. El motor trae accepted_attachments y max_message_chars en la rama consensus de ChatCOG.

C:
- Los prompts no cambian. El PDF lleva el texto tal cual, sin interpretarlo como Markdown ni como typst.
- Ninguna regla queda escrita para «consensus» si puede ser un dato del proveedor.

F:
- datos/proveedores.json; crates/nucleo; crates/informe-pdf; crates/app; tests/paginas; openspec; README.md; docs/SEGUNDA-PASADA.md; Cargo.toml y Cargo.lock (solo el motor)

T:
- consejo; anonimato; PDF; límite; textos; pruebas.

AC:
1. grep -ri minimax en el repo, sin .git, da 0 fuera de MASTER_PLAN.md, plans, PLAN_STATE.md, PLAN_EVIDENCE.md, handoff.md y docs. En las pruebas, su lugar lo toma Consensus; donde la prueba necesita un investigador que guarda archivos o al que se le traga el clic, lo hace otro o la página falsa, sin perder comprobaciones: das la cuenta de antes y de después.
2. Rojo y verde: una selección guardada con el séptimo que ya no existe se lee con consensus en ese lugar.
3. Rojo y verde, con Consensus y Claude en la ronda: a) la fuente https://consensus.app/papers/the-effect-of-x-on-y-smith/0a1b2c/?utm_source=chat llega como https://▮▮▮/papers/the-effect-of-x-on-y-smith/0a1b2c/, en el texto y en la lista; b) «A Delphi consensus statement (Smith 2020)» no cambia; c) https://pubmed.ncbi.nlm.nih.gov/?term=delphi+consensus+x no bloquea ni cambia; d) https://www.anthropic.com/research/x sigue igual que hoy; e) https://claude.ai/chat/1 sigue bloqueando.
4. Rojo y verde: el PDF de un cuerpo de 110.000 caracteres con #, $, *, <, @ y ▮ trae, extraído, el mismo texto salvo los cortes de línea, y todas las marcas enteras y en orden. Dices cuánto tarda y cuánto pesa.
5. Rojo y verde: OPE-021 con 10.000 y 10.001 unidades UTF-16, incluido un emoji, y el aviso T75-4.
6. En vivo (lote 3): lo que piden sus pasos 3 a 8.
7. En el lote 3: con una copia de la ronda del 2026-12-27 (sha256 del origen antes y después), la versión nueva abre, muestra la revisión de pares, y «Abandonar la ronda» funciona.

V:
- La salida en rojo y en verde de cada AC; el JSON del vivo en bench/resultados/consensus-75.json, con conteos y estructura.

DONE:
- AC 1 a 7 con su salida real; un AC sin toda su evidencia va PARCIAL.

S:
- S1: si un cambio de anonimato deja pasar un nombre que hoy se tapa, paras y reportas.
