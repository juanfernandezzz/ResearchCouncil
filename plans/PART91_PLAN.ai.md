@PlannablePlan v0.1

ID=PART-091
PH=Mejoras de la próxima versión · avisar lo que salió mal
SCN=SCN-091
OUT=La app avisa un registro dañado y una captura a medio escribir, y no se abre dos veces sobre la misma carpeta.
DEP=[PART-081]

DICT:
G=goal; CTX=context; C=constraint; F=file; T=task; AC=acceptance; V=verify; DONE=completion; S=stop

G:
- Que nada se pierda en silencio.

CTX:
- Mejoras 3 y 4. Aprobadas por Juan el 2026-12-31.

C:
- El registro solo se agrega; ningún cambio toca qué se envía ni cuándo.

F:
- crates/nucleo/src/{puerta,registro}.rs; crates/app/src/{interfaz,instancia,main,pruebaronda}.rs; openspec/specs/{registro,captura,arranque-actualizacion}

T:
- pruebas en rojo; núcleo; interfaz; documentación.

AC:
1. REG-019, CAP-020 y ARR-014 con su prueba en rojo y en verde.
2. En el PC: abrir la app dos veces trae la primera al frente.
3. En el PC: qué proveedores dejan saber que la página sigue escribiendo.

V:
- nucleo en Linux; crates/app, pruebainterfaz y pruebaronda en el CI.

DONE:
- Cada AC con su salida real en PLAN_EVIDENCE.md.

S:
- S1: nada fuera del lote 7; lo que falte se reporta.
