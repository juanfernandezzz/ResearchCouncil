@PlannablePlan v0.1

ID=PART-085
PH=Flujos elegibles · parte 2, la pantalla de inicio · la pantalla
SCN=SCN-085
OUT=La app muestra en una pantalla quién hace qué, y se cambia arrastrando o con el teclado.
DEP=[PART-081]

DICT:
G=goal; CTX=context; C=constraint; F=file; T=task; AC=acceptance; V=verify; DONE=completion; S=stop

G:
- La app muestra en una pantalla quién hace qué, y se cambia arrastrando o con el teclado.

CTX:
- Diseño de los flujos, versión 3, secciones 3 y 4; ADR-0017.

C:
- Los textos son los del lote 8. Contraste no se muestra.

F:
- crates/app/src/{ventana,interfaz,pruebainterfaz,pruebaronda}.rs; crates/nucleo/src/{ajustes,inicio}.rs; openspec/specs/{ronda,ajustes,datos,interfaz,arranque-actualizacion,pruebas-internas}

T:
- pruebas en rojo; código; documentación.

AC:
1. Arrastrar a un proveedor sobre otro los intercambia, y «Mover a…» hace lo mismo con el teclado, con el foco siguiéndolo.
2. Todo botón mide 48 dp o más y tiene nombre para el lector; la marca de skills lleva color, ícono y texto.
3. La pantalla cabe en las tres clases de ancho.
4. Los puestos ya no están en Ajustes, y el primer arranque pide solo las cuentas.

V:
- nucleo en Linux; pruebainterfaz y pruebaronda en el CI.

DONE:
- Cada AC con su salida real en PLAN_EVIDENCE.md.

S:
- S1: nada fuera del lote 8; lo que falte se reporta.
