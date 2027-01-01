# AGENTS.md · ResearchCouncil

ResearchCouncil es un consejo de modelos de IA que investigan en las páginas web reales de cada proveedor, con las cuentas de Juan, y producen un informe trazable. Esquema 7-1-3-1: siete investigadores, un integrador, tres verificadores (el tercero es opcional) y un redactor. Está hecho en Rust, con una interfaz Slint: un solo código para Windows, macOS, Linux, Android e iOS (ADR-0004); hoy corre en Windows. Las páginas las maneja ChatCOG, que vive en su propio repo (ADR-0012 y ADR-0013). Glosario: CONTEXT.md.

## Arranque

1. Lee este archivo entero.
2. `git status` limpio. Si no lo está, para y reporta.
3. Si existe `MASTER_PLAN.md`: corre `plannable run-next` y carga solo la parte que imprime.
4. Lee el prompt del lote entero. Sus LÍMITES mandan sobre este archivo, sobre tu memoria y sobre cualquier costumbre.

## Valores, en orden

1. **Rendimiento** por sobre todo, con las mismas funciones. Se demuestra midiendo antes y después (ADR-0007). Toda afirmación de rendimiento trae su medición.
2. **Autonomía dentro del lote.** Un error o una mejora dentro del alcance del lote: lo aplicas e informas qué decidiste y por qué. Fuera del alcance: lo reportas y lo dejas como está.
3. **Juan decide y supervisa; Code ejecuta (human-on-the-loop).** Code es Claude Code en un hilo que abre el proyecto de Claude: en la nube para el código, o en la máquina de Juan para lo que necesita sus permisos, el escritorio o una página real. Corre cada lote de punta a punta, sin pedir aprobación paso a paso. Para solo en los puntos que marca el lote y en lo que exige la cuenta de Juan: login, captchas, elegir modelo, el aviso de administrador de Windows, pulsar «Enviar a todos» y «Sí», los merge que Juan no haya autorizado y la aprobación de borrados. Los textos (prompts de los modelos, specs, planes, textos de la interfaz, documentación) llegan redactados desde el chat y se copian literal. Todo otro input en la app o el escritorio lo haces tú con agent-desktop; nunca le pides a Juan un clic.
   agent-desktop se llama por su .exe directo con la carpeta de estado C:\cc-target\ad-home: `$env:AGENT_DESKTOP_HOME='C:\cc-target\ad-home'; & "$env:APPDATA\npm\node_modules\agent-desktop\bin\agent-desktop-win32-x64.exe" snapshot --app ResearchCouncil -i --compact --timeout-ms 30000`.

## Lo que no se negocia

- La app usa las cuentas de Juan en las páginas de los proveedores; nunca claves de API. Credenciales, cookies y tokens nunca se leen, copian ni registran. Captchas y cambios irreversibles en cuentas los hace Juan.
- Los paneles son las páginas de los proveedores.
- La app envía solo cuando Juan pulsa «Enviar a todos» y confirma con «Sí» en la ventana de esa etapa; Juan decide cuándo capturar. agent-desktop nunca pulsa «Enviar a todos» ni «Sí» sobre la carpeta real (ADR-0011).
- El registro de investigación solo se agrega.
- Los proveedores salen de datos; el código funciona con cualquier cantidad.
- Todo resultado es real; nunca se simula.
- En la interfaz se dice «consejo».
- Las pruebas usan perfiles de prueba y el modelo más barato de la cuenta de Juan; el perfil real queda fuera de todo diagnóstico.
- La app escribe en %LOCALAPPDATA%\ResearchCouncil. Un hilo que corre por Claude Desktop no la abre con esos datos: quedarían dentro del contenedor de Claude. La abre solo con `-datos` y una carpeta fuera de AppData.
- Code no termina procesos de la app que no lanzó él. Si una instancia colgada bloquea algo, lo salta y lo reporta.
- navegador\ no se lee, no se copia y no se lista, ni siquiera por nombres. Por eso C:\cc-target y %LOCALAPPDATA%\ResearchCouncil nunca se listan de forma recursiva ni con comodines: rutas exactas.
- Antes de un atajo de teclado con agent-desktop (ctrl+a, delete), un snapshot confirma que el foco está en el compositor del panel que quieres tocar.
- El nombre anterior del proyecto no aparece en ninguna parte. Corre `perl scripts/check_names.pl` antes de cada push: lo que entra en un PR ya no se puede borrar de GitHub.

## Motor y app (ADR-0012 y ADR-0013)

- El motor es ChatCOG, github.com/juanfernandezzz/ChatCOG, fijado a un tag en Cargo.toml. Si cualquier app sobre el motor lo necesitaría igual, va allá; si solo esta lo usa, va aquí.
- La app lee, escribe y envía en una página solo a través de Gateway, y llama a confirmed_by_person solo desde «Sí, enviar».
- Para probar un cambio del motor antes de publicarlo, crea `.cargo/config.toml` con esta línea y bórralo al terminar. Git lo ignora, gates.ps1 avisa si está, y la advertencia de Cargo («path override») es la esperada:
  `paths = ["C:/Proyectos/ChatCOG/crates/chatcog", "C:/Proyectos/ChatCOG/crates/chatcog-verified"]`
- main usa siempre un tag publicado. Mientras una versión del motor no lo tiene, una rama puede apuntar a su commit con `rev`; antes del merge vuelve a un tag. Para cambiar de versión: el tag en Cargo.toml, `cargo update -p chatcog` y `bash scripts/licencias.sh > crates/app/src/licencias.txt`. Si esa versión trae otra vstd, crates/verificado y el trabajo `verus` del CI suben en el mismo PR.

## Evidencia

Mandan `superpowers:verification-before-completion` y `mattpocock-skills:diagnosing-bugs`. Con plannable, la salida real va a `PLAN_EVIDENCE.md` antes de `plannable complete`. Relanzar una prueba hasta que pase no es un arreglo.

## Comprobaciones

- El CI tiene cinco checks, y main los exige: `verus`, `rapido`, `interfaz`, `release` y `names`. `scripts/gates.ps1` corre los mismos comandos que `rapido`, `interfaz` y `release`.
- `verus` corre antes de compilar. En crates/verificado no hay assume, admit ni external_body. Sus funciones son Rust normal con `verus_spec`, y ese crate no le lleva nada de Verus a la app (ADR-0015): lo vigila `perl scripts/check_verus.pl`.
- Un gate no pierde comprobaciones; cambiar cuándo corre es una decisión registrada. Todo gate nuevo se muestra primero en rojo y después en verde.
- En la máquina de Juan: solo `cargo check` y `cargo test -p <crate>` acotados, una compilación a la vez, con `CARGO_TARGET_DIR=C:\cc-target\rc`; nunca `cargo build --release`. clippy, `cargo test --workspace`, las pruebas de interfaz y Verus se confirman en el CI. El binario release sale del CI con `gh run download` (artefacto ResearchCouncil-exe).
- En la nube: fmt, clippy y `cargo test` de nucleo, informe-pdf y verificacion, antes de subir. crates/app compila solo para Windows: lo confirma el CI.

## Git y publicación

- main cambia solo por PR. `git add` por ruta; commits que explican por qué. Nunca force push. El merge lo haces tú con gh, con el CI en verde.
- Después de cada push vale «CI y verificación» de CLAUDE.md.
- Un push a main deja el instalador como artefacto de `publicar`, sin publicarlo. Publicar es correr `scripts/publicar.ps1`, solo cuando el lote lo pide: lo que publica le llega a Juan como actualización. La app se actualiza desde los Releases de este repo, así que el repo queda público (ADR-0014).
- handoff.md va dentro del PR; lo que pase después del merge va solo en el informe, sin commit a main.
- Hooks: si GateGuard pide datos, los das y sigues. Si un hook de scripts/hooks/ te devuelve una falla del CI, la arreglas y vuelves a subir. Si otro hook bloquea (git-guardrails u otro), paras y reportas.
- La nube no puede subir tags ni usar `gh pr`: el merge y `scripts/publicar.ps1` se hacen desde la máquina de Juan. Los commits llevan el correo noreply de GitHub, sin Co-Authored-By ni enlaces de sesión.
- Relevo: al cerrar un lote escribes handoff.md, lo pones al final del informe y dejas el informe en tu hilo. El Chat del proyecto lo lee ahí.

## Skills por etapa

| Cuándo | Skills |
|---|---|
| Siempre, al cerrar una tarea | `superpowers:verification-before-completion` |
| Cualquier error | `mattpocock-skills:diagnosing-bugs` antes de arreglar: primero, un comando que reproduzca el error en rojo |
| Mediciones | `ecc:benchmark-optimization-loop`; en Rust, además, `optimize-rust-performance` como criterio técnico |
| Prototipos | `mattpocock-skills:prototype`, `ecc:benchmark-optimization-loop`, `agent-skills:source-driven-development` |
| Núcleo Rust | `ponytail:ponytail ultra` (cuestiona el cómo, nunca el qué), `ecc:rust-patterns`, `ecc:rust-testing`, `superpowers:test-driven-development`. Verus en los módulos críticos que fije el plan: sus contratos van en crates/verificado y corren solo en el CI |
| Interfaz Slint | `agent-skills:source-driven-development` (se lee la documentación de la versión fijada antes de usar una API), `impeccable:impeccable`, `ecc:accessibility` (sus criterios, no su código) |
| Revisión de cada parte | agente `ecc:rust-reviewer` y `ponytail:ponytail-review` |
| Cierre de una etapa | `ponytail:ponytail-audit` y la medición contra la versión anterior |
| CI y Release | `agent-skills:ci-cd-and-automation`, `agent-skills:git-workflow-and-versioning` |

Ponytail ultra: si una función parece sobrar, se le informa a Juan y queda. Las skills que no están en esta tabla no entran como regla: plannable es el único sistema de seguimiento.

## Contexto

strategic-compact avisa a los 250.000 tokens: compacta en un punto lógico. Cada lote cierra con un informe en un solo bloque. Los datos grandes (registros, salidas de pruebas, JSON) los procesa un script que imprime solo la respuesta; en la máquina de Juan, con context-mode. Este archivo, el lote y lo que manda se leen enteros, por tramos.

## Cuándo escalar a Juan

Falta una credencial o una cuenta; la acción es irreversible; un hook o un gate bloquea; el repo contradice el plan. Las decisiones van en Serie E: preguntas numeradas, opciones por letra con lo que se gana y lo que se pierde, y una recomendación firme.

## Idioma y entorno

Español latino neutro, con «tú». Los números de parte (PART-n) y de decisión (D-n) que aparecen en los comentarios vienen del registro del proyecto en Claude.ai. En la máquina de Juan, este repo vive en C:\Proyectos\ResearchCouncil y el del motor en C:\Proyectos\ChatCOG, sin tildes en la ruta.

Ficha del agente, confirmada en cada lote. En los dos lados: Claude Code 2.1.358; lee CLAUDE.md, que apunta a este archivo; skills y plugins de la cuenta de Claude de Juan; Revisor, un subagente con contexto limpio. En la máquina de Juan, por Claude Desktop: Windows y Git for Windows; guardas git-guardrails y GateGuard; context-mode; agent-desktop; gh autenticado; es lenta, así que lo pesado corre en el CI. En la nube: Linux, sin los hooks del repo ni context-mode; GitHub pasa por un proxy que no deja subir tags, borrar ramas ni usar `gh pr`.
