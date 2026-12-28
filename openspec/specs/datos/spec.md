# Datos

Propósito: que la app nueva use los mismos datos que la app anterior, sin reescribirlos: los specs de los proveedores y los literales de los prompts.

> Extraído de la app anterior, hecha en Unity, el 2026-11-07. Las rutas de «Fuente» que no están en este repo son de esa app: valen como historia. Donde un requisito y el código con sus pruebas no coinciden, manda el código, y la diferencia se informa. Los sha256 son del archivo entero, con saltos LF, iguales al blob de HEAD.

## Requisitos

### DAT-001 · Los specs salen del motor
- Qué hace: lo que describe cada página (selectores, direcciones, límites y formatos de adjuntos) es el specs.json de ChatCOG, y lo fija el tag de la dependencia. Lo que solo le importa a la ronda (clase, términos, dominios y si entra en ella) está en datos/proveedores.json.
- Condición y resultado observable: `cargo metadata --locked` pasa, y cada proveedor de datos/proveedores.json existe en el specs.json del motor.
- Fuente: Cargo.toml ; datos/proveedores.json ; crates/nucleo/src/datos.rs
- Prueba: CI, trabajo `verus`, paso «el motor sale de su tag» ; pruebas de `datos`
- Plataforma: ambas

### DAT-002 · Literales de los prompts idénticos
- Qué hace: los literales de prompt-revision-pares.ts, prompt-integrador.ts, prompt-verificador.ts y prompt-redactor.ts son idénticos en la app nueva.
- Condición y resultado observable: la app compila sus literales de los cuatro archivos de datos/prompts/. Salieron idénticos de la Unity y desde entonces cambiaron solo con textos aprobados (la última vez, PART-045). La prueba `prompts_coinciden_con_dat_002` de crates/nucleo guarda los sha256 vigentes: prompt-revision-pares.ts 954772e0257f969fee678478a4787575f88f52d6106926c0961538f815287391, prompt-integrador.ts 00e2d32c00ad8973627e056b068407f5a16dcf5021b55e506f54eced16fc50f9, prompt-verificador.ts ede23af3af00f0caeb64853e5714d1341202d615e349b1c91dfc4351728e7930 y prompt-redactor.ts 69a8c74b6baf3bcc32211205f0155e92353b09a5f4fdd59789cb4b430a30b33e (PART-077, solo un comentario; antes 75e2480d…). Los de la Unity eran d633e7551b6d3ff0f0f04efd02e18225a82f907114bc70585faf22c0670b9302, 838ba7b42d0a317f6d2a8de00da9a02d665da8afb978c14ae5e81c4021708e23, 615d7b3c527af5d83cdc1cfaffbd6eff98f24ac9427a7a19c0e777fc117a6618 y c3963ba140cbf07e9419658130071b908bd3b4856aa51b238258a370ac7bb8fb.
- Fuente: packages/analysis/src/prompt-revision-pares.ts:1-207 ; packages/analysis/src/prompt-integrador.ts:1-118 ; packages/analysis/src/prompt-verificador.ts:1-104 ; packages/analysis/src/prompt-redactor.ts:1-104
- Prueba: nueva (comparación de hash) — calcular el sha256 de los cuatro archivos de los que la app nueva extrae sus literales y compararlo con los de arriba.
- Plataforma: ambas

### DAT-003 · Clase, términos y adjuntos
- Qué hace: cada proveedor de datos/proveedores.json trae «clase» (RON-018) y, si investiga, «terminos» (OPE-018). «adjuntos» puede traer «motivo»: con «maximo» 0 ningún archivo de las respuestas pasa a esa página y el aviso dice ese motivo en lugar del tope. Perplexity va con máximo 0 y el motivo «su plan solo deja subir unos pocos archivos por semana». MiniMax entra con sus selectores medidos el 2026-12-13 en el perfil de prueba (agent.minimax.io): escribe con «lineaParrafo», porque su compositor ProseMirror ignora el pegado sintético, y acepta hasta 20 archivos. La prueba `specs_json_coincide_con_dat_001` guarda el sha256 vigente (PART-055, PART-056).
- Condición y resultado observable: «A Perplexity no pasaron 2 de 2 archivos de las respuestas: … (su plan solo deja subir unos pocos archivos por semana).»
- Fuente: datos/proveedores.json ; specs.json de ChatCOG ; crates/nucleo/src/datos.rs (motivo_adjuntos_de, ids_de_clase) ; crates/nucleo/src/puerta.rs (filtrar_para_la_pagina)
- Prueba: pruebas de `datos` y `puerta` (crates/nucleo) ; pruebaronda «a Perplexity no pasan archivos, con su motivo»
- Plataforma: ambas
