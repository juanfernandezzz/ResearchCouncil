# ADR-0006 · Datos y registro

- Estado: aceptado
- Fecha: 2026-11-10, puesto al día el 2026-12-23
- Decidió: Juan

## Contexto

El registro es la evidencia de las investigaciones de la persona: nada puede reescribirlo.

## Decisión

- Los datos viven en `%LOCALAPPDATA%\ResearchCouncil`: el registro, las rondas, los ajustes y el perfil de navegador. El instalador no los toca, y desinstalar la app no los borra.
- El registro y las conversaciones van en JSONL y solo se agregan.
- La app tiene su propio perfil de navegador: la persona inicia sesión una vez en cada proveedor.
- Se instala por usuario, sin permisos de administrador, con id cl.juanfernandez.researchcouncil.

## Qué la revisaría

Que leer el registro JSONL resulte lento al medirlo.
