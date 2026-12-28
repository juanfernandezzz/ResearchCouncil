# ADR-0014 · Las descargas, en el repo de la app
Fecha: 2026-12-28 · Estado: aceptada · Decide: Juan; el cómo, Claude · Sustituye: los puntos 4 y 5 de ADR-0013
## Contexto
ADR-0013 dejó las descargas en ResearchCouncil-releases para que este repo pudiera ser privado. Juan decidió que este repo queda público y que todo el trabajo se hace aquí, así que el repo aparte sobra.
## Decisión
1. El instalador y version.txt se publican como Releases de este repo. La app lee el último.
2. publicar.yml sigue armando y probando el instalador sin publicarlo, y lo publica scripts/publicar.ps1. El motivo ya no es el token, que aquí alcanzaría: es que un merge a main no le llegue solo a nadie como actualización.
3. El tag de cada Release apunta al commit que se compiló.
4. La 0.3.2 y las anteriores solo miran ResearchCouncil-releases. La primera versión con este cambio se publica también allá, una sola vez, y ese repo se borra cuando la app instalada ya la tenga.
## Consecuencias
- Si este repo pasa a privado, la app deja de encontrar versiones nuevas: busca sin iniciar sesión.
- Una 0.3.2 que no se haya actualizado antes del borrado se actualiza bajando el instalador a mano.
## Qué la revisaría
Que este repo tenga que ser privado.
