# Arranque y actualización

Propósito: abrir la app en la carpeta de datos correcta, guiar el primer arranque, retomar la ronda activa y ofrecer la versión nueva del Release sin instalar nunca sola.

> Extraído de la app anterior, hecha en Unity, el 2026-11-07. Las rutas de «Fuente» que no están en este repo son de esa app: valen como historia. Donde un requisito y el código con sus pruebas no coinciden, manda el código, y la diferencia se informa.

## Requisitos

### ARR-001 · Carpeta de datos
- Qué hace: la carpeta de datos es la que da `-datos CARPETA` o, si no, `%LOCALAPPDATA%\ResearchCouncil` en Windows.
- Condición y resultado observable: con `-datos C:\x`, las conversaciones se escriben en `C:\x\conversaciones`.
- Fuente: crates/app/src/main.rs (carpeta de datos)
- Prueba: manual — 1. Abrir `ResearchCouncil.exe -datos <carpeta de prueba>`. 2. Pegar una pregunta. 3. Comprobar el `.jsonl` en `<carpeta de prueba>\conversaciones`.
- Plataforma: ambas

### ARR-002 · Primer arranque guiado
- Qué hace: si no existe `seleccion-proveedores.json`, la app abre Ajustes en modo bienvenida, sin riel ni cajón, hasta que la persona va a la pantalla de inicio (AJU-004); con el archivo, entra a la ronda en curso o, si no hay, a la pantalla de inicio (RON-023), o a la sección pedida por `-seccion`.
- Condición y resultado observable: en una carpeta vacía se ve «Te damos la bienvenida» y las cuentas.
- Fuente: unity/Assets/Interfaz/Aplicacion.cs:128-136 ; unity/Assets/Interfaz/Aplicacion.cs:153-156 ; unity/Assets/Interfaz/Configuracion.cs:58 ; unity/Assets/Interfaz/Configuracion.cs:113-118
- Prueba: manual — 1. Abrir la app con `-datos` apuntando a una carpeta vacía. 2. Comprobar la bienvenida y que no hay riel. 3. Tocar «Ir a la pantalla de inicio» y comprobar que aparece.
- Plataforma: ambas

### ARR-003 · Retomar la ronda activa
- Qué hace: al armar la Ronda, la Puerta restaura la ronda activa del registro sin escribir.
- Condición y resultado observable: tras cerrar y abrir la app a mitad de una ronda, la barra muestra la misma etapa.
- Fuente: unity/Assets/Interfaz/PantallaRonda.cs:188-189 ; motor/Runtime/Puerta.cs:207-240
- Prueba: vector — motor/Tests/PuertaPruebas.cs:605 (LaRondaActivaSeRestauraDelRegistro)
- Plataforma: ambas

### ARR-004 · Specs en caliente
- Qué hace: un `specs.json` válido en la carpeta de datos reemplaza al compilado (D61); si no se puede leer o no es JSON, se usan las compiladas; Ayuda lo dice junto a la versión con « Usa el specs.json de la carpeta de datos (pruebas).».
- Condición y resultado observable: con un `specs.json` válido en la carpeta, Ayuda muestra ese aviso.
- Fuente: unity/Assets/Interfaz/Aplicacion.cs:70-81 ; unity/Assets/Interfaz/Aplicacion.cs:292 ; docs/BLUEPRINT.md:2974-2977
- Prueba: manual — 1. Copiar `packages/providers/src/specs.json` a la carpeta de datos de prueba. 2. Abrir la app y ir a Ayuda. 3. Comprobar el aviso junto a la versión.
- Plataforma: ambas

### ARR-005 · Tope de 60 cuadros por segundo
- Qué hace: la app limita su dibujo a 60 cuadros por segundo (D67).
- Condición y resultado observable: en reposo, ResearchCouncil.exe no gasta casi un núcleo de CPU.
- Fuente: unity/Assets/Interfaz/Aplicacion.cs:68 ; docs/BLUEPRINT.md:3013
- Prueba: manual — 1. Abrir la app con un perfil de prueba y dejarla en reposo 1 minuto. 2. Medir el uso de CPU del proceso tres veces. 3. Compararlo con la línea base.
- Plataforma: ambas

### ARR-006 · Escala física
- Qué hace: 1 px de estilo es 1 dp en Android (160 dpi) y 1 píxel efectivo en Windows (96 dpi al 100 %).
- Condición y resultado observable: con escala de Windows al 150 %, la interfaz se ve al mismo tamaño físico.
- Fuente: unity/Assets/Interfaz/Aplicacion.cs:86-88
- Prueba: manual — 1. Abrir la app con escala de Windows 100 % y luego 150 %. 2. Comprobar que los controles mantienen su tamaño físico.
- Plataforma: ambas

### ARR-007 · Las pruebas nunca usan la carpeta real ni buscan actualización
- Qué hace: con `-pruebaronda` o `-pruebainterfaz`, la app usa páginas locales en vez de los proveedores; con `-autoprueba` no arma la interfaz; la búsqueda de actualización no corre en pruebas ni en capturas.
- Condición y resultado observable: corriendo `-pruebaronda`, no se hace ningún pedido al Release.
- Fuente: unity/Assets/Interfaz/Aplicacion.cs:51-55 ; unity/Assets/Interfaz/Aplicacion.cs:120-126 ; unity/Assets/Interfaz/Aplicacion.cs:165
- Prueba: manual — 1. Correr la app con `-pruebaronda` y una carpeta de prueba. 2. Comprobar con el monitor de recursos que no hay conexión a github.com.
- Plataforma: ambas

### ARR-008 · Buscar versión nueva al abrir
- Qué hace: al abrir, pide `version.txt` del último Release de este repo (ADR-0014) con techo de 15 s; sin red o sin Release no muestra nada; solo ofrece si la publicada es mayor y la local no es una compilación local (0.1.0).
- Condición y resultado observable: aviso «Hay una versión nueva ({v}); tienes la {actual}. Lo capturado queda guardado; antes de actualizar, captura lo que un panel siga generando.» con el botón «Actualizar» (PART-027, E5: el texto anterior prometía que las rondas se conservaban y no decía qué se pierde).
- Fuente: unity/Assets/Interfaz/Actualizador.cs:20 ; unity/Assets/Interfaz/Actualizador.cs:38-55 ; motor/Runtime/Actualizacion.cs:5-13
- Prueba: vector — motor/Tests/ActualizacionPruebas.cs:15 (SoloEsNuevaUnaVersionPublicadaMayor)
- Plataforma: ambas

### ARR-013 · Buscar actualizaciones a pedido
- Qué hace: el botón «Buscar actualizaciones» de Ayuda pide `version.txt` con el mismo techo de 15 s y dice el resultado en una línea bajo el botón: «Buscando actualizaciones…», «Tienes la última versión ({v}).», «No se pudo revisar si hay una versión nueva. Revisa tu conexión e inténtalo otra vez.» (sin red, sin respuesta o con una respuesta que no es una versión) o, en una compilación local, «Esta es una compilación local ({v}): no busca actualizaciones.». Con una versión nueva abre la ventana «Hay una versión nueva» con «Actualizar ahora» y «Más tarde»; el foco inicial y Esc van a «Más tarde», y el texto dice que se pierde la pregunta escrita sin pegar y la respuesta que un panel siga generando sin capturar.
- Condición y resultado observable: buscar nunca instala; solo «Actualizar ahora» descarga e instala (mismo camino que ARR-009). Si ya hay otro diálogo abierto, la versión nueva se ofrece en el aviso de arriba.
- Fuente: PART-027 (D44)
- Prueba: vector — crates/nucleo/src/actualizacion.rs (buscar_actualizaciones_dice_cada_estado); interfaz — crates/app/src/pruebainterfaz.rs (fase 3: la ventana de versión nueva); código — crates/app/src/actualizador.rs (solo_el_boton_instala)
- Plataforma: windows

### ARR-014 · Una sola app por carpeta de datos (PART-091)
- Qué hace: si ya hay una app abierta con la misma carpeta de datos, la segunda trae al frente la ventana de la primera y se cierra. Si en 5 s la primera no muestra una ventana que responda, lo dice en un mensaje. Con otra carpeta (`-datos`) se abren las dos. Las pruebas internas no lo aplican.
- Condición y resultado observable: si la app se cierra de golpe, Windows suelta la marca y la siguiente abre.
- Fuente: mejora 4, aprobada por Juan el 2026-12-31.
- Prueba: automática — crates/app/src/instancia.rs (una_carpeta_la_tiene_una_sola_app_y_se_suelta_al_cerrar) ; crates/app/src/pruebaronda.rs («la ventana se encuentra por su carpeta de datos»). Manual en el PC: abrir la app dos veces.
- Plataforma: windows

### ARR-009 · Instalar la actualización en Windows
- Qué hace: al tocar «Actualizar», baja del Release de esa versión su huella (`sha256.txt`) y después el instalador, a una carpeta nueva del temporal, con barra «Descargando la versión {v}… {p} %». Si el sha256 de lo descargado no es el publicado, lo borra y dice «La actualización descargada no coincide con la publicada, así que no se abrió. Vuelve a intentarlo.» con «Reintentar» (PART-078). Si falta la huella, o la descarga queda incompleta o falla, «No se pudo descargar la actualización. Revisa tu conexión.» con «Reintentar»; si no, «Instalando… la app se reinicia sola.», corre el instalador con /SILENT y cierra la app; si el instalador no abre, «No se pudo abrir el instalador (error {n}).».
- Condición y resultado observable: tras actualizar, la app vuelve a abrirse sola con la versión nueva.
- Límite: la huella está en el mismo Release, así que no protege si alguien entra a la cuenta de GitHub; eso lo cierra firmar el instalador.
- Fuente: unity/Assets/Interfaz/Actualizador.cs:66-117
- Prueba: vector — crates/verificacion/src/descarga.rs (un_instalador_que_no_es_el_publicado_se_borra) ; manual — 1. Instalar una versión anterior en un usuario de prueba. 2. Abrir la app y tocar «Actualizar». 3. Comprobar la barra, el cierre y que reabre con la versión nueva.
- Plataforma: windows

### ARR-010 · Actualización en Android
- Qué hace: en Android, «Actualizar» abre la descarga del `.apk` del Release; la persona confirma la instalación.
- Condición y resultado observable: se abre el navegador del sistema con la descarga de `ResearchCouncil.apk`.
- Fuente: unity/Assets/Interfaz/Actualizador.cs:16 ; unity/Assets/Interfaz/Actualizador.cs:68-72
- Prueba: manual — 1. Instalar una versión anterior en un Android de prueba. 2. Tocar «Actualizar». 3. Comprobar que se abre la descarga del `.apk`.
- Plataforma: android

### ARR-011 · Instalador sin administrador y en español
- Qué hace: el instalador no pide permisos de administrador (puede elegir todos los usuarios), está en español, ofrece «Crear un acceso directo en el escritorio», no usa el reinicio de Inno y, en modo silencioso, relanza la app con los permisos del usuario original (D68).
- Condición y resultado observable: tras una actualización silenciosa, la app corre sin elevación.
- Fuente: instalador/ResearchCouncil.iss:22-33 ; instalador/ResearchCouncil.iss:44-46 ; docs/BLUEPRINT.md:3014
- Prueba: manual — 1. Actualizar desde la app en un usuario de prueba. 2. Abrir el Administrador de tareas, columna «Elevado». 3. Comprobar «No» para ResearchCouncil.exe.
- Plataforma: windows

### ARR-012 · Aviso si falta WebView2
- Qué hace: si el runtime de WebView2 no está (por equipo o por usuario), el instalador avisa «ResearchCouncil necesita Microsoft Edge WebView2 Runtime, que no está en este equipo. Sin él, los paneles no se abren.» y ofrece abrir la página de descarga; la instalación sigue igual.
- Condición y resultado observable: en un equipo sin WebView2 aparece el diálogo con Sí y No.
- Fuente: instalador/ResearchCouncil.iss:48-70
- Prueba: manual — 1. En una máquina virtual sin WebView2, correr el instalador. 2. Comprobar el diálogo y que la instalación termina con cualquiera de las dos respuestas.
- Plataforma: windows

## Invariantes

### INV-ARR-001 · La app nunca instala sola
- Qué nunca pasa: la actualización se instala sin que la persona toque «Actualizar» o «Actualizar ahora». Buscar actualizaciones tampoco instala.
- Fuente: unity/Assets/Interfaz/Actualizador.cs:13-14 ; unity/Assets/Interfaz/Actualizador.cs:35
- Prueba: manual — 1. Abrir una versión anterior con un perfil de prueba. 2. Esperar 5 minutos sin tocar el aviso. 3. Comprobar que la versión no cambió.

### INV-ARR-002 · Una compilación local nunca ofrece actualización
- Qué nunca pasa: una versión con número de compilación 0 (0.1.0) muestra el aviso.
- Fuente: motor/Runtime/Actualizacion.cs:12-13
- Prueba: vector — motor/Tests/ActualizacionPruebas.cs:15 (SoloEsNuevaUnaVersionPublicadaMayor)

## Conflictos

### RESUELTO-ARR-01
Resuelto por Claude el 2026-11-07 con la regla de paridad: manda el comportamiento actual del código; el documento citado está desactualizado.
- docs/BLUEPRINT.md:2633-2637 (D16) rechaza el aviso automático: «sin tienda, nada avisa de una versión nueva».
- unity/Assets/Interfaz/Actualizador.cs:38-55 busca la versión al abrir y muestra el aviso, como dice D59 (docs/BLUEPRINT.md:2962-2966), posterior.
