# ADR-0016 · Cada ronda guarda su consejo, cómo terminó y sus reemplazos
Fecha: 2026-12-31 · Estado: aceptada · Decide: Juan; el cómo, Claude
## Contexto
La ronda no guardaba con qué consejo se abrió: lo tomaba de Ajustes. Por eso un cambio de consejo exigía reabrir la app, el Historial calculaba mal la etapa de las rondas viejas, una ronda abandonada volvía al reabrir y, si caía quien integraba, verificaba o redactaba, la ronda quedaba parada. Además, los flujos elegibles (Investigación completa y Contraste) necesitan que cada ronda diga cuál es el suyo.
## Decisión
1. El hecho `ronda` suma, al final y opcionales, `flujo`, `etapas`, `investigadores`, `integrador`, `verificadores` y `redactor`. Sin ellos, la ronda es Investigación completa y sigue con el consejo de Ajustes, como hasta la 0.3.5.
2. Un hecho nuevo, `cierre`, dice que la ronda terminó: con su informe o abandonada. La abandonada no se retoma.
3. Otro, `reemplazo`, dice quién deja un puesto y quién lo toma. El consejo que vale es el de la ronda con sus reemplazos en orden. No se reescribe nada: el registro solo se agrega.
4. La Puerta es la dueña del consejo de la ronda abierta; la interfaz se lo pregunta. Sin una ronda abierta, toma el de Ajustes, sin crear otra Puerta ni reabrir la app.
5. Los límites para tomar un puesto salen de los datos de cada proveedor, no de nombres en el código.
## Consecuencias
- Las versiones anteriores a esta cuentan `cierre` y `reemplazo` como líneas que no saben leer: con ellas una ronda abandonada vuelve, y una ronda con reemplazos se ve con el consejo de Ajustes. Volver atrás no pierde datos.
- Las páginas se abren cuando la Puerta ya leyó de quiénes es la ronda. Para que eso no crezca con el historial, de cada conversación se lee la primera línea y entera solo la que hace falta.
- Un investigador puede tomar un puesto dentro de una ronda; quien verifica sigue sin integrar ni redactar.
## Qué la revisaría
Que una ronda necesite cambiar de investigadores o de etapas después de empezar.
