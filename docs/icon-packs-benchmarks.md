# Benchmarks RPACK

**Estado:** medición preliminar del códec y del lector para la beta, no el perfil completo
de escritorio solicitado. No se ha decidido `mmap` frente a `read`: el lector
actual lee el archivo completo con límite de 64 MiB.

## Reproducción

```sh
cargo run --release -p rgui-iconc --example icon_pack_bench
cargo build --release -p rgui-iconc
ls -l target/release/rgui-iconc target/release/examples/icon_pack_bench
```

El ejemplo compila 256 iconos SVG únicos con metadatos, escribe un RPACK v2
temporal y mide apertura/validación, búsqueda binaria, preparación y visita de
geometría con `Instant`. Ejecutado el 2026-12-29 en Linux, `rustc 1.100.1`,
perfil `release` (`opt-level="z"`, LTO, `panic=abort`, strip):

| Operación | Resultado |
| --- | ---: |
| Compilar 256 iconos (incluye dedup/CRC32) | 2,278 ms |
| Tamaño del paquete de 256 iconos | 36 521 bytes |
| `IconPack::open` + validación completa | 349,6 µs/iteración |
| `resolve` por búsqueda binaria | 107 ns/iteración |
| `prepare_owned` de un icono de prueba | 66 ns/iteración |
| `visit` de geometría ya preparada | 13 ns/iteración |
| Binario `rgui-iconc` release | 645 KiB |
| Ejemplo benchmark release | 389 KiB |

## Límites de esta medición

Son números de una máquina y un fixture; no son una garantía de rendimiento.
`visit` mide el callback sobre la geometría preparada, no el rasterizado de
pantalla. Faltan medidas reproducibles de RSS/PSS/PSS_Anon/RssShmem/VmHWM,
hilos, FDs, latencias iniciales de rfiles con backend/perfil/escala fijos y
comparación `read` frente a `mmap`/file mapping. Esos puntos permanecen en
`icon-packs-spec.md` y no deben citarse como medidos.
