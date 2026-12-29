@PlannablePlan v0.1

ID=PART-077
PH=División · etapa 4 · ícono y pendientes chicos
SCN=SCN-077
OUT=La app, el instalador y el README llevan el ícono que eligió Juan, y las reglas del repo dicen cómo se trabaja desde los hilos del proyecto.
DEP=[]

DICT:
G=goal; CTX=context; C=constraint; F=file; T=task; AC=acceptance; V=verify; DONE=completion; S=stop

G:
- Un ícono que se reconoce a 16 px y no se confunde con el de ChatCOG.

CTX:
- D117. El ícono de Mistral, sin redibujar. Trae dos versiones: la de puntos gruesos va hasta 48 px y en la ventana; la del anillo, desde 58 px y en el logo. Con la app abierta, la barra y el título usan researchcouncil-256.png, no el .ico (Slint 1.18.1): por eso cambia generar.ps1.
- D119. El modo de trabajo nuevo.

C:
- marca/chatcog.svg no cambia. Los 15 archivos de marca/ salen de marca-077.sh, sin tocarlos.

F:
- marca/researchcouncil-*.svg; marca/windows; marca/generar.ps1; Cargo.toml (solo el comentario); datos/prompts/prompt-redactor.ts; crates/nucleo (solo el sha256 de T77-1); crates/app/src/ventana.rs (solo el enlace); README.md (solo los enlaces); AGENTS.md; CLAUDE.md; openspec/specs/datos

T:
- ícono; textos; enlaces; comprobar.

AC:
1. sha256 de marca-077.sh: 5169e8a506a376b65423f5faf9d93d0cb5ed5bf1989cc5035e7a90678c87bdcb; de SHA256SUMS.txt: 9e26481d4b60b51f5bb0e6c4eba19f3bd316f89589da77632686e5278a55f936. Después de `bash /c/cc-target/cog-nace/marca-077/marca-077.sh /c/cc-rc/marca`, `sha256sum -c` da OK en los 15.
2. git diff --stat de marca/ muestra esos 15 y ningún otro.
3. El ejecutable que deja el CI del PR trae el ícono nuevo: extraes el de 32 px y lo comparas con el de marca/windows/researchcouncil.ico.
4. T77-1 a T77-4 aplicados; las pruebas que comparan el prompt del redactor siguen en verde.
5. Caso de falla: con un byte cambiado en una copia de un archivo de marca/, `sha256sum -c` lo señala.

V:
- Las huellas y la salida de las pruebas. La barra de tareas y «Acerca de ResearchCouncil» se miran en el lote 3, con la app abierta.

DONE:
- AC 1 a 5 con su salida real; un AC sin toda su evidencia va PARCIAL.

S:
- S1: si una huella no coincide, no sigues con el ícono: lo reportas y cierras lo demás.
