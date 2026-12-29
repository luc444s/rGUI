# RPACK — geometría v1 provisional, NO distribuir aún

**Estado:** codec geométrico interno funcional en `rgui-iconc`/`rgui-icons`.
Faltan metadata/licencias, aliases, tamaños, variantes y pruebas entre
arquitecturas. No distribuir todavía paquetes v1 como formato definitivo.

## Reglas del formato

- Enteros en little endian, sin estructuras Rust serializadas ni punteros.
- Cadenas UTF-8 con longitud explícita; rechazar UTF-8 inválido y NUL en
  nombres, licencias y metadatos. Nombres y offsets sin duplicados ambiguos.
- Coordenadas de geometría como `f32` IEEE 754 finitos; rechazar NaN e
  infinito. Escala, viewBox y longitudes positivas y acotadas.
- Magic `RPACK\0\0\0`, versión mayor/menor, flags de capacidades; rechazar
  versiones mayores o flags no conocidos.
- Header incluye longitud total y offsets de secciones. El lector valida
  índices, nombres y geometrías con aritmética comprobada **antes** de exponer
  referencias. Sólo hay índice y datos en la versión provisional.
- Iconos ordenados por nombre UTF-8; búsqueda binaria. Cada icono referencia
  geometría (`IconOp` de rgui-draw: rect, circle, path de segmentos).
  Identidad de geometrías deduplicada al compilar. Tamaños, viewBox,
  variantes, aliases y herencia siguen pendientes.
- Las rutas de archivos, offsets solapados, índices fuera de rango y ciclos
  de aliases/herencia son inválidos. El lector impone límites explícitos a
  bytes, entradas, segmentos, profundidad y strings.
- Tamaños y orden actuales **byte por byte**, sin padding:

| Offset | Tipo | Cabecera (32 bytes) |
| ---: | --- | --- |
| 0 | `[u8; 8]` | `RPACK\0\0\0` |
| 8 | `u16` | versión `1` |
| 10 | `u16` | flags `0` |
| 12 | `u32` | longitud total |
| 16 | `u32` | cantidad de iconos |
| 20 | `u32` | offset índice `32` |
| 24 | `u32` | offset datos `32 + 16 * iconos` |
| 28 | `u32` | reservado `0` |

Cada entrada de índice ocupa 16 bytes: `u32 name_offset`, `u16 name_len`,
`u16 op_count`, `u32 geometry_offset`, `u32 geometry_len`. Todos los offsets
son absolutos desde el inicio del archivo. El área de datos contiene nombres
UTF-8 y comandos geométricos; varios iconos pueden referir el mismo bloque
de comandos. La geometría es la concatenación de `op_count` comandos:

- Prefijo: `u8 kind` (`0` rect, `1` círculo, `2` path), seguido de RGBA
  `[u8;4]`.
- Rect: `x,y,w,h,r` como cinco `f32`.
- Círculo: `x,y,r` como tres `f32`.
- Path: `u8 fill` (`0` o `1`), `f32 width`, `u16 edge_count`, luego
  `edge_count` grupos `ax,ay,bx,by` de cuatro `f32` cada uno.

Límites: 64 MiB por paquete, 65 535 iconos, 255 bytes por nombre,
4 MiB de geometría por icono, 4096 operaciones y 8192 segmentos por path.
Nombres estrictamente crecientes; no se aceptan floats no finitos ni bytes
sobrantes en una secuencia geométrica. Resolver un icono y llamar a `prepare`
decodifica sus paths **una vez**; `visit` entrega `IconOp` prestados sin
asignaciones adicionales por frame.

El compilador `rgui-iconc` debe producir la geometría intermedia **una sola
vez** y usarla tanto para generar las expresiones Rust existentes como para
escribir RPACK. `rgui-icons` sólo leerá el binario, sin depender del parser
SVG. El uso de `mmap` queda sujeto a medidas de latencia y PSS; no forma
parte del contrato v1.
