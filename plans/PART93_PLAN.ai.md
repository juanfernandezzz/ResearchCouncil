@PlannablePlan v0.1

ID=PART-093
PH=Mejoras de la próxima versión · abrir a la vez
SCN=SCN-093
OUT=Las conversaciones nuevas se abren a la vez.
DEP=[PART-081]

DICT:
G=goal; CTX=context; C=constraint; F=file; T=task; AC=acceptance; V=verify; DONE=completion; S=stop

G:
- Menos espera al pasar de etapa, con las mismas funciones.

CTX:
- Mejora 1. Aprobadas por Juan el 2026-12-31.

C:
- El registro solo se agrega; ningún cambio toca qué se envía ni cuándo.

F:
- crates/app/src/{interfaz,pruebaronda}.rs; openspec/specs/escritura-compositor

T:
- pruebas en rojo; núcleo; interfaz; documentación.

AC:
1. ESC-021 en verde en el CI, con el tiempo de todo el pegado.
2. El tiempo contra la versión anterior, medido en el CI con la misma prueba.
3. En el PC, con páginas reales: el tiempo y el máximo de memoria, contra la versión anterior.

V:
- nucleo en Linux; crates/app, pruebainterfaz y pruebaronda en el CI.

DONE:
- Cada AC con su salida real en PLAN_EVIDENCE.md.

S:
- S1: nada fuera del lote 7; lo que falte se reporta.
