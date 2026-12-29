# RPACK — borrador de formato, NO publicado

**Estado:** diseño preliminar. Ningún paquete generado con este documento
debe distribuirse como RPACK v1 hasta que existan codificador, lector seguro,
pruebas de corrupción y compatibilidad entre arquitecturas.

## Reglas del formato

- Enteros en little endian, sin estructuras Rust serializadas ni punteros.
- Cadenas UTF-8 con longitud explícita; rechazar UTF-8 inválido y NUL en
  nombres, licencias y metadatos. Nombres y offsets sin duplicados ambiguos.
- Coordenadas de geometría como `f32` IEEE 754 finitos; rechazar NaN e
  infinito. Escala, viewBox y longitudes positivas y acotadas.
- Magic `RPACK\0`, versión mayor/menor, flags de capacidades; rechazar
  versiones mayores o flags no conocidos.
- Header incluye longitud total, offsets y longitudes de secciones. Las
  tablas de strings, iconos, aliases, geometrías y licencias se validan con
  aritmética comprobada **antes** de exponer referencias.
- Iconos ordenados por nombre UTF-8, tamaño y escala; búsqueda binaria.
  Cada icono referencia geometría (`IconOp` de rgui-draw: rect, circle,
  path de segmentos), viewBox y metadatos de variante. Aliases apuntan al
  índice sin copiar geometría. Identidad de geometrías deduplicada al
  compilar, no por una caché dinámica al pintar.
- Las rutas de archivos, offsets solapados, índices fuera de rango y ciclos
  de aliases/herencia son inválidos. El lector impone límites explícitos a
  bytes, entradas, segmentos, profundidad y strings.
- La versión final debe fijar tamaños y orden **byte por byte** mediante
  vectores de prueba públicos; este borrador todavía no asigna offsets ni
  autoriza un codec.

El compilador `rgui-iconc` debe producir la geometría intermedia **una sola
vez** y usarla tanto para generar las expresiones Rust existentes como para
escribir RPACK. `rgui-icons` sólo leerá el binario, sin depender del parser
SVG. El uso de `mmap` queda sujeto a medidas de latencia y PSS; no forma
parte del contrato v1.
