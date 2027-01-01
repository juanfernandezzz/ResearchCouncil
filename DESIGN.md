# Reglas visuales de ResearchCouncil

Las cumplen todas las pantallas y los menús. Viven en `crates/app/src/ventana.rs` como componentes y colores con nombre: una pantalla nueva los usa y no inventa otros. Salen de la skill `impeccable` (modo Operate: la herramienta desaparece en la tarea) y de los criterios de `ecc:accessibility` (WCAG 2.2, nivel AA).

## Principios

1. **Primero el contenido.** El nombre de un proveedor pesa más que los botones que lo acompañan.
2. **Una sola acción principal por pantalla,** la única en cian lleno.
3. **Lo que no se puede pulsar no parece un control.** Una marca es una ficha, nunca una casilla.
   Un texto que su fila ya dice es un `Text` directo con `accessible-role: none`: el lector no lo repite.
4. **Nada se dice solo con color:** va con forma y palabra.
5. **Lo que se ve igual hace lo mismo** en todas las pantallas.

## Color

| Nombre | Claro | Oscuro | Para qué |
|---|---|---|---|
| `Enfasis.fondo` | #00FFFF, texto negro, borde #006B6B | #00FFFF, texto negro | Acción principal |
| `Enfasis.marca` | #006B6B | #00FFFF | Borde de lo elegido, etapas hechas, barra de avance |
| `Enfasis.elegido` | cian al 30 % | cian al 18 % | Fondo de lo elegido: sección a la vista, panel al frente |
| `Tono.foco` | #3A79E0 | #3A79E0 | Solo el foco del teclado |
| `Tono.superficie` | texto al 5 % | texto al 5 % | Agrupar: reemplaza al borde de una caja |
| `Tono.secundario` | texto al 65 % | texto al 65 % | Explicaciones y estados |
| `Tono.trazo` | texto al 50 % | texto al 50 % | Borde de un campo, asa |
| `Tono.borde-boton` | texto al 25 % | texto al 25 % | Borde de un botón normal |
| `Tono.problema` | #C42B1C | #FF99A4 | Lo que impide seguir, siempre con su motivo |
| `Tono.con-skills`, `sin-skills` | #005A5A, #5A5A5A | #7FE9E9, #C7C7C7 | Las dos marcas de skills |

Todo texto da 4,5:1 o más contra lo que tiene detrás, también al arrastrar y al pasar el puntero; los bordes de lo elegido, el foco y el asa, 3:1 o más.

## Letra

La del sistema, una sola familia. Cuatro tamaños, en rem, para que sigan «Tamaño del texto»:

- `TituloPagina`, 1,4 rem, seminegra: uno por pantalla. En la clase compacta lo reemplaza la barra de arriba.
- `TituloBloque`, 1,15 rem, seminegra: cada parte de una pantalla y el título de un diálogo.
- Cuerpo, 1 rem: `Parrafo` y los botones. En seminegra, el nombre de algo. `Secundario`, con menos peso.
- `Detalle`, 0,93 rem: la ayuda de una caja, el estado de una fila, el motivo de un menú. No hay nada más chico.

Los párrafos no pasan de 760 px de ancho; la pantalla de inicio, de 1120.

## Espacio

4, 8, 12, 16 y 24 px. 2 a 4 entre un texto y su ayuda; 8 entre botones; 12 entre cajas; 16 entre partes y en el margen de una página; 24 dentro de un diálogo. Esquinas: 8 px en cajas, menús y diálogos; 6 en filas y en botones `discreto`; 4 en los demás botones y en los campos.

## Botones (`Boton`)

Todos miden 48 px de alto o más, salvo el de la barra de avisos, que mide 36 para no ensancharla.

- `primario`: cian lleno. Uno por pantalla o diálogo.
- Normal: con caja y borde. Las demás acciones sueltas, y la acción de una fila cuando es a lo que se entra («Entrar», «Abrir el informe»).
- `discreto`: sin caja. Lo que se repite en cada fila y lleva una punta o un asa que lo señala, los renglones de un menú y las secciones del riel.
- `despliega`: una punta hacia abajo en todo lo que abre un menú.
- `a-la-izquierda`: en una lista el texto empieza siempre en el mismo borde.
- `actual`: la sección a la vista, con el mismo aspecto que el panel elegido.

Estados: puntero encima, un plano más oscuro; pulsado, otro más; foco, borde de 2 px en `Tono.foco`; apagado, texto al 40 % y el motivo al lado. Ninguno cambia el tamaño de nada.

## Piezas

- **Caja:** `Tono.superficie` sin borde, título, ayuda en `Detalle` y filas. Nunca una caja dentro de otra.
- **Fila:** nombre a la izquierda, marca en columna y la acción a la derecha. Si se arrastra, lleva el asa de seis puntos.
- **Arrastrar:** la fila tomada y la de destino se tiñen, el lugar se bordea y el nombre sigue al puntero. Siempre hay un botón que hace lo mismo.
- **Menú:** grupos con título, renglones a la izquierda y, si uno está apagado, el motivo debajo. En la clase compacta es una hoja abajo.
- **Diálogo:** título, texto, la acción principal y «Volver» o «Cancelar».
- **Vacío:** dice qué se puede poner ahí.
- **Acción principal de una página que se desplaza:** justo debajo del contenido, y al pie de la ventana si no cabe todo.
- **Iconos:** dibujados con trazo de 1,5 a 2 px en 16 px. Nunca un emoji. «‹» y «›» son los únicos signos en un botón; solos, llevan su nombre para el lector.
- **Movimiento:** ninguno que no informe un cambio.

## Cómo se comprueba

`ventana.rs` tiene dos pruebas que leen la fuente: ningún color ni tamaño de letra fuera de estos, y ningún tamaño que dependa del puntero. Una pantalla nueva se mira además en foto, en claro y en oscuro, a 1280, 700 y 400 px de ancho.
