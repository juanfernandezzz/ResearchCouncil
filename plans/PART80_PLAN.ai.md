@PlannablePlan v0.1

ID=PART-080
PH=División · etapa 4 · respaldar investigaciones
SCN=SCN-080
OUT=Un botón de Ajustes copia las investigaciones a otra carpeta, sin las sesiones de las cuentas.
DEP=[]

DICT:
G=goal; CTX=context; C=constraint; F=file; T=task; AC=acceptance; V=verify; DONE=completion; S=stop

G:
- Un botón de Ajustes copia las investigaciones a otra carpeta, sin las sesiones de las cuentas.

CTX:
- Mejora 5 de la revisión del código, aceptada por Juan el 2026-12-31. Hoy hay que copiar la carpeta entera, que lleva las sesiones.

C:
- Lista cerrada de carpetas: `navegador\` no se abre, no se lista y no se copia.
- Nada se pisa y ningún enlace se sigue.
- Restaurar desde la app no entra.

F:
- crates/nucleo (respaldo, ajustes); crates/app (selector, ventana, interfaz, pruebaronda); openspec

T:
- copia; selector; botón; textos.

AC:
1. El respaldo trae las investigaciones y nada más.
2. Un enlace no se sigue; un archivo que falla se nombra y los demás van.
3. Uno cortado o al que le falta algo queda marcado «(incompleto)».
4. No se guarda dentro de la carpeta de datos ni pisa otro.
5. En Windows, el botón activado por el lector de pantalla deja el respaldo.

V:
- La salida en rojo y en verde, en PLAN_EVIDENCE.md.

DONE:
- Cada AC con su salida real; un AC sin toda su evidencia va PARCIAL.

S:
- S1: si hay que tocar `navegador\`, paras.
