@PlannablePlan v0.1

ID=PART-086
PH=Flujos elegibles · parte 2, la pantalla de inicio · empezar
SCN=SCN-086
OUT=Una ronda empieza cuando la persona confirma el resumen, y sin una en curso no se abre ninguna página.
DEP=[PART-081]

DICT:
G=goal; CTX=context; C=constraint; F=file; T=task; AC=acceptance; V=verify; DONE=completion; S=stop

G:
- Una ronda empieza cuando la persona confirma el resumen, y sin una en curso no se abre ninguna página.

CTX:
- Diseño de los flujos, versión 3, secciones 3 y 4; ADR-0017.

C:
- Los textos son los del lote 8. Contraste no se muestra.

F:
- crates/app/src/{interfaz,ventana,pruebainterfaz,pruebaronda}.rs; crates/nucleo/src/{puerta,ronda}.rs; openspec/specs/{ronda,ajustes,datos,interfaz,arranque-actualizacion,pruebas-internas}

T:
- pruebas en rojo; código; documentación.

AC:
1. Al abrir sin una ronda en curso se ve la pantalla de inicio y hay cero páginas abiertas; con una en curso, se entra a ella.
2. «Volver» no empieza nada; «Sí, empezar» lleva a la Ronda con esos puestos.
3. Abandonar vuelve a la pantalla de inicio; con el informe armado se puede empezar otra y volver a ver la última.
4. Con la ronda en curso no se puede empezar otra sin abandonarla.

V:
- nucleo en Linux; pruebainterfaz y pruebaronda en el CI.

DONE:
- Cada AC con su salida real en PLAN_EVIDENCE.md.

S:
- S1: nada fuera del lote 8; lo que falte se reporta.
