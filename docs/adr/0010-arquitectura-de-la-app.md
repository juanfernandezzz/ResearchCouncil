# ADR-0010 · Arquitectura de la app

- Estado: aceptado
- Fecha: 2026-11-12, puesto al día el 2026-12-23
- Decidió: Claude

## Contexto

El núcleo es síncrono y su Puerta no se puede mover entre hilos. Armar el informe y comprobar las URL hacen red. Slint y las páginas viven en el hilo de la interfaz.

## Decisión

1. Crates. El motor (ChatCOG) maneja las páginas y coordina varios paneles; nucleo decide la ronda; app es el binario con Slint. informe-pdf arma el PDF, verificacion comprueba las URL y verificado tiene la lógica que decide el anonimato y los roles, sin dependencias.
2. Hilos. La Puerta se crea y vive en un hilo propio del núcleo, que recibe órdenes por un canal y responde. Cada acción de la persona (pegar, capturar, armar) es una tarea async en el hilo de la interfaz, que espera a los paneles y al núcleo sin bloquear el dibujo. Sin tokio.
3. Páginas de prueba como datos: están en tests/paginas/ y se sirven como páginas locales.
4. Pruebas internas como criterio. -autoprueba, -pruebainterfaz y -pruebaronda viajan dentro del ejecutable y verifican cada cambio.
5. El estado sale del núcleo. La interfaz no guarda estado de la ronda: lo pide (paso_siguiente, estado_de_panel). Un error de una operación puede llegar con el hecho ya escrito, así que tras un error la interfaz vuelve a pedir el estado y nunca reintenta sola.
6. La app envía solo con confirmación (ADR-0011). El motor no expone ninguna función que envíe sin PendingSend::confirmed_by_person, y la app lo llama en un solo lugar, después de «Sí, enviar». Una prueba lo vigila (crates/app/src/guarda.rs).
7. Credenciales. Ni el motor ni la app leen cookies ni almacenamiento; solo existe el borrado por origen.

## Consecuencias

- El lector de pantalla usa la accesibilidad nativa de Slint.

## Qué la revisaría

Que Slint y las páginas dejen de compartir bien la ventana, el foco o el bucle de eventos, o que el hilo del núcleo agregue una espera visible.
