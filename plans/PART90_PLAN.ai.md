@PlannablePlan v0.1

ID=PART-090
PH=Mejoras de la próxima versión · el informe dice más
SCN=SCN-090
OUT=El informe dice en qué no coinciden los verificadores, con qué versión se armó y qué declaró la persona.
DEP=[PART-081]

DICT:
G=goal; CTX=context; C=constraint; F=file; T=task; AC=acceptance; V=verify; DONE=completion; S=stop

G:
- Que quien lea el informe sepa en qué confiar sin cruzar secciones a mano.

CTX:
- Mejoras 7 y 8. Aprobadas por Juan el 2026-12-31.

C:
- El registro solo se agrega; ningún cambio toca qué se envía ni cuándo.

F:
- crates/nucleo/src/{informe,puerta}.rs; crates/app/src/{interfaz,hilo,pruebaronda}.rs; docs/LIMITACIONES.md; openspec/specs/informe-final

T:
- pruebas en rojo; núcleo; interfaz; documentación.

AC:
1. INF-018 a INF-020 con su prueba en rojo y en verde.
2. docs/LIMITACIONES.md, que el informe ya nombraba, existe.

V:
- nucleo en Linux; crates/app, pruebainterfaz y pruebaronda en el CI.

DONE:
- Cada AC con su salida real en PLAN_EVIDENCE.md.

S:
- S1: nada fuera del lote 7; lo que falte se reporta.
