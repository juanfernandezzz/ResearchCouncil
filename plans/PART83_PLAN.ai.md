@PlannablePlan v0.1

ID=PART-083
PH=Flujos elegibles · parte 1, la base · contar bien
SCN=SCN-083
OUT=El informe, los prompts y los avisos dicen cuántas respuestas hubo de verdad.
DEP=[]

DICT:
G=goal; CTX=context; C=constraint; F=file; T=task; AC=acceptance; V=verify; DONE=completion; S=stop

G:
- Que nadie lea «siete» cuando no son siete.

CTX:
- Defectos 1, 2, 4 y 6 del diseño de los flujos.

C:
- Los textos son los del lote 6.

F:
- datos/prompts/{prompt-redactor,prompt-integrador,prompt-revision-pares}.ts; crates/nucleo/src/{informe,prompts,puerta,datos}.rs; crates/app/src/interfaz.rs; openspec/specs/{datos,integrador,redactor,revision-pares,informe-final}

T:
- pruebas en rojo; núcleo; interfaz; documentación.

AC:
1. Con ocho respuestas el informe dice «ocho» y la revisión de pares pegada como texto, 7.
2. El integrador lee cuántos entregaron su revisión y cuántas respuestas hay; no queda ningún marcador sin llenar.
3. El archivo de la revisión de pares que la página no lee entero no se pega, y el panel dice por qué.
4. Los sha256 de los prompts coinciden en la prueba y en la spec.

V:
- nucleo, informe-pdf y verificacion en Linux; pruebainterfaz y pruebaronda en el CI.

DONE:
- Cada AC con su salida real en PLAN_EVIDENCE.md.

S:
- S1: nada fuera del lote 6; lo que falte se reporta.
