@PlannablePlan v0.1

ID=PART-092
PH=Mejoras de la próxima versión · las fuentes de cada respuesta
SCN=SCN-092
OUT=El integrador sabe qué fuentes comparten las respuestas.
DEP=[PART-081]

DICT:
G=goal; CTX=context; C=constraint; F=file; T=task; AC=acceptance; V=verify; DONE=completion; S=stop

G:
- Que «coinciden» no se lea como «llegaron por caminos distintos».

CTX:
- Mejora 6. Aprobadas por Juan el 2026-12-31.

C:
- El registro solo se agrega; ningún cambio toca qué se envía ni cuándo.

F:
- datos/prompts/prompt-integrador.ts; crates/nucleo/src/{revision_pares,puerta,datos}.rs; openspec/specs/{integrador,datos}

T:
- pruebas en rojo; núcleo; interfaz; documentación.

AC:
1. INT-011 con sus pruebas en rojo y en verde.
2. Juan aprueba el texto nuevo del prompt.

V:
- nucleo en Linux; crates/app, pruebainterfaz y pruebaronda en el CI.

DONE:
- Cada AC con su salida real en PLAN_EVIDENCE.md.

S:
- S1: nada fuera del lote 7; lo que falte se reporta.
