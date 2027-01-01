# ResearchCouncil · glosario

Términos del dominio, con el sentido que tienen en el código y en la interfaz.

- **Consejo**: el conjunto de modelos de IA que trabajan en una ronda. En la interfaz se dice «consejo». _Evitar_: council.
- **Proveedor**: un servicio de IA cuya página web real se usa con la cuenta de Juan (por ejemplo ChatGPT o Gemini). Hay doce conocidos; cualquiera puede tener cualquier lugar que su página permita.
- **Panel**: la página web real de un proveedor dentro de la app, con la sesión de Juan.
- **Perfil**: donde se guardan las sesiones de los paneles. Cada app tiene el suyo.
- **Ronda**: una investigación completa sobre una pregunta, desde la pregunta hasta el informe.
- **Flujo**: qué etapas tiene una ronda. Hoy hay uno, Investigación completa. Cada ronda guarda el suyo.
- **Etapa**: cada paso de una ronda.
- **Puesto**: el lugar de integrador, de verificador o de redactor en una ronda. Si quien lo ocupa falla, otro lo toma: es un reemplazo, y queda en el registro y en el informe.
- **Pantalla de inicio**: donde se elige quién hace qué en la ronda siguiente y se empieza. Es lo que se ve al abrir la app sin una ronda en curso.
- **Distribución**: quién investiga y quién tiene cada puesto. Se puede guardar con nombre; «Recomendada» existe siempre.
- **Cierre**: el hecho que dice que una ronda terminó, con su informe o abandonada. Una ronda abandonada no se retoma.
- **Investigador**: proveedor que responde la pregunta. De dos a siete, elegidos en la pantalla de inicio.
- **Operador**: proveedor que tiene un rol (integrador, verificador o redactor). Dentro de una ronda, un investigador puede tomar además un puesto vacante.
- **Rol**: la función de un operador: integrador, verificador o redactor.
- **Revisión de pares**: etapa 3, en que los investigadores revisan las respuestas anonimizadas de los demás y registran hallazgos. En el código y en el registro, su clave es «revision-pares».
- **Hallazgo**: lo que registra un investigador durante la revisión de pares, con su categoría y su código H##. Lleva un estado: VERIFICADO, REFUTADO, NO_VERIFICABLE o NO_REVISADO.
- **Términos tapados**: los nombres de los investigadores de la ronda (proveedor, empresa y modelos, según datos/proveedores.json), que llegan como ▮▮▮ a quien revisa sus respuestas.
- **Integrador**: proveedor que lee la tabla de hallazgos y escribe la lectura de conjunto. Es uno.
- **Verificador**: proveedor que comprueba las fuentes de lo que conviene rescatar. Son dos, más un tercero opcional; si uno cae, la ronda puede seguir con los demás.
- **Redactor**: proveedor que escribe la respuesta a la pregunta. Es uno.
- **Esquema 7-1-3-1**: de dos a siete investigadores, elegidos en la pantalla de inicio, un integrador, dos o tres verificadores (el tercero es opcional) y un redactor.
- **Envío**: mandar un texto en un panel. Solo ocurre cuando Juan pulsa «Enviar a todos» y confirma con «Sí», o a mano en la página.
- **Captura**: leer la respuesta de un panel que terminó. Juan decide cuándo.
- **Registro**: historial append-only de todo lo que pasa en las rondas. Nada se reescribe.
- **Informe**: el documento final de una ronda, en .md y PDF Carta, con cada afirmación rastreable a su hallazgo.
- **Motor**: ChatCOG, la biblioteca que maneja las páginas de los proveedores. Vive en su propio repo.
- **Línea base**: la medición de la versión anterior contra la que se compara un cambio, en la misma máquina y en las mismas condiciones.
