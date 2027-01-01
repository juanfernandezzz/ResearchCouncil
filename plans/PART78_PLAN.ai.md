@PlannablePlan v0.1

ID=PART-078
PH=División · etapa 4 · comprobar el instalador
SCN=SCN-078
OUT=La app abre el instalador de una versión nueva solo si es el que se publicó.
DEP=[]

DICT:
G=goal; CTX=context; C=constraint; F=file; T=task; AC=acceptance; V=verify; DONE=completion; S=stop

G:
- La app abre el instalador de una versión nueva solo si es el que se publicó.

CTX:
- Mejora 9 de la revisión del código, aceptada por Juan el 2026-12-31. Hoy se abre lo que haya quedado en el temporal.

C:
- La huella y el instalador salen del Release de esa versión, no del último.
- Nunca se instala sin el botón (INV-ARR-001).

F:
- scripts/publicar.ps1; crates/nucleo (actualizacion); crates/verificacion (descarga); crates/app (actualizador); openspec

T:
- huella; descarga; carpeta nueva; textos; publicar.ps1.

AC:
1. Con otra huella, el instalador se borra y no se abre.
2. Sin huella, o con una que no son 64 cifras hexadecimales, no se baja el instalador.
3. Con la huella publicada, queda para abrirlo.
4. publicar.ps1 sube sha256.txt al Release.

V:
- La salida en rojo y en verde, en PLAN_EVIDENCE.md.

DONE:
- Cada AC con su salida real; un AC sin toda su evidencia va PARCIAL.

S:
- S1: si para comprobarlo hay que firmar el instalador, paras: es otra decisión de Juan.
