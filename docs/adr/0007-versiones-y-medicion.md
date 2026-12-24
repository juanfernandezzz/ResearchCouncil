# ADR-0007 · Versiones y medición

- Estado: aceptado
- Fecha: 2026-11-10, puesto al día el 2026-12-23
- Decidió: Juan; la regla de medición es de Claude

## Decisión

- Todo va en su última versión estable: Rust (canal stable en rust-toolchain.toml), crates, Slint y las herramientas. Se revisa al empezar cada etapa. Verus y vstd son la excepción: van fijados, y con la misma versión que en ChatCOG.
- Una mejora se demuestra con el binario release de antes y el de después, en la misma máquina y la misma sesión, intercalados (ABABAB, tres corridas de cada uno), con una dispersión de hasta 10 % en cada lado. La dispersión es el máximo menos el mínimo, sobre la mediana.
- Un número absoluto vale con la CPU de la máquina bajo 10 % en reposo. Sobre eso es orientativo, y se anota junto a esa CPU.
- Cada medición registra las versiones con que se hizo.

## Por qué

Los ciclos de CPU del hilo también siguen la carga de la máquina: el mismo código dio 1.590 Mciclos con 94 % de CPU y 898 con 38 %. Contar ciclos no reemplaza a intercalar.
