@PlannablePlan v0.1

ID=PART-082
PH=Flujos elegibles · parte 1, la base · reemplazar en un puesto
SCN=SCN-082
OUT=Si falla quien integra, verifica o redacta, la persona lo reemplaza o sigue sin un verificador, y el informe lo dice.
DEP=[]

DICT:
G=goal; CTX=context; C=constraint; F=file; T=task; AC=acceptance; V=verify; DONE=completion; S=stop

G:
- Que la caída de un proveedor con un puesto no deje la ronda parada.

CTX:
- Mejora 2, aprobada por Juan el 2026-12-31. PART-076 hizo lo mismo para los investigadores.

C:
- Quien verifica no integra ni redacta. Los límites salen de los datos.

F:
- crates/nucleo/src/{registro,ronda,puerta}.rs; crates/app/src/{interfaz,pruebaronda}.rs; openspec/specs/{ronda,informe-final}

T:
- pruebas en rojo; núcleo; interfaz; documentación.

AC:
1. Cae el integrador y entra otro: el prompt queda por pegar y la ronda sigue, también reabierta la app.
2. Cae un verificador con el otro capturado: solo se pega en el nuevo y el capturado no cambia.
3. Seguir sin un verificador, mientras quede otro.
4. Quién puede entrar en cada puesto; un reemplazo negado no escribe nada.
5. El informe lo dice, con el motivo y el P de quien entró.

V:
- nucleo, informe-pdf y verificacion en Linux; pruebainterfaz y pruebaronda en el CI.

DONE:
- Cada AC con su salida real en PLAN_EVIDENCE.md.

S:
- S1: nada fuera del lote 6; lo que falte se reporta.
