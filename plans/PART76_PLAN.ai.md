@PlannablePlan v0.1

ID=PART-076
PH=División · etapa 4 · la ronda sigue sin quien cae
SCN=SCN-076
OUT=Si un investigador deja de responder, la persona sigue la ronda sin él, y el informe lo dice.
DEP=[]

DICT:
G=goal; CTX=context; C=constraint; F=file; T=task; AC=acceptance; V=verify; DONE=completion; S=stop

G:
- Un proveedor caído nunca deja una ronda sin salida.

CTX:
- D113. Hoy preparar_ronda pide todas las respuestas, y dominio::etapa_de_ronda, tantas revisiones como investigadores tiene el consejo. Quitar a uno en Ajustes a mitad de ronda no sirve: codigos_estables numera por posición, y los P se correrían.

C:
- El registro solo se agrega: el retiro es un hecho nuevo. Los P salen del sello, nunca de la posición, cuando el sello existe.
- Los operadores no entran: si uno cae, ya se cambia en Ajustes. Si eso a mitad de ronda no funciona, lo informas y no lo arreglas.

F:
- crates/nucleo (registro, dominio, puerta, informe); crates/app (menú, diálogo, fila); openspec

T:
- hecho; etapa y paso; pool de la ronda; informe; interfaz; pruebas.

AC:
1. Rojo y verde: con siete respuestas y seis revisiones, el paso queda hoy en «Capturar todos»; con el retiro del séptimo, en «Pegar el prompt del integrador».
2. Los códigos P de la tabla de hallazgos, de los adjuntos y del informe son los mismos antes y después del retiro, también si el retirado es P1.
3. Retirado en la investigación, sin respuesta: la revisión de pares se arma con los otros seis y ninguno lee una respuesta vacía.
4. Con dos investigadores con respuesta, la opción no se ofrece y dice por qué.
5. Cerrar y abrir la app conserva el retiro.
6. El informe trae la línea T76-2, y el PDF también.
7. Accesibilidad del diálogo: se recorre y se acepta con el teclado, y cada botón se anuncia con su nombre.

V:
- La salida en rojo y en verde; pruebaronda con su cuenta de antes y de después.

DONE:
- AC 1 a 7 con su salida real; un AC sin toda su evidencia va PARCIAL.

S:
- S1: si para cumplir AC2 hay que cambiar cómo se numeran los P de rondas ya cerradas, paras y reportas.
