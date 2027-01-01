@PlannablePlan v0.1

ID=PART-079
PH=División · etapa 4 · informe más rápido
SCN=SCN-079
OUT=La carpeta del informe se arma en menos tiempo, con los mismos archivos y mensajes.
DEP=[]

DICT:
G=goal; CTX=context; C=constraint; F=file; T=task; AC=acceptance; V=verify; DONE=completion; S=stop

G:
- La carpeta del informe se arma en menos tiempo, con los mismos archivos y mensajes.

CTX:
- Mejora 10 de la revisión del código, aceptada por Juan el 2026-12-31. Hoy los PDF van de a uno, y las URL de cada verificador esperan a las del anterior.

C:
- El registro y los mensajes salen en el mismo orden.
- 20 URL por verificación y 10 s cada una, como antes.

F:
- crates/informe-pdf; crates/nucleo (puerta); openspec

T:
- temporal con contador; PDF a la vez; URL juntas; medir.

AC:
1. Dos PDF a la vez en una carpeta no se estorban.
2. Con PDF que fallan, el mensaje y la nota FALTAN salen en el orden de siempre.
3. Las URL de dos verificadores se piden juntas; la repetida, una vez; los hechos, uno por verificación y en su orden.
4. Mediana y rango contra `ef18085`, cinco corridas o más por variante.

V:
- La salida en rojo y en verde, en PLAN_EVIDENCE.md.

DONE:
- Cada AC con su salida real; un AC sin toda su evidencia va PARCIAL.

S:
- S1: si no baja el tiempo, no entra.
