# RPACK v2 — formato binario de paquetes de iconos (beta)

**Estado:** beta, implementado y validado por `rgui-icons`; el escritor está en
`rgui-iconc`. El formato ya no es "sólo geometría": incluye viewBox, tamaño,
escala, título, licencia y texto de licencia, y aliases. La importación de
archivos comprimidos y la resolución FreeDesktop completa siguen fuera de este
documento.

## Reglas generales

- Little endian, sin punteros, `repr(Rust)` ni serialización ABI.
- Magic `RPACK\0\0\0`, versión `2`, flags `0`. Versiones o flags desconocidos
  se rechazan.
- Validación completa antes de exponer iconos: offsets, longitudes, tablas
  contiguas canónicas, CRC32 de todos los bytes posteriores a la cabecera,
  UTF-8, NUL, rangos de strings, geometrías y índices.
- Strings de nombre: 1–255 bytes, sin NUL, orden estrictamente creciente.
  Valores de metadatos: hasta 64 KiB cada uno, sin NUL.
- Todos los offsets son absolutos desde el inicio del archivo.

## Cabecera (64 bytes)

| Offset | Tipo | Campo |
| ---: | --- | --- |
| 0 | `[u8; 8]` | `RPACK\0\0\0` |
| 8 | `u16` | versión `2` |
| 10 | `u16` | flags `0` |
| 12 | `u32` | longitud total |
| 16 | `u32` | cantidad de iconos |
| 20 | `u32` | cantidad de aliases |
| 24 | `u32` | cantidad de geometrías |
| 28 | `u32` | cantidad de metadatos |
| 32 | `u32` | offset tabla de iconos (`64`) |
| 36 | `u32` | offset tabla de aliases |
| 40 | `u32` | offset tabla de geometrías |
| 44 | `u32` | offset tabla de metadatos |
| 48 | `u32` | offset área de datos |
| 52 | `u32` | CRC32 IEEE de `bytes[64..total]` |
| 56 | `u32` | reservado `0` |
| 60 | `u32` | reservado `0` |

Las tablas aparecen en el orden iconos, aliases, geometrías, metadatos, sin
padding. El área de datos contiene nombres, valores de metadatos y geometrías
deduplicadas; cada offset debe apuntar dentro de ella.

## Entrada de icono (36 bytes)

| Offset | Tipo | Campo |
| ---: | --- | --- |
| 0 | `u32` | offset del nombre |
| 4 | `u16` | longitud del nombre |
| 6 | `u16` | cantidad de operaciones |
| 8 | `u32` | índice de geometría |
| 12 | `u16` | tamaño nominal (`1..=4096`) |
| 14 | `u16` | escala (`1..=16`) |
| 16 | `[f32; 4]` | viewBox `x, y, w, h`; `w,h > 0` y finitos |
| 32 | `u32` | flags `0` |

## Alias (12 bytes)

`u32 name_offset`, `u16 name_len`, `u16 reserved=0`, `u32 target_icon_index`.
Se ordenan por nombre, no pueden colisionar con iconos ni con otro alias, y
el destino debe existir. `resolve` busca primero iconos y después aliases.

## Geometría (12 bytes)

`u32 offset`, `u32 len`, `u32 reserved=0`. Cada rango es único (deduplicado),
no vacío, finito y cabe en el paquete. La concatenación de operaciones sigue
el códec original `IconOp`: prefijo `u8 kind` (0 rect, 1 círculo, 2 path) y
RGBA, luego cinco/tres/uno+`u16`+float+segmentos respectivamente. Límites:
4 MiB de geometría por icono, 4096 operaciones y 8192 segmentos por path.
Floats no finitos se rechazan.

## Metadatos (16 bytes)

`u32 key_offset`, `u16 key_len`, `u16 value_len`, `u32 value_offset`,
`u32 reserved=0`. Claves conocidas y ordenadas: `author`, `description`,
`license`, `license-text`, `source`, `tint`, `title`. `tint=foreground` indica
que la geometría monocroma debe heredar el color de texto del tema activo. `title` y `license` son
obligatorios; los demás son opcionales. La CLI exige un archivo de licencia y
lo incrusta en `license-text`; `install` rechaza paquetes sin licencia
incrustada y conserva además una copia externa en `licenses/LICENSE`.

Límites globales: 64 MiB, 65 535 iconos, 65 535 aliases, 65 535 geometrías,
16 metadatos, 64 KiB por texto. El lector no usa `mmap` ni parser SVG.
