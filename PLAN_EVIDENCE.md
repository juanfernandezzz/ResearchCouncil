# Evidencia por parte

La salida es la real, recortada a las líneas que deciden. «Rojo» es la misma prueba antes del cambio.

## PART-076 · la ronda sigue sin quien cae

Commits `ec02f3c`, `ef4ed6e` y `3712180`. Comando: `cargo test -p nucleo --lib`, sin privilegios de administrador (como root fallan dos pruebas que ya fallaban en main, porque root escribe en archivos de solo lectura).

Rojo, antes del cambio:

```
el_retiro_se_ofrece_solo_si_falta_alguien_y_quedan_dos ... FAILED
el_retiro_solo_agrega_una_linea_al_registro ... FAILED            left: 58   right: 59
el_informe_dice_quien_quedo_fuera_en_la_revision_de_pares ... FAILED
sin_respuesta_la_revision_de_pares_se_arma_con_los_otros_seis ... FAILED
con_sello_los_p_no_se_corren_si_cambia_el_consejo ... FAILED      left: "P2-1.pdf"   right: "P3-1.pdf"
sin_el_septimo_la_ronda_pasa_al_integrador_y_reabierta_tambien ... FAILED
  left: "Capturar todos"   right: "Pegar el prompt del integrador"
test result: FAILED. 3 passed; 6 failed; 0 ignored
```

Rojo de los dos defectos que encontró la revisión independiente:

```
un_retirado_que_ya_no_esta_en_el_consejo_no_adelanta_la_ronda ... FAILED
  left: "integracion"   right: "revision-pares"
el_redactor_no_ve_el_nombre_de_quien_quedo_fuera ... FAILED
  left: Some("Como dijo Kimi y también ▮▮▮, coincide.")
 right: Some("Como dijo ▮▮▮ y también ▮▮▮, coincide.")
```

Verde: `test result: ok. 282 passed; 0 failed; 4 ignored` (main: 272, más estas 10).

| AC | Dónde se ve |
|---|---|
| 1 | `sin_el_septimo_la_ronda_pasa_al_integrador_y_reabierta_tambien` |
| 2 | `los_p_no_cambian_con_el_retiro_ni_si_el_retirado_es_p1`, `con_sello_los_p_no_se_corren_si_cambia_el_consejo` y `una_ronda_con_sello_conserva_sus_p_y_sin_sello_toma_los_de_su_semilla` |
| 3 | `sin_respuesta_la_revision_de_pares_se_arma_con_los_otros_seis` |
| 4 | `el_retiro_se_ofrece_solo_si_falta_alguien_y_quedan_dos` |
| 5 | la misma prueba del AC 1 reabre la ronda; pruebaronda lo repite en la app |
| 6 | `el_informe_dice_quien_quedo_fuera_en_la_revision_de_pares` y, en informe-pdf, `el_pdf_dice_quien_quedo_fuera_de_la_ronda` |
| 7 | la ventana real de Slint, recorrida con teclas y leída por su árbol de accesibilidad, abajo |

AC 7, a 1280 x 800 y a 360 x 480. Cada elemento es lo que hace Intro después de pulsar Tab esa cantidad de veces:

```
antes:   ["cancelar", "cancelar", "cancelar", "cancelar", "cancelar", "cancelar", "cancelar", "cancelar", …]
después: ["cancelar", "Seguir sin ChatGPT", "Seguir sin Gemini", "Seguir sin Claude", "Seguir sin Grok",
          "Seguir sin Mistral", "Seguir sin Kimi", "Seguir sin Consensus", "cancelar", …]
Esc:     ["cancelar"]
```

Cada opción se anuncia como botón, habilitado, con su nombre («Seguir sin Kimi»), y mide 48 px de alto.

pruebaronda, en Windows (la app compilada, con teclas y árbol de accesibilidad reales): 163/163 en main (corrida 5 de ci, `0623dc5`) y 174/174 en la rama (corrida 7, `70069c4`), en debug y en release. Siete de las once nuevas son de esta parte:

```
OK con Tab e Intro, la ronda sigue sin ese investigador: … «Capturar todos (1)» → «Pegar el prompt del integrador»; Claude «Fuera de la ronda»; 190 → 191 líneas
OK cada botón del diálogo se anuncia con su nombre y el foco empieza en «Cancelar»
OK Escape cierra el diálogo y la ronda queda igual
OK el diálogo ofrece seguir solo sin quien falta capturar
OK con dos investigadores, no se puede seguir sin uno
OK sin quien no respondió, se preguntan las partes y la revisión de pares sigue con los demás
OK sin una ronda abierta, no se puede seguir sin un investigador
```

## PART-075 · Consensus en el consejo

Commits `70069c4` y `2c88b8f`. Con los dos, `cargo test -p nucleo --lib`: `290 passed; 0 failed; 4 ignored`. informe-pdf, 15 (main, 11); verificacion, 14.

### AC 1 · no queda MiniMax

```
$ git grep -i -c minimax origin/main -- . ':!docs' ':!plans' ':!MASTER_PLAN.md'   → 74 líneas en 13 archivos
$ git grep -i -c minimax HEAD                                                     → plans/PART75_PLAN.ai.md:1
```

Comprobaciones de la interfaz, en Windows: pruebaronda, 163 en main, 170 con las siete de PART-076 y 174 con las cuatro de PART-075; pruebainterfaz, 21, 12 y 25 antes y después; autoprueba, 7 y 7. Las 163 de antes siguen, dos con el nombre de Consensus en lugar del de MiniMax. El investigador que guarda archivos y al que se le traga el clic es la página falsa, ahora con el nombre de Consensus.

### AC 2 · la selección guardada con uno que ya no existe

```
rojo:  ronda_el_lugar_de_un_investigador_que_ya_no_existe_lo_toma_el_primero_libre ... FAILED
         left: ["chatgpt", "gemini", "claude", "grok", "mistral", "muse"]
        right: ["chatgpt", "gemini", "claude", "grok", "mistral", "muse", "consensus"]
verde: ... ok
```

### AC 3 · las citas de Consensus no dicen de quién son

```
rojo:  las_citas_de_un_investigador_a_su_propio_dominio_llegan_tapadas ... FAILED
         left: Err("cuerpo anonimizado filtra identidad de proveedor por URL (1): https://consensus.app/papers/…")
        right: Ok("Ver https://▮▮▮/papers/the-effect-of-x-on-y-smith/0a1b2c/ …")
       un_nombre_que_es_una_palabra_comun_no_se_tapa_ni_bloquea_solo ... FAILED
         left: Err("… por URL (1): https://pubmed.ncbi.nlm.nih.gov/?term=delphi+consensus+x")
        right: Ok("https://pubmed.ncbi.nlm.nih.gov/?term=delphi+consensus+x")
verde: ... ok. Los casos a) a c) están en ellas, y d) y e) en
       los_enlaces_de_los_demas_investigadores_siguen_como_estaban ... ok
```

La revisión independiente encontró que un nombre pegado a un enlace tapado quedaba a la vista (S1). Corregido:

```
rojo:  lo_que_sigue_a_un_dominio_tapado_no_deja_pasar_un_nombre ... FAILED
         left: Ok("https://▮▮▮/papers/a/1/—Claude")
        right: Ok("https://▮▮▮/papers/a/1/—▮▮▮")
verde: ... ok
```

Y un enlace a su página codificado dentro de otro no bloqueaba:

```
rojo:  un_nombre_que_es_una_palabra_comun_no_se_tapa_ni_bloquea_solo ... FAILED
         https%3A%2F%2Fconsensus.app%2Fpapers   left: 0   right: 1
verde: ... ok
```

Además, fuera del repo, 400.000 textos armados al azar con enlaces, nombres y signos (58.881 con un enlace a consensus.app): en ninguno quedó un nombre que `tapar` todavía pudiera tapar.

### AC 4 · el PDF lleva el mismo texto

```
rojo:  el_pdf_de_una_revision_trae_el_mismo_texto_y_todas_las_marcas ... FAILED
       distinto en Some(670): «…Autor    Año…» llegó «…AutorAño…»
verde: ... ok
```

El cuerpo de la prueba tiene 116.255 caracteres y 110 marcas, con `#`, `$`, `*`, `<`, `@` y `▮`. En release: 89 ms la primera vez, 22 a 23 ms las siguientes, 334.298 bytes y 39 páginas (Linux, 4 núcleos). Fuera de la prueba se extrajo también con pdftotext (`-layout`) y con pypdf: el mismo texto sin contar espacios, y las 110 marcas enteras, cada una en su línea y en orden.

La revisión independiente encontró que una línea larga sin espacios se salía de la hoja. Corregido con letra de ancho fijo:

```
rojo:  una_linea_sin_espacios_no_se_sale_de_la_hoja ... FAILED      (de 123 letras llegaban 118)
verde: ... ok, con M, @, —, 10/, 1-, a.b/, espacio duro, %C3%A9, ▮ y É repetidos 120 veces
```

Límite conocido: un emoji o una letra china, japonesa o coreana no tiene dibujo en las fuentes de la app. Sale como un cuadro; pdftotext recupera casi todos (perdió 1 de 4 en la muestra) y pypdf, ninguno.
En el lote 3, Consensus leyó ❌ y 漢字 de un PDF de la app, y perdió ✅, que pdftotext tampoco saca de ese archivo.

### AC 5 · el límite de la página

```
rojo:  un_mensaje_que_pasa_el_limite_de_la_pagina_no_se_pega ... FAILED
       el_aviso_dice_cuanto_acortar_la_pregunta_para_que_la_revision_quepa ... FAILED
         left: []
        right: ["Consensus admite 10.000 caracteres por mensaje. Con esta pregunta, su revisión de pares tendría 13.889: acorta la pregunta en 3.889 caracteres o, cuando llegue esa etapa, sigue sin Consensus."]
       a_la_pagina_que_solo_recibe_pdf_el_archivo_le_llega_en_pdf ... FAILED
       la_pagina_recibe_hasta_su_tope_y_sin_lo_que_rechaza ... FAILED
         left: ["P1-1.png", "P2-1.webp", "P2-2.pdf", "P3-1.csv"]
        right: ["P2-2.pdf"]
verde: ... ok, las cuatro
```

Los 10.000 y 10.001 se cuentan en unidades UTF-16 y el texto de la prueba lleva un emoji, que cuenta dos. En la app (pruebaronda, corrida 7):

```
OK antes de pegar, el aviso dice en quién no cabrá la revisión de pares
OK la pregunta que no cabe no se pega y los demás la reciben: … «Consensus admite 10.000 caracteres por mensaje y este tiene 10.001: no se pegó.»; 2 de 2 con la pregunta
OK la revisión de pares que no cabe no se pega y los demás reciben la suya
OK la revisión de pares llega en PDF a la página que solo recibe PDF
```

### AC 6 · en vivo: PARCIAL

Lo midió el lote 3 el 2026-12-28, en Windows 10, con el perfil de prueba y las páginas reales de Consensus y de Claude. El ejecutable es el de la corrida 52259213507 (`e24789d`), con el motor en `83939d7` y un specs.json de prueba con los selectores medidos. Los conteos están en `bench/resultados/consensus-75.json` (sha256 `3e49b90b1f9a69a93c4795c47e0b59e2503f1276a7921b1e53825e8b86c88adc`), sin texto de respuestas. El título antes de ARCHIVO, el paso 8 y el AC 7 salen del informe de ese lote.

| Paso del lote 3 | Qué dio |
|---|---|
| 3 · dónde está la respuesta | `main article .prose`, un nodo con una respuesta. Mientras responde hay alguna de cuatro señales: pasó en los 3 envíos, así que el fin se observa y no se deduce. |
| 4 · la captura | Consensus: 2.634 caracteres, contra 2.603 en la página; 16 enlaces, 13 a consensus.app/papers y 3 a doi.org; una tabla, sin imágenes ni descargas. De 16 citas, ninguna trae título en su campo y 3 quedan sin autores ni año. En el texto para el otro investigador: 0 menciones a consensus.app, 13 enlaces con el dominio tapado y el título legible en la ruta, y 3 a doi.org. Claude: 1.675 caracteres. |
| 5 · la revisión de pares | El arrastre de la app adjuntó el PDF en Consensus (20.883 bytes, con el sha256 del registro), y en Claude, el archivo. |
| 6 · la captura de la revisión | Consensus: 4.231 caracteres; 7 líneas de hallazgo, 7 entraron y ninguna se descartó. La primera y la última marca son correctas, pero la línea ARCHIVO llegó segunda, después de un título, y la app avisó que no confirmó la lectura. Claude: sin captura. |
| 7 · la lectura larga | Leyó el PDF hasta la última marca. Contó 120 y son 113. |
| 8 · el ícono | Se distinguen los siete puntos en la barra de tareas, y «Acerca de» muestra el logo entero, en claro y en oscuro. |

Lo que no se midió:

- El selector con dos respuestas en un mismo chat. La app abre un chat nuevo para la revisión de pares, y un envío más salía de los límites del lote.
- La revisión de pares de Claude: su página pausó el mensaje por sus medidas de seguridad.
- Consensus con más de un PDF: se probó con uno. Su selector de archivos recibe de a uno, y la app los suelta todos en un mismo arrastre, hasta los 20 de la spec. Pasa cuando otra respuesta trae un PDF.
- Una respuesta repartida en varios bloques `.prose`: la app toma el último.
- Si Consensus pone siempre un título antes de ARCHIVO. Es una sola muestra.
- La app con el motor en v0.1.1 sobre la página real. Esa versión también lee en Consensus el mensaje de la persona, que `83939d7` no leía. Su selector se midió como `main article .justify-end h2`; el tag lo escribe `:is(main article .justify-end) h2`, que encuentra lo mismo.

Dos defectos quedan para un PR posterior (D128): la app busca la línea ARCHIVO solo en la primera línea con texto, y un panel sigue «Con problema» aunque el segundo pegado funcione.

### AC 7 · la ronda del 2026-12-27: HECHO (D128)

Lote 3, paso 9. Con una copia de esa ronda, la versión nueva abre en la revisión de pares y «Abandonar la ronda» vuelve a la pregunta. El origen se comparó con la copia al hacerla (47 archivos, iguales) y al terminar (0 distintos). El informe del lote no trae los sha256 que pide el AC.

### Lote 4 · el motor en v0.1.1

El tag apunta a `08a6ac1409fa2563f8635f6f13d9e60abd1a7d60` (`git ls-remote --tags`). Frente a `83939d7` solo cambian specs.json, en lo de Consensus, y una prueba. En Cargo.lock cambian solo las dos líneas del motor, vstd es la misma y las licencias no cambian.

La página de prueba responde ahora como la real, con un `<article>` y la clase `prose`. En Chromium, con el guion de pruebaronda y la lectura del motor, dos respuestas seguidas. Resumen de la salida; el programa que lo corre quedó fuera del repo:

```
rojo (e24789d):  responder              main article .prose   0 nodos, texto ""
                 responder_en_parrafos  main article .prose   0 nodos, texto ""
verde:           responder              main article .prose   2 nodos, texto "Hola [1]"
                 responder_en_parrafos  main article .prose   2 nodos, texto "uno\ndos"
                 los demás investigadores, con .respuesta: igual antes y después
```

## PART-078 · comprobar el instalador

Comandos: `cargo test -p nucleo --lib actualizacion` y `cargo test -p verificacion`.

Rojo, con la descarga de antes detrás del nombre nuevo:

```
la_descarga_sale_del_release_de_esa_version ... FAILED
la_huella_son_64_cifras_hexadecimales ... FAILED
sin_la_huella_publicada_no_se_baja_nada ... FAILED
un_instalador_que_no_es_el_publicado_se_borra ... FAILED
```

Verde: nucleo, las 7 de `actualizacion`; verificacion, `17 passed; 0 failed; 1 ignored`. AC 1 a 3: esas pruebas, con un servidor local. AC 4: `la_actualizacion_sale_de_este_repo ... ok`, en el CI de `45b8133` (`rapido`). Sin comprobar hasta la próxima publicación: una actualización real de punta a punta.

## PART-079 · informe más rápido

Comandos: `cargo test -p informe-pdf` y `cargo test -p nucleo --lib`.

Rojo:

```
informe_dos_pdf_a_la_vez_en_una_carpeta_no_se_estorban ... FAILED      File exists (os error 17)
informe_los_pdf_se_arman_a_la_vez_y_se_cuentan_en_orden ... FAILED     uno por uno
urls_las_de_dos_verificadores_se_piden_juntas_y_sin_repetir ... FAILED no se pidieron juntas
```

Verde: informe-pdf, `16 passed; 0 failed`; nucleo, abajo.

AC 4, armar los 15 PDF y los .md de una ronda completa, 10 corridas por versión (bench/resultados/informe-79.json):

| | Mediana | Rango |
|---|---|---|
| `ef18085` | 888 ms | 881 a 901 ms |
| PART-079 | 318 ms | 302 a 338 ms |

Los archivos de las dos versiones son idénticos. Sin medir: el PC de Juan y el tiempo de las URL con páginas reales.

## PART-080 · respaldar investigaciones

Comando: `cargo test -p nucleo --lib respaldo`.

Rojo, con la copia sin escribir: las 6 pruebas de entonces. Rojo de lo que se sumó después:

```
respaldo_solo_el_entero_pierde_la_marca_de_incompleto ... FAILED
respaldo_no_sigue_enlaces ... FAILED      left: Ok(Respaldo { … copiados: 0, fallaron: ["redactor"] })
                                         right: Err("Todavía no hay investigaciones que respaldar.")
```

El segundo lo encontró la revisión independiente: para saber si había algo que copiar, se miraba dentro de un enlace.

Verde: `7 passed; 0 failed`. AC 1 a 4: esas pruebas. AC 5: pruebaronda, en el CI de `45b8133`, `Resultado: 175/175`. Antes falló dos veces, por la prueba y no por la app: buscaba el botón sin llevarlo a la vista, y corría antes de la primera ronda, cuando la app dice bien que no hay nada que respaldar.

```
OK el respaldo lleva las investigaciones y no las sesiones: … Tab hasta «Respaldar investigaciones»; «Respaldo listo: 106 archivos en …pruebaronda.respaldo\ResearchCouncil - respaldo 2026-12-31 223053. No lleva las sesiones de tus cuentas.»; ["archivos", "conversaciones", "informes", "redactor", "revisiones-pares"]
```

El selector de carpetas de Windows no lo recorre ninguna prueba: queda para el PC.

Las tres partes: nucleo, sin privilegios de administrador, `301 passed; 0 failed; 4 ignored`.

## PART-081, 082 y 083 · la base de los flujos (lote 6)

2026-12-31, en la nube, sobre `ef18085`. Las pruebas de nucleo se corrieron con un usuario sin privilegios: como root fallan dos que también fallan en main.

Rojo, las pruebas nuevas que solo usan lo que ya existía, sobre `ef18085`:

```
abandonada_no_vuelve_al_reabrir ... FAILED                     left: Some("…0003")   right: None
el_historial_no_cambia_de_etapa_al_cambiar_el_consejo ... FAILED   left: "integracion"   right: "revision-pares"
la_ronda_abierta_sigue_con_su_consejo_aunque_cambie_ajustes ... FAILED   left: (["claude", "deepseek"], …)   right: (["chatgpt", … siete], …)
el_informe_y_la_revision_de_pares_dicen_cuantas_respuestas_hubo ... FAILED   sin «LAS 7 RESPUESTAS:»
los_prompts_dicen_cuantas_respuestas_hay ... FAILED            «Siete sistemas leyeron» con seis revisiones
test result: FAILED. 290 passed; 5 failed; 4 ignored
```

Rojo, lo que no existía (PART-082), quitando cada pieza del código nuevo:

```
el nuevo verificador no queda por pegar      reemplazar_a_un_verificador_no_toca_al_otro ... FAILED
el prompt del integrador no se olvida        reemplazar_al_integrador_deja_su_prompt_por_pegar_… ... FAILED
el informe no lo dice                        las dos anteriores ... FAILED
sin los límites de cada página               quien_puede_entrar_en_cada_puesto ... FAILED
```

Verde:

```
nucleo        test result: ok. 301 passed; 0 failed; 4 ignored
informe-pdf   test result: ok. 15 passed
verificacion  test result: ok. 14 passed; 1 ignored
```

De la revisión independiente salieron cinco correcciones. La primera, con su prueba en rojo antes de corregir (`reemplazar_a_un_verificador_no_vuelve_a_pegar_en_el_otro`: el verificador que ya tenía el prompt daba «por-pegar») y en verde después. Con ella nucleo pasa 302. Las otras tres están en la interfaz y sin prueba propia: reemplazar mientras cargan las páginas de los puestos, aplicar otro consejo durante esa carga y no olvidar lo pegado en un investigador que toma un puesto. La quinta, `pruebainterfaz` en su fase 3, se vio en rojo en el CI:

```
FALLA el cambio se aplica al reabrir: filas [chatgpt,gemini,claude,grok,mistral,muse,kimi,qwen,deepseek]
FALLA el orden arrastrado vale al reabrir: chatgpt,gemini,claude,grok,mistral,muse
```

La prueba esperaba la regla anterior. Ahora abandona la ronda y comprueba que el consejo se aplica en ese momento, sin reabrir.

Las demás comprobaciones: `cargo fmt --check` sin diferencias; clippy de la app para Windows sin avisos; clippy de nucleo en Linux con un aviso anterior a este lote (`i64::from(tm.gmtoff)`, que el CI no ve); `check_names.pl`: 0 places with the former name.

AC 6 de PART-081: buscar la última ronda y su paso, en release, mediana de 15, con copias de una conversación de 182 KB. Es una máquina de la nube, no la de Juan.

| Conversaciones | `ef18085` | esta rama |
|---|---|---|
| 2 | 1,4 ms | 1,9 ms |
| 11 | 5,7 ms | 1,9 ms |
| 51 | 25,3 ms | 2,0 ms |

Con dos conversaciones no hay ganancia: la diferencia, medio milisegundo, puede ser ruido.

## PART-090 a 093 · las mejoras 1, 3, 4, 6, 7 y 8 (lote 7)

Programado en la nube. Las pruebas de la app (pruebaronda, pruebainterfaz y las de `instancia.rs`) corren solo en el CI.

Rojo visto antes de programar, en nucleo: captura a medio escribir, búsqueda declarada, línea ilegible del registro, versión en el informe y las dos de `lista_de_fuentes`. La del archivo del integrador se vio en rojo quitando la pieza y volviéndola a poner.

La revisión independiente encontró dos fallas altas, tres medias y tres bajas; las ocho están corregidas. La de la lista de fuentes, con su prueba en rojo antes de corregir:

```
izquierda: P1|https://www.Ejemplo.org/a/   P2|http://ejemplo.org/a
derecha:   P1,P2|https://www.Ejemplo.org/a/
```

Las de la interfaz tienen tres pruebas nuevas en pruebaronda, en verde en el CI y sin rojo visto: «el aviso de una recaptura es de la etapa de su respuesta», «recapturar el integrador a medio escribir se avisa hasta recapturar» y «la página de un puesto que se está abriendo se espera». No tienen prueba propia: capturar sin ronda a medio escribir y una lectura bajo el umbral con la página escribiendo.

Verde, después de corregir: nucleo sin privilegios de root, 310 pasan, 0 fallan, 4 ignoradas. `cargo fmt --check` sin diferencias. clippy de la app para Windows sin avisos. `check_names.pl`: 0 places with the former name.

CI de `eef3034`: los cinco checks en verde; pruebaronda, `Resultado: 188/188` en debug y en release. Antes fallaron dos pruebas anteriores, por la prueba y no por la app: «avisos al capturar» contaba también los avisos que dejan las pruebas nuevas, y «mostrar los paneles de los operadores» miraba cuál estaba al frente antes de que cargara el primero.

PART-093 contra la versión anterior: pegar la revisión de pares en los siete paneles, mediana y rango de 8 corridas por versión en GitHub Actions (bench/resultados/pegado-93.json).

| Página | | `4334b11` | `eef3034` |
|---|---|---|---|
| Carga al instante | Tiempo | 11,7 s (11,6 a 11,8) | 7,8 s (7,8 a 8,0) |
| | Memoria, pico | 417 MB (414 a 422) | 415 MB (411 a 427) |
| Tarda 2 s y retiene 50 MB | Tiempo | 24,6 s (24,6 a 24,8) | 7,8 s (7,8 a 8,0) |
| | Memoria, pico | 1.322 MB (1.318 a 1.326) | 1.326 MB (1.313 a 1.333) |

Una primera medición se descartó: incluía los 60 s que se espera a la página que la prueba ensucia a propósito. Los 2 s son una espera simulada, sin red ni CPU: con páginas reales, que compiten por las dos, la ganancia puede ser menor. Eso queda para el PC de Juan.

## PART-084, 085 y 086 · la pantalla de inicio (lote 8)

Rojo, quitando cada pieza del código nuevo (`cargo test -p nucleo --lib`, sin privilegios de administrador):

```
sin mirar los dos lados de un intercambio    los_limites_de_cada_pagina_impiden_y_no_se_mueve_nadie ... FAILED
                                             mover_a_ofrece_cada_destino_con_su_motivo ... FAILED
un archivo ilegible leído como vacío         las_distribuciones_se_guardan_se_reemplazan_y_se_borran ... FAILED
soltar también una ronda sin terminar        empezar_otra_solo_suelta_una_ronda_terminada ... FAILED
```

Verde:

```
nucleo        test result: ok. 312 passed; 0 failed; 4 ignored
app           cargo check y clippy para x86_64-pc-windows-msvc, sin avisos
```

La ventana se dibujó y se manejó en Linux, sin Windows ni páginas, con el mismo `ventana.rs` y el dibujante por software de Slint 1.18.1 (letra Inter, estilo fluent):

```
teclado    F4, Tab, Tab, Enter: abre «Mover a…» de ChatGPT; Tab, Enter: «ChatGPT integra. Kimi investiga.»; Enter: vuelve a abrir el menú de ChatGPT
arrastre   soltar chatgpt en integra sobre «kimi»: «ChatGPT integra. Kimi investiga.»
```

Ahí aparecieron dos defectos. El primero ya estaba en `4334b11`:

```
ancho del contenido en una ventana de 420 px     antes 578, con los botones fuera de la vista; ahora 420
Enter en un diálogo abierto por otro             antes no hacía nada, sin foco; ahora cancela
```

La revisión independiente encontró otros seis. El que se pudo reproducir en Linux:

```
soltar ChatGPT sobre el pie de una ventana de 1280x600    antes «ChatGPT verifica. Perplexity investiga.», con Perplexity tapado; ahora no se mueve nadie
```

Los otros cinco salen de leer el código: volver a los puestos mientras se pega la pregunta, navegaciones heredadas de la ronda anterior, «Ronda» al arrancar sin armar la pantalla, el aviso de sesión de a una página, y la confirmación sin decir quién va sin skills en los demás puestos (este, con su prueba del núcleo). Los cuatro primeros están corregidos sin haberlos visto fallar.

Falta, porque solo corre en Windows: `pruebainterfaz` y `pruebaronda` adaptadas a esta pantalla están compiladas y sin ejecutar. Hasta verlas en verde en el CI, las tres casillas siguen sin marcar. Tampoco se probó con las páginas reales.

## PART-087 · las reglas visuales y el rediseño

Rojo, con la ventana anterior (`ae5464a`) y la prueba nueva:

```
los_colores_y_los_tamanos_de_letra_salen_de_las_reglas ... FAILED     11 colores sueltos
```

Verde, con la ventana nueva: `test result: ok. 2 passed; 0 failed`.

Contraste calculado, el menor de cada caso entre el fondo, una caja, el puntero encima y el arrastre:

```
                     claro    oscuro    mínimo
texto secundario      5,23      5,53       4,5
con skills            5,28      5,34       4,5
sin skills            5,42      5,98       4,5
borde de lo elegido   5,45      8,50       3
foco del teclado      3,65      3,53       3
asa                   3,29      4,85       3
```

Dibujada en Linux, en claro y en oscuro, a 1920, 1280, 700 y 400 px: el arrastre, el teclado, el menú, la confirmación y soltar fuera dan lo mismo que antes. Falta: la letra de Windows y las pruebas de la app en el CI.

Revisión independiente, dos fallas corregidas, con el árbol del lector en siete pantallas:

```
textos sueltos que la fila ya dice    antes 0    rediseño 28    corregido 0
«Distribución» con texto al 200 %     la punta tapaba el nombre; ahora dice «Distribución…»
```

CI de `4873cbd` (corrida 53097789650): una falla, en `pruebaronda`, «el logo de la Ayuda mide 320 × 64»: `None`. El texto de la Ayuda, ahora de 760 px de ancho, ocupa más renglones y el logo baja de la ventana, donde el lector no lo ve sin desplazarse:

```
                 ventana de 800    ventana de 4000
antes   y=795    no se ve          320 × 64
ahora   y=958    no se ve          320 × 64
```

El logo no cambió. La prueba alarga la ventana antes de buscarlo, como ya hace `pruebainterfaz` con la Ayuda, y sigue pidiendo lo mismo.

CI de `73e6f02` (corridas 53107882332 y 53107882333): los cinco checks en verde. Con eso quedan marcadas PART-084, 085, 086 y 087.

Puesta al día con main (`0056a20`, PR 6, 7, 9 y 8). El aviso del registro dañado (REG-019) sale en la pantalla de inicio si no hay una ronda en curso, y en la Ronda si la hay. nucleo en la nube: 331 pasan, 0 fallan, 4 ignoradas.
