<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="marca/researchcouncil-logo-oscuro.svg">
    <img src="marca/researchcouncil-logo-claro.svg" alt="ResearchCouncil" width="380">
  </picture>
</p>

# ResearchCouncil

ResearchCouncil es un consejo de modelos de IA para investigar. Trabaja en las páginas web de cada proveedor, con tus propias cuentas, y arma un informe trazable. No usa claves de API.

## Cómo funciona una ronda

Cada ronda tiene de dos a siete investigadores, un integrador, dos o tres verificadores y un redactor:

1. Los investigadores responden la misma pregunta, cada uno en su página.
2. Cada uno revisa las respuestas de los otros como un par revisor, sin saber de quién son: comprueba en la web lo que afirman y registra lo que encuentra.
3. Un integrador escribe la integración de esos hallazgos: en qué convergen, en qué divergen y qué queda sin resolver.
4. Dos o tres verificadores hacen una última revisión de las fuentes, para encontrar errores antes de la respuesta final.
5. Un redactor escribe la respuesta final.

Los que responden son los investigadores. Los que tienen un rol (el integrador, los verificadores y el redactor) son los operadores. A todos, la app los llama proveedores. Los eliges en Ajustes: al menos dos investigadores, el integrador, dos o tres verificadores y el redactor, y cada proveedor en un solo lugar. Cada proveedor tiene su clase: ChatGPT, Gemini, Claude, Grok, Mistral, Muse y Consensus investigan; Kimi, Qwen, DeepSeek, Perplexity y GLM operan.

La app pega en los paneles. Tú envías con «Enviar a todos», confirmas con «Sí» y decides cuándo capturar.

## Antes de usarla: la misma skill en todos los investigadores

La ronda compara respuestas, y eso solo tiene sentido si los investigadores trabajan con el mismo método. Por defecto son ChatGPT, Gemini, Claude, Grok, Mistral, Muse y Consensus. Por eso la skill es obligatoria en cada uno, salvo en Consensus, que solo usa las skills que trae:

1. Instala la misma skill de investigación en la cuenta de cada investigador. ResearchCouncil se usa con una skill llamada research-protocol. Cada proveedor la instala a su manera, y en algunos hace falta un plan de pago.
2. Pon las mismas instrucciones de sistema en el campo de instrucciones personalizadas de cada cuenta, en menos de 1.500 caracteres: es el límite de ChatGPT y de Perplexity.
3. En cada ronda, empieza el mensaje de cada investigador con la invocación de la skill: `@research-protocol` en ChatGPT y en Gemini, y `/research-protocol` en los demás. Puedes escribirla antes de que la app pegue: la app la deja al comienzo y no la cuenta como un cambio en la pregunta.
4. En Muse la memoria cruza los chats. Antes de cada ronda, apágala en su configuración o, si no se puede, borra sus memorias. Si no, un investigador puede reconocer su propia respuesta en la revisión de pares o mezclar una ronda con otra.
5. Consensus busca solo en artículos científicos, no en la web abierta, y su plan gratuito tiene una cuota mensual: cada ronda usa dos mensajes. Su página admite 10.000 caracteres por mensaje y solo archivos PDF. Por eso la app le entrega la revisión de pares en un PDF, y no le llegan los archivos de otros formatos de las demás respuestas.

## Instalación

Por ahora, solo Windows. Descarga ResearchCouncil-instalador.exe de la [última versión](https://github.com/juanfernandezzz/ResearchCouncil/releases/latest) y ejecútalo. Para actualizar: Ayuda → «Acerca de ResearchCouncil» → «Buscar actualizaciones».

## Hecho con ChatCOG

<a href="https://github.com/juanfernandezzz/chatcog"><img src="marca/chatcog.svg" width="48" alt="Ícono de ChatCOG"></a>

[ChatCOG](https://github.com/juanfernandezzz/chatcog) es el motor que abre las páginas de los proveedores, pega, envía con tu «Sí» y lee las respuestas.

## Licencia

[MIT](LICENSE). ChatCOG y su ícono tienen sus propias licencias, en su repositorio. La interfaz usa [Slint](https://slint.dev).
