# ADR-0013 · El motor y las descargas, en sus propios repos
Fecha: 2026-12-23 · Estado: aceptada; los puntos 4 y 5 los sustituye ADR-0014 · Decide: Juan; el cómo, Claude
## Contexto
ChatCOG es la base de más de una app, así que vive en su repo, con sus versiones. Además, Juan quiere que el repo de la app pueda ser privado, y la app busca sus actualizaciones sin iniciar sesión.
## Decisión
1. El motor es una dependencia de Cargo por git, fijada a un tag, en `[workspace.dependencies]`. Cargo.lock guarda el commit de ese tag, y el CI compila lo que dice Cargo.lock.
2. Para probar un cambio del motor antes de publicarlo, `.cargo/config.toml` apunta a la copia local con `paths`. Git ignora ese archivo y el CI falla si alguien lo sube. No se usa `[patch]`: cambia Cargo.lock.
3. Este repo y ChatCOG fijan la misma versión de vstd: con versiones distintas, Cargo no resuelve. Se suben juntas.
4. Las descargas viven en juanfernandezzz/ResearchCouncil-releases, un repo público que tiene solo el instalador, version.txt y un README. La app lee su último Release.
5. publicar.yml arma y prueba el instalador, pero no publica: el token de Actions no puede escribir en otro repo, y guardar aquí uno que pueda sería una credencial más que cuidar. Lo publica scripts/publicar.ps1, con el gh de quien lo corre.
## Consecuencias
- Un cambio en main no llega a la app instalada hasta que alguien corre el script.
- Si el repo del motor pasa a privado, el CI de este repo necesita permiso para leerlo. Se resuelve antes de cambiarlo.
## Qué la revisaría
Que Cargo convierta en error su advertencia sobre `paths` (lo anuncia), o que GitHub permita que una corrida publique en otro repo de la misma cuenta sin un token guardado.
