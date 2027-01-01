# Ronda: etapas, roles 7-1-2-1 y selección de proveedores

Propósito: decidir qué proveedores investigan y cuáles cumplen los roles, y guiar la ronda por sus siete etapas con un único paso siguiente derivado del registro.

> Extraído de la app anterior, hecha en Unity, el 2026-11-07. Las rutas de «Fuente» que no están en este repo son de esa app: valen como historia. Donde un requisito y el código con sus pruebas no coinciden, manda el código, y la diferencia se informa.

## Requisitos

### RON-001 · Diez proveedores conocidos, en orden fijo
- Qué hace: la app conoce diez proveedores en este orden: chatgpt, gemini, claude, grok, mistral, glm, kimi, qwen, deepseek, perplexity. Ese orden rige la configuración y el pool.
- Condición y resultado observable: la lista de Ajustes y la del pool salen en ese orden.
- Fuente: motor/Runtime/Roles.cs:39-40
- Prueba: vector — motor/Tests/RondaPruebas.cs:124 (LosConocidosSonLosDeTypeScript) ; motor/Tests/Referencias.g.cs:364 (Conocidos)
- Plataforma: ambas

### RON-002 · Roles por defecto
- Qué hace: sin selección guardada, el integrador es glm, los verificadores son qwen (1) y deepseek (2) y el redactor es glm.
- Condición y resultado observable: en la primera apertura, la lista de roles muestra glm «Integra y redacta», qwen y deepseek «Verifica».
- RON-002 · Roles por defecto: glm integra y redacta; qwen y deepseek verifican (D38.1, prueba del 2026-11-22).
- Fuente: motor/Runtime/Roles.cs:45-50 ; unity/Assets/Interfaz/PantallaRonda.cs:203-206
- Prueba: vector — motor/Tests/PromptsPruebas.cs:177 (LosRolesPorDefectoSonLosDeLaVersionElectronYCumplenSusReglas) ; motor/Tests/Referencias.g.cs:240 (RolesPorDefecto)
- Plataforma: ambas

### RON-003 · Pool = todos menos los roles
- Qué hace: el pool de investigadores son los conocidos, en su orden, menos integrador, verificadores y redactor; con los roles por defecto quedan siete.
- Condición y resultado observable: con los defectos, el título de la lista dice «Investigación (7)» si están todos cargados.
- Fuente: motor/Runtime/Roles.cs:145-147 ; unity/Assets/Interfaz/PantallaRonda.cs:190-195
- Prueba: vector — motor/Tests/RondaPruebas.cs:166 (ElPoolSonTodosMenosLosRoles) ; motor/Tests/RondaPruebas.cs:178 (ConLosRolesPorDefectoElPoolSigueEnSiete) ; motor/Tests/Referencias.g.cs:404 (Pooles)
- Plataforma: ambas

### RON-004 · La pregunta va solo a los investigadores cargados
- Qué hace: los investigadores de la ronda son el pool filtrado por los proveedores marcados; la pregunta nunca va a los roles (historia 26).
- Condición y resultado observable: al pegar la pregunta, los paneles de integrador, verificadores y redactor no la reciben.
- Fuente: unity/Assets/Interfaz/PantallaRonda.cs:186-188
- Prueba: manual — 1. Abrir la app con roles por defecto. 2. Escribir una pregunta y tocar «Pegar la pregunta aquí». 3. Abrir el panel de deepseek, glm y qwen y comprobar que su compositor está vacío.
- Plataforma: ambas

### RON-005 · Lectura de la selección guardada
- Qué hace: lee `seleccion-proveedores.json` de la carpeta de datos (nunca del registro); si falta, es ilegible o no marca ningún conocido, se cargan los diez. Cada rol cae a su defecto si falta o no es conocido; si integrador y verificadores coinciden vuelven todos los defectos; un redactor ausente o igual a un verificador pasa a ser el integrador; el campo viejo `verificador` (antes de D62) cuenta como verificador 1.
- Condición y resultado observable: un archivo con `"verificador": "kimi"` y sin `verificador1` deja a kimi como verificador 1.
- Fuente: motor/Runtime/Roles.cs:42-43 ; motor/Runtime/Roles.cs:73-112 ; unity/Assets/Interfaz/PantallaRonda.cs:175-186
- Prueba: vector — motor/Tests/RondaPruebas.cs:100 (LaSeleccionYLosRolesSeLeenComoEnTypeScript) ; motor/Tests/Referencias.g.cs:367 (Selecciones)
- Plataforma: ambas

### RON-006 · Validación al guardar la selección
- Qué hace: impide guardar con estos mensajes literales, en este orden: «Tienes que marcar al menos un proveedor.», «Los dos verificadores tienen que ser proveedores distintos.», «El integrador y los verificadores tienen que ser proveedores distintos.», «El integrador y los verificadores tienen que estar entre los proveedores cargados.», «El redactor y los verificadores tienen que ser proveedores distintos.», «El redactor tiene que estar entre los proveedores cargados.».
- Condición y resultado observable: con glm como verificador 1 y 2, Guardar muestra el segundo mensaje y no escribe el archivo.
- Fuente: motor/Runtime/Roles.cs:52-57 ; motor/Runtime/Roles.cs:115-125
- Prueba: vector — motor/Tests/RondaPruebas.cs:113 (LaSeleccionSeValidaComoEnTypeScript)
- Plataforma: ambas

### RON-007 · Formato del archivo de selección
- Qué hace: guarda `proveedores` (en el orden de los conocidos), `integrador`, `verificador1`, `verificador2`, `redactor` y `guardadoEn`, con sangría de dos espacios y saltos LF.
- Condición y resultado observable: el archivo escrito coincide con el que escribía la versión TypeScript y se lee igual al reabrir.
- Fuente: motor/Runtime/Roles.cs:128-143
- Prueba: vector — motor/Tests/RondaPruebas.cs:147 (LaSeleccionSeEscribeConElFormatoDeTypeScript) ; motor/Tests/RondaPruebas.cs:128 (LaSeleccionGuardadaSeLeeIgualAlReabrir) ; motor/Tests/Referencias.g.cs:389 (Guardados)
- Plataforma: ambas

### RON-008 · Proveedores de cada etapa de rol
- Qué hace: en integración trabaja el integrador; en verificación, los dos verificadores; en redacción e informe, el redactor; en las etapas de investigadores, ningún rol.
- Condición y resultado observable: al entrar en verificación se muestran los paneles de glm y qwen.
- Fuente: motor/Runtime/Roles.cs:22-29
- Prueba: nueva — `DeLaEtapa` para cada una de las siete etapas con roles por defecto.
- Plataforma: ambas

### RON-009 · Siete etapas
- Qué hace: la ronda pasa por pregunta, investigación, revisión de pares, integración, verificación, redacción e informe; la etapa sale de los hechos.
- Condición y resultado observable: la barra muestra «{Etapa} · {i} de 7».
- Fuente: unity/Assets/Interfaz/PantallaRonda.cs:30-31 ; unity/Assets/Interfaz/PantallaRonda.cs:437 ; motor/Runtime/Dominio.cs:63-72
- Prueba: vector — motor/Tests/DominioPruebas.cs:41 (LaEtapaSaleDeLosHechosYCuentaOperadoresDistintos)
- Plataforma: ambas

### RON-010 · Un único paso siguiente
- Qué hace: el paso siguiente sale del registro y de lo pegado en la sesión, nunca de la interfaz. Textos: «Pegar la pregunta en los paneles», «Capturar los que terminaron», «Declarar la pregunta de esta ronda», «Pegar la revisión de pares en los paneles», «Pegar el prompt del integrador», «Capturar el informe del integrador», «Pegar el prompt del verificador», «Capturar la verificación», «Pegar el prompt y el archivo del redactor», «Capturar la respuesta del redactor», «Armar el informe», «Abrir carpeta».
- Condición y resultado observable: con todas las respuestas del pool capturadas sin error y una pregunta válida, el paso es «Pegar la revisión de pares en los paneles»; si falta la pregunta válida, «Declarar la pregunta de esta ronda».
- Fuente: motor/Runtime/Puerta.cs:1251-1286
- Prueba: vector — motor/Tests/PuertaPruebas.cs:142 (UnaRondaEnteraDejaLosMismosHechosQueElTypeScript)
- Plataforma: ambas

### RON-011 · Una captura con error no cuenta para avanzar
- Qué hace: en investigación solo cuentan las respuestas sin error; una captura con error no cierra la investigación.
- Condición y resultado observable: con un panel en error, el paso sigue en «Capturar los que terminaron».
- Fuente: motor/Runtime/Puerta.cs:1262-1264
- Prueba: vector — motor/Tests/PuertaPruebas.cs:74 (UnaCapturaConErrorNoCierraLaInvestigacion)
- Plataforma: ambas

### RON-012 · Recordatorio por etapa
- Qué hace: cada paso trae el recordatorio literal de su etapa, por ejemplo en investigación «En cada panel, activa la búsqueda web o la investigación profunda del proveedor, revisa y envía tú. Antes de capturar, abre el panel de fuentes.» y en verificación «En el panel de cada verificador, activa la búsqueda web y el razonamiento, no la investigación profunda (devuelve un informe, no las líneas que pide el prompt); revisa y envía tú.».
- Condición y resultado observable: el texto de «Qué hago yo» cambia con la etapa y coincide con el literal.
- Fuente: motor/Runtime/Puerta.cs:1239-1249
- Prueba: nueva — comparar `PasoSiguiente().Recordatorio` en cada etapa con los siete literales.
- Plataforma: ambas

### RON-013 · Pregunta válida y pregunta efectiva
- Qué hace: una pregunta es válida si no está vacía, no empieza con «(» y no contiene «capturado sin ronda de envio»; la efectiva es la de la ronda si es válida, si no la última declarada válida.
- Condición y resultado observable: una ronda abierta capturando sin pegar usa la pregunta que se declare después.
- Fuente: motor/Runtime/Dominio.cs:38-56
- Prueba: vector — motor/Tests/DominioPruebas.cs:52 (LaPreguntaEfectivaRechazaElMarcadorYUsaLaUltimaDeclarada) ; motor/Tests/Referencias.g.cs:672 (PreguntasEfectivas) ; motor/Tests/Referencias.g.cs:680 (PreguntasValidas)
- Plataforma: ambas

### RON-014 · Declarar la pregunta exige ronda abierta
- Qué hace: declarar la pregunta escribe un hecho PreguntaDeclarada; sin ronda abierta se niega.
- Condición y resultado observable: sin ronda, declarar lanza error y no escribe.
- Fuente: motor/Runtime/Puerta.cs:850-856
- Prueba: vector — motor/Tests/PuertaPruebas.cs:597 (DeclararSinRondaAbiertaSeNiega)
- Plataforma: ambas

### RON-015 · Nombre visible del proveedor
- Qué hace: el nombre visible sale de una tabla de nombres; un id sin entrada se muestra con la inicial en mayúscula.
- Condición y resultado observable: «perplexity» se muestra como «Perplexity».
- Fuente: motor/Runtime/Dominio.cs:16-28
- Prueba: nueva — `NombreProveedor` para los diez conocidos.
- Plataforma: ambas

### RON-016 · Diálogo para declarar la pregunta
- Qué hace: desde el paso «Declarar la pregunta de esta ronda» o desde el menú Ronda, abre el diálogo «Declarar la pregunta de esta ronda» con el texto «Las respuestas se capturaron sin pegar la pregunta con la app. Escribe la pregunta que hiciste: queda en el registro junto a la ronda, sin reescribirla.», un campo y el botón «Declarar». Con el campo vacío o en blanco no escribe y dice «La pregunta declarada no puede quedar vacía.» como problema; si no, declara y dice «Pregunta declarada.».
- Condición y resultado observable: tras capturar sin pegar y declarar «Pregunta escrita a mano en cada página», el registro tiene PreguntaDeclarada con ese texto y la barra pasa a «Revisión de pares · 3 de 7».
- Fuente: unity/Assets/Interfaz/PantallaRonda.cs:600-602 ; unity/Assets/Interfaz/PantallaRonda.cs:793-808 ; unity/Assets/Interfaz/PantallaRonda.cs:1386-1387
- Prueba: vector — unity/Assets/Interfaz/PruebaRonda.cs:262-280 («declarar la pregunta»)
- Plataforma: ambas

### RON-017 · Diálogo para abandonar la ronda
- Qué hace: «Abandonar la ronda» abre el diálogo con ese título, el texto «La ronda queda en el registro y en el Historial. Vuelves a la pantalla de inicio. No se puede retomar.» y el botón «Abandonar la ronda»; al aceptar, abandona (REG-016), olvida las navegaciones guardadas al capturar, vuelve a la pantalla de inicio (RON-023) y dice «Ronda abandonada. Queda en el Historial.».
- Condición y resultado observable: tras aceptar se ve la pantalla de inicio y el archivo del registro tiene una línea más, la del cierre.
- Fuente: unity/Assets/Interfaz/PantallaRonda.cs:810-821 ; unity/Assets/Interfaz/PantallaRonda.cs:1390-1391
- Prueba: vector — unity/Assets/Interfaz/PruebaRonda.cs:253-260 («abandonar la ronda»)
- Plataforma: ambas

## Invariantes

### RON-018 · Cualquier proveedor en cualquier lugar que su página permita (PART-084)
- Qué hace: no hay clases de proveedores: cualquiera puede investigar, integrar, verificar o redactar. Los límites salen de cómo es su página (RON-022): nadie con tope de caracteres por mensaje toma un puesto, nadie que no reciba archivos integra ni redacta, y nadie con tope de tamaño de archivo redacta. Los investigadores por defecto son chatgpt, gemini, claude, grok, mistral, muse y consensus. Si un investigador guardado ya no existe, su lugar lo toma el primero de los de defecto que no esté en uso (PART-055, PART-075).
- Condición y resultado observable: Claude puede integrar y Kimi investigar; Consensus no puede integrar, y la app dice por qué.
- Fuente: decisión 2A de Juan, 2026-12-31 ; ADR-0017 ; crates/nucleo/src/inicio.rs (impedimento) ; crates/nucleo/src/ronda.rs (INVESTIGADORES_POR_DEFECTO)
- Prueba: automática — nucleo (cada_movimiento_de_la_tabla y las que siguen) y pruebainterfaz («un puesto que no se puede dar dice por qué y no mueve a nadie»)
- Plataforma: ambas

### RON-019 · Verificador 3 opcional
- Qué hace: el consejo tiene un tercer verificador opcional: «Ninguno» o un operador, Perplexity por defecto. Se guarda como `verificador3` después de `verificador2`; `""` es «Ninguno». Si falta en el archivo o no es conocido, toma el defecto si no choca con otro rol, y si no, «Ninguno»; un verificador 3 guardado que choca devuelve todos los defectos; un redactor igual a cualquiera de los tres pasa a ser el integrador. Al guardar, los verificadores tienen que ser distintos entre sí («Los verificadores tienen que ser proveedores distintos.»), del integrador y del redactor. En verificación trabajan los dos o los tres; reemplaza en esto a RON-005, RON-006, RON-007 y RON-008 (PART-056).
- Condición y resultado observable: con «Ninguno», «Prompt pegado en GLM y Qwen. Revísalo y envíalo.» y tres paneles en el recorrido; con Perplexity, «Prompt pegado en GLM, Qwen y Perplexity. Revísalo y envíalo.» y cuatro.
- Fuente: crates/nucleo/src/ronda.rs (RolesElegidos, verificadores, validar_consejo, guardar)
- Prueba: `ronda_el_verificador_3_es_opcional_y_va_en_su_lugar` (crates/nucleo) ; pruebaronda «pegar en los tres verificadores» y el grupo «ronda con «Ninguno» de verificador 3»
- Plataforma: ambas

### RON-020 · Seguir sin un investigador (PART-076)
- Qué hace: «Ronda…» → «Seguir sin un investigador…» saca a uno de los que falta capturar, en la investigación o en la revisión de pares, y la ronda sigue con los demás. Escribe un hecho «retiro» con la ronda, el proveedor, la etapa y la hora. Si ya había respondido, su respuesta sigue en la revisión de pares, en la integración y en el informe; solo deja de esperarse su revisión. Si no había respondido, queda fuera de todo. Los códigos P de la ronda no cambian. Nunca quedan menos de dos investigadores con respuesta.
- Condición y resultado observable: con siete investigaciones y seis revisiones capturadas, seguir sin el séptimo deja el paso en «Pegar el prompt del integrador», y la tabla de hallazgos conserva los mismos P. Al cerrar y abrir la app, sigue fuera.
- Fuente: ronda real del 2026-12-27, detenida porque un proveedor dejó de responder (D110, D113).
- Prueba: automática — nucleo y pruebaronda.
- Plataforma: ambas

### RON-021 · Cada ronda con su consejo (PART-081)
- Qué hace: la ronda guarda al abrirse su flujo, sus etapas, sus investigadores y quién ocupa cada puesto, y sigue con ellos aunque se elijan otros o se reabra la app. Los puestos de la pantalla de inicio se aplican sin reabrir la app, al confirmar la ronda siguiente (RON-023). «Ronda nueva con las respuestas copiadas» conserva el consejo de la ronda que copia. Una ronda anterior a esta parte no trae esos campos: es Investigación completa y sigue con el consejo de Ajustes, como antes.
- Condición y resultado observable: con una ronda abierta, elegir otros puestos no cambia sus paneles; al abandonarla y empezar otra, los paneles son los nuevos.
- Fuente: ADR-0016
- Prueba: automática — nucleo (la_ronda_abierta_sigue_con_su_consejo_aunque_cambie_ajustes, una_ronda_de_la_0_3_5_se_restaura_igual) y pruebaronda
- Plataforma: ambas

### RON-022 · Reemplazar en un puesto (PART-082)
- Qué hace: «Ronda…» → «Reemplazar a quien falla en un puesto…» cambia al integrador, a un verificador o al redactor mientras ese puesto no tenga su respuesta capturada, o sigue sin un verificador si queda otro. Escribe un hecho `reemplazo` con la ronda, el puesto, quién sale, quién entra, el motivo si la app lo vio y la hora. Quien sale deja solo ese puesto; quien entra conserva su respuesta y su P. Puede entrar cualquiera que no haya quedado fuera de la ronda, con tres límites que salen de los datos: nadie con tope de caracteres por mensaje, nadie que no reciba archivos para integrar o redactar, y nadie con tope de tamaño de archivo para redactar. Quien verifica no integra ni redacta. El prompt del puesto queda por pegar; al verificador que ya lo tenía, según el registro, no se le vuelve a pegar, tampoco con la app reabierta.
- Condición y resultado observable: con un verificador capturado y el otro caído, entra un tercero, se pega solo en él y, capturado, la ronda pasa a la redacción. El informe lo dice al final de «Condiciones de la ronda» (INF-017).
- Fuente: mejora 2, aprobada por Juan el 2026-12-31 ; ADR-0016
- Prueba: automática — nucleo (reemplazar_al_integrador…, reemplazar_a_un_verificador…, quien_puede_entrar_en_cada_puesto) y pruebaronda
- Plataforma: ambas

### RON-023 · Pantalla de inicio (PART-085, PART-086)
- Qué hace: sin una ronda en curso, la app abre en la pantalla de inicio y no abre ninguna página. Muestra el flujo elegido (hoy uno, «Investigación completa»), la distribución y quién hace qué: «Investigan», «Integra», «Verifican», «Redacta» y «No participan». «Empezar con Investigación completa» abre un resumen con los puestos, los mensajes en total, las sesiones y los avisos; nada empieza hasta «Sí, empezar», y nada se envía. Si falta un puesto, el botón está apagado y dice cuál. Al empezar se abren las páginas; si alguna no muestra dónde escribir, la app lo avisa y no frena. Con una ronda en curso se entra directo a ella. «Ronda…» ofrece «Volver a los puestos» antes de pegar la pregunta y «Empezar otra ronda» con el informe armado; entre medio está apagado. Con una ronda terminada, «Ver la última ronda» vuelve a ella.
- Condición y resultado observable: al reabrir después de abandonar o terminar una ronda se ve la pantalla de inicio, con los puestos de la última vez y ninguna página abierta.
- Fuente: propuesta de los flujos, aprobada por Juan el 2026-12-31 ; ADR-0017
- Prueba: automática — nucleo (empezar_otra_solo_suelta_una_ronda_terminada, inicio) ; pruebainterfaz, las tres fases ; pruebaronda («con el informe armado, se va a la pantalla de inicio y se vuelve a ver la última ronda», «con la ronda en curso no se puede empezar otra»)
- Plataforma: ambas

### RON-024 · Mover a un proveedor (PART-084, PART-085)
- Qué hace: se arrastra a otro lugar o se usa su botón «Mover a…», que ofrece lo mismo con el teclado y con el lector. En un puesto ocupado, los dos se intercambian en un solo paso. En «Investigan» y «Verifican» se suma mientras haya lugar (siete y tres) y, si está lleno, se intercambia con quien quedó debajo. Quien integra puede además redactar. Si uno de los dos no puede tomar el lugar que le toca, no se mueve nadie y la app dice por qué. Soltar donde no se ve ningún lugar no mueve a nadie. Después de mover con el teclado, el foco sigue al proveedor.
- Condición y resultado observable: soltar a ChatGPT sobre Kimi deja «ChatGPT integra. Kimi investiga.» y siguen siendo siete los que investigan.
- Fuente: propuesta de los flujos, sección 4 ; crates/nucleo/src/inicio.rs (mover, al_soltar, destinos)
- Prueba: automática — nucleo (inicio) y pruebainterfaz («arrastrar a un proveedor sobre otro…», «con el teclado, «Mover a…» hace lo mismo…»)
- Plataforma: ambas

### RON-025 · Distribuciones con nombre (PART-084, PART-085)
- Qué hace: «Guardar como…» guarda los puestos con un nombre de hasta 40 caracteres en `distribuciones.json`, dentro de la carpeta de datos. «Distribución: {nombre}» elige una o borra una propia. «Recomendada» existe siempre y no se cambia. Reemplazar una del mismo nombre y borrar piden confirmación. La primera vez, lo elegido en Ajustes hasta la 0.3.5 queda como «La que usabas», si no era la recomendada. Un archivo que no se puede leer no se sobrescribe. Si una nombra a un proveedor que ya no está, su puesto queda vacío y se dice.
- Condición y resultado observable: guardar, volver a «Recomendada» y elegir la guardada trae los mismos puestos.
- Fuente: propuesta de los flujos, sección 3 ; crates/nucleo/src/inicio.rs
- Prueba: automática — nucleo (inicio) y pruebainterfaz («una distribución se guarda con nombre y se vuelve a usar», «reemplazar una distribución se pregunta…»)
- Plataforma: ambas

### RON-026 · Marca de skills (PART-084, PART-085)
- Qué hace: cada proveedor lleva color, ícono y texto: «Con skills», «Sin skills» o «Skills sin comprobar», según `skills` en datos/proveedores.json. Dice si su página permite skills, no cuáles hay instaladas. El resumen avisa quién investigará sin research-protocol y quién va sin skills en los demás puestos.
- Condición y resultado observable: GLM, Qwen, DeepSeek, Perplexity y Consensus dicen «Sin skills»; los otros siete, «Con skills».
- Fuente: dato de Juan, 2026-12-31, que pidió no comprobarlo
- Prueba: automática — nucleo (cada_proveedor_del_motor_tiene_sus_terminos_y_su_marca_de_skills) y pruebainterfaz («cada proveedor dice si es con skills o sin skills»)
- Plataforma: ambas

### INV-RON-001 · Al empezar, quien tiene un puesto nunca investiga
- Qué nunca pasa: una ronda empieza con el integrador, un verificador o el redactor entre los investigadores. Dentro de una ronda, un investigador puede tomar un puesto que quedó vacante (RON-022).
- Fuente: motor/Runtime/Roles.cs:146-147
- Prueba: vector — motor/Tests/RondaPruebas.cs:166 (ElPoolSonTodosMenosLosRoles)

### INV-RON-002 · Los dos verificadores nunca son el mismo proveedor ni el integrador
- Qué nunca pasa: se guarda o se usa una selección con verificadores iguales o con el integrador como verificador.
- Fuente: motor/Runtime/Roles.cs:118-120 ; motor/Runtime/Roles.cs:107
- Prueba: vector — motor/Tests/RondaPruebas.cs:113 (LaSeleccionSeValidaComoEnTypeScript)

### INV-RON-003 · El paso nunca sale de la interfaz
- Qué nunca pasa: la pantalla decide el paso siguiente por su cuenta; siempre lo pide a la Puerta.
- Fuente: motor/Runtime/Puerta.cs:1254-1255
- Prueba: vector — motor/Tests/PuertaPruebas.cs:142 (UnaRondaEnteraDejaLosMismosHechosQueElTypeScript)

## Conflictos

### RESUELTO-RON-01
Resuelto por Claude el 2026-11-07 con la regla de paridad: manda el comportamiento actual del código; el documento citado está desactualizado.
- PRODUCT.md:27-28 dice que el consejo tiene «un integrador, un verificador y un redactor».
- motor/Runtime/Roles.cs:46-48 y motor/Runtime/Roles.cs:22-23 tienen dos verificadores (D62).

### RESUELTO-RON-02
Resuelto por Claude el 2026-11-07 con la regla de paridad: manda el comportamiento actual del código; el documento citado está desactualizado.
- docs/FASE6-SPEC.md:80 y docs/FASE6-SPEC.md:87 (historias 4 y 6) piden un solo verificador, GLM por defecto.
- motor/Runtime/Roles.cs:46-48 usa glm y qwen como verificadores 1 y 2.

### RESUELTO-RON-03
Resuelto por Claude el 2026-11-07 con la regla de paridad: manda el comportamiento actual del código; el documento citado está desactualizado.
- PRODUCT.md:47 dice «Hay nueve proveedores; un consejo usa siete.».
- motor/Runtime/Roles.cs:40 conoce diez proveedores (incluye perplexity).
