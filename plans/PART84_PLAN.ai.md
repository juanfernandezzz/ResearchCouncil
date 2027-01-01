@PlannablePlan v0.1

ID=PART-084
PH=Flujos elegibles · parte 2, la pantalla de inicio · los movimientos
SCN=SCN-084
OUT=Las reglas de la pantalla de inicio viven en el núcleo: quién puede tener cada lugar, qué pasa al mover a alguien y las distribuciones con nombre.
DEP=[PART-081]

DICT:
G=goal; CTX=context; C=constraint; F=file; T=task; AC=acceptance; V=verify; DONE=completion; S=stop

G:
- Las reglas de la pantalla de inicio viven en el núcleo: quién puede tener cada lugar, qué pasa al mover a alguien y las distribuciones con nombre.

CTX:
- Diseño de los flujos, versión 3, secciones 3 y 4; ADR-0017.

C:
- Los textos son los del lote 8. Contraste no se muestra.

F:
- crates/nucleo/src/{inicio,puerta,ronda,ajustes,datos}.rs; datos/proveedores.json; openspec/specs/{ronda,ajustes,datos,interfaz,arranque-actualizacion,pruebas-internas}

T:
- pruebas en rojo; código; documentación.

AC:
1. Cada fila de la tabla de movimientos del diseño que vale en Investigación completa tiene su prueba.
2. Si uno de los dos lados no puede tomar el lugar que le toca, no se mueve nadie y hay un motivo.
3. Una distribución se guarda, se lee, se reemplaza y se borra; un archivo ilegible no se sobrescribe; la de antes queda como «La que usabas».
4. Solo una ronda terminada deja empezar otra.

V:
- nucleo en Linux; pruebainterfaz y pruebaronda en el CI.

DONE:
- Cada AC con su salida real en PLAN_EVIDENCE.md.

S:
- S1: nada fuera del lote 8; lo que falte se reporta.
