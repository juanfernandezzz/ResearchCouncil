# ADR-0015 · La lógica central se comprueba con pruebas
Fecha: 2027-01-01 · Estado: aceptada · Decide: Juan; el cómo, Claude · Sustituye: el punto 3 de ADR-0013
## Contexto
crates/verificado reúne las funciones que deciden el anonimato y los roles de una ronda, y los cortes de texto del parseo. Hasta hoy, una herramienta de demostración formal las comprobaba en el CI, y al compilar la app se compilaban también sus bibliotecas. Juan decidió sacarla del repo.
## Decisión
1. crates/verificado es Rust normal, sin dependencias.
2. Lo que promete cada función lo comprueban pruebas normales, que corren en `rapido`: todos los casos chicos, sin muestreo, y los bordes que los casos chicos no tocan.
3. Las pruebas que comparan con la versión anterior de cada función viven en nucleo; las de las propiedades que esas no cubren, en el propio crate.
4. Las dos comprobaciones que no eran de esa herramienta pasan a `names`: que el motor salga de su tag y que la Ayuda nombre las licencias de todo lo que se enlaza.
## Consecuencias
- Se pierde la garantía para toda entrada posible. Una prueba cubre las entradas que recorre: un error que aparezca solo con textos más largos o con una combinación que nadie probó puede pasar.
- Las condiciones de uso (n menor que 2^21 al barajar, separador no vacío al partir) quedan escritas en cada función, y nada obliga a cumplirlas.
- `rapido`, `interfaz` y `release` empiezan a la vez, sin esperar a otro trabajo.
## Qué la revisaría
Un defecto en producción en una de estas funciones que sus pruebas no hayan visto.
