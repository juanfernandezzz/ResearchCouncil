@PlannablePlan v0.1

ID=PART-081
PH=Flujos elegibles · parte 1, la base · el consejo de cada ronda
SCN=SCN-081
OUT=Cada ronda guarda con qué consejo se abrió y cómo terminó, y un consejo nuevo se aplica sin reabrir la app.
DEP=[]

DICT:
G=goal; CTX=context; C=constraint; F=file; T=task; AC=acceptance; V=verify; DONE=completion; S=stop

G:
- Que cambiar el consejo no exija reabrir la app ni cambie las rondas que ya existen.

CTX:
- Hoy la ronda toma su consejo de Ajustes: por eso el Historial se equivoca al cambiarlo y una ronda abandonada vuelve al reabrir. ADR-0016.

C:
- El registro solo se agrega. Una ronda de la 0.3.5 sigue como estaba.

F:
- crates/nucleo/src/{registro,ronda,puerta,ajustes}.rs; crates/app/src/{interfaz,ventana,pruebainterfaz,pruebaronda}.rs; openspec/specs/{registro,ronda,ajustes}; docs/adr/0016; CONTEXT.md

T:
- pruebas en rojo; núcleo; interfaz; documentación.

AC:
1. Reabierta la app con otro consejo en Ajustes, la ronda abierta sigue con el suyo: mismos paneles, etapa y paso.
2. Una ronda escrita por la 0.3.5 se restaura con la misma etapa, paso y estados.
3. El Historial no cambia la etapa de una ronda al cambiar el consejo.
4. Una ronda abandonada no vuelve; si el cierre no se puede escribir, no se abandona.
5. Un consejo guardado se aplica al abandonar la ronda, sin reabrir la app.
6. Buscar la última ronda no tarda más con más historial. Medido contra ef18085.

V:
- nucleo, informe-pdf y verificacion en Linux; pruebainterfaz y pruebaronda en el CI.

DONE:
- Cada AC con su salida real en PLAN_EVIDENCE.md.

S:
- S1: nada fuera del lote 6; lo que falte se reporta.
