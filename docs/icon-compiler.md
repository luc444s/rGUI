# Compilador nativo de iconos (estado actual)

`crates/rgui-iconc` es ahora el origen del compilador SVG de los iconos
integrados de rfiles. `rgui-draw::icon::IconOp<'a>` define los mismos comandos
`Rect`, `Circle` y `Path` antes definidos dentro de rfiles.
`compile_with` entrega esos comandos nativos a un callback, que puede
producir distintos formatos sin volver a parsear el SVG. `compile_file`
genera la salida Rust original mediante ese mismo callback; si devuelve
un error, el receptor de `compile_with` debe descartar los comandos
parciales recibidos.
El compilador acepta además `class`, `fill-rule`, transformaciones afines básicas
(`matrix`, `translate`, `scale`, `rotate`) y `currentColor` con color explícito.
`compile_pack`/`compile_pack_with` usan el mismo callback para codificar la geometría RPACK v2
RPACK v2 (beta) con metadatos y viewBox; `rgui-icons` la lee sin enlazar el parser SVG.

La compilación genera código Rust estático, sin rasterización al iniciar ni
durante la pintura. El parser de rutas también lo utiliza rfiles para sus
iconos integrados de UI; las aplicaciones que sólo usan `rgui-draw` **no**
dependen de `rgui-iconc`.

Desde la raíz de rfiles, con su copia vendorizada:

```sh
cargo run --manifest-path vendor/rgui-iconc/Cargo.toml -- \
  assets/icons/files src/file_icon_data.rs 12
cargo run --manifest-path vendor/rgui-iconc/Cargo.toml -- \
  assets/icons/folders src/folder_icon_data.rs 6
```

Esta versión sólo admite el subconjunto SVG usado por esos iconos: paths
aproximados por segmentos, rectángulos, círculos, colores `#rrggbb` y opacidad.
Rechaza elementos y atributos SVG desconocidos (incluidas referencias externas),
paths incompletos o con instrucciones no admitidas, y limita la entrada a
256 KiB, 4096 formas y 8192 segmentos por path. Esto **no** constituye
una validación SVG universal ni permite importar temas externos de forma
segura. No confiar en este compilador para SVG ajenos.
**No** admite aún importación FreeDesktop, paquetes RPACK ni SVG arbitrario.
No usarla para instalar temas externos hasta añadir validación estricta de
todos los elementos y atributos no admitidos.

Ver `icon-packs-spec.md` para la arquitectura y el trabajo pendiente.
