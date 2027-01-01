# ADR-0017 · El consejo se elige en la pantalla de inicio, y los límites salen de cada página
Fecha: 2026-12-31 · Estado: aceptada · Decide: Juan; el cómo, Claude
## Contexto
El consejo se elegía en Ajustes, en listas separadas por clase: siete proveedores solo podían investigar y cinco solo operar (regla del 2026-12-13). La app abría siempre en la Ronda y abría sus páginas, aunque no hubiera ninguna empezada. Juan pidió verlo todo en una pantalla, poder cruzar a cualquiera y confirmar antes de empezar (1A, 2A y 3A del 2026-12-31).
## Decisión
1. Sin una ronda en curso, la app abre en la pantalla de inicio y no abre ninguna página. Con una en curso, entra a ella. Quién decide es la Puerta, que lee el registro.
2. No hay clases. Un proveedor puede tener cualquier lugar que su página permita, y eso lo dicen sus datos en ChatCOG: tope de caracteres, archivos que recibe y tamaño. La misma regla vale para un reemplazo dentro de una ronda (ADR-0016).
3. Las reglas de los movimientos viven en el núcleo (`inicio.rs`) y la ventana solo las dibuja. Así se prueban sin ventana y las usa igual el ratón, el teclado y el lector.
4. Las distribuciones con nombre van en `distribuciones.json`, aparte de `seleccion-proveedores.json`, que sigue siendo lo último elegido y que las versiones anteriores saben leer. Ninguna va al registro.
5. Empezar pide confirmación con un resumen. No reemplaza a «Enviar a todos» y «Sí»: hasta ahí no se envía nada.
## Consecuencias
- Volver a una versión anterior con un reparto cruzado no pierde nada: esa versión descarta al que está fuera de su clase y usa sus defectos.
- Un reparto guardado antes de estas reglas con un puesto que hoy no se podría dar se respeta, con un aviso en el resumen.
- Contraste agregará su tarjeta y sus casillas en la misma pantalla.
## Qué la revisaría
Que una página cambie sus límites (se corrige en los datos de ChatCOG), o que la confirmación estorbe en el uso.
