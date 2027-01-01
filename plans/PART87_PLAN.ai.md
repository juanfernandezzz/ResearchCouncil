@PlannablePlan v0.1

ID=PART-087
PH=Flujos elegibles · parte 2, la pantalla de inicio · reglas visuales
SCN=SCN-087
OUT=Las pantallas, los menús y los botones siguen unas reglas visuales escritas, y la pantalla de inicio se rehace con ellas.
DEP=[PART-085, PART-086]

DICT:
G=goal; CTX=context; C=constraint; F=file; T=task; AC=acceptance; V=verify; DONE=completion; S=stop

G:
- Las pantallas, los menús y los botones siguen unas reglas visuales escritas, y la pantalla de inicio se rehace con ellas.

CTX:
- Pedido de Juan, 2027-01-01. DESIGN.md. Skill impeccable y criterios de ecc:accessibility.

C:
- No se quita ninguna función ni cambia lo aprobado del diseño. Todo objetivo sigue midiendo 48 px.

F:
- DESIGN.md; crates/app/src/{ventana,pruebainterfaz}.rs; openspec/specs/interfaz

T:
- crítica; reglas; rediseño; fotos.

AC:
1. En la pantalla de inicio el nombre pesa más que «Mover a…», la marca de skills no parece una casilla y «Empezar» queda junto al contenido.
2. El riel, los menús, los botones, Ajustes, Historial, Ayuda y la Ronda usan las mismas reglas.
3. Ningún color ni tamaño de letra está escrito fuera de ellas; todo texto da 4,5:1 o más en los dos temas.
4. El arrastre, el teclado y el lector hacen lo mismo que antes.

V:
- la ventana dibujada en Linux, con fotos; pruebainterfaz y pruebaronda en el CI.

DONE:
- Cada AC con su salida real en PLAN_EVIDENCE.md.

S:
- S1: nada fuera de las reglas; lo que falte se reporta.
