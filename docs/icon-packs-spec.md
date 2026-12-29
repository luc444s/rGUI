# Paquetes universales de iconos rGUI — especificación de implementación

Estado: **beta** (parcial en alcance; no es compatibilidad FreeDesktop completa).
Este documento distingue el sistema solicitado de lo implementado; no
constituye una declaración de compatibilidad FreeDesktop.

## Auditoría del punto de partida

- `rGUI/crates/rgui-draw` dibuja en CPU; `rgui-core` contiene color, rectángulos
  y escena, pero no formatos de iconos. Los backends son Wayland, X11 y Win32.
- El compilador original era `rfiles/tools/compile_svg.rs`; se ha movido a
  `crates/rgui-iconc` junto con su parser `parse_path`. Escribe
  `src/file_icon_data.rs` y
  `src/folder_icon_data.rs` como expresiones Rust estáticas.
- La representación es `IconOp`: `Rect`, `Circle`, `Path` con segmentos
  `(ax, ay, bx, by)`, anchura, fill y `Color::rgba`. El consumo y escalado
  viven en `rfiles/src/icon_geometry.rs`, `file_icons.rs` y `folder_icons.rs`.
  `rfiles/src/paint.rs` también usa `SvgIcon::from_svg` para iconos de UI
  integrados; no es el compilador de paquetes y no debe usarse por frame para
  iconos externos.
- El compilador existente es **limitado**: sólo admite la sintaxis SVG de
  los recursos internos, no CSS, gradientes, transforms generales, `<use>`,
  filtros ni fuentes SVG arbitrarias. `parse_path` aproxima curvas mediante
  segmentos. Aceptar SVG ajenos sin validar estrictamente implicaría
  iconos truncados silenciosamente. No se puede declarar compatibilidad
  universal ni equivalencia visual de Papirus sin ampliar y probar esa misma
  etapa de compilación.
- El compilador y el renderizador de geometría estaban acoplados a rfiles.
  La primera extracción mueve el tipo geométrico a
  `rgui-draw::icon::IconOp<'a>` y el compilador/parser a `rgui-iconc`; el
  alias estático en rfiles conserva la salida Rust generada. El ciclo de vida
  y los MIME no pertenecen a `rgui-core`.

## Contrato y límites del diseño

1. La herramienta y el parser ya están en `rgui-iconc`, con una copia
   vendorizada en rfiles. `compile_with` comparte la etapa `SVG -> IconOp`
   entre destinos (el emisor Rust conserva salida byte por byte).
   Tanto la salida Rust existente como
   RPACK deben usar el **mismo** resultado
   validado. Rechazar elementos, atributos y referencias no admitidos; no
   permitir scripts, red ni entidades externas.
2. `rgui-icons` será un crate opt-in sin parser SVG. Leerá únicamente paquetes
   elegidos explícitamente, con índices y geometría prestada cuando sea seguro.
   `rgui-draw` sólo conserva geometría y dibujo; el explorador y sus MIME
   permanecen en rfiles. Ninguna nueva dependencia de iconos en `rgui-core`.
3. RPACK v2: little endian; cabecera con magic `RPACK\0`, versión, flags,
   longitud total y offsets/longitudes de secciones. Tablas separadas de
   metadatos UTF-8, cadenas, índice de iconos ordenado por nombre/tamaño/escala,
   aliases, geometrías deduplicadas y licencias. Registros numéricos de tamaño
   fijo con longitudes explícitas; floats finitos en unidades de viewBox; sin
   punteros, `repr(Rust)`, ni deserialización ABI. Validar con suma comprobada
   todos los rangos, solapamientos, índices y ciclos **antes de exponer datos**.
   Flags y versiones desconocidos se rechazan. Definir los bytes exactos en
   `docs/rpack-spec.md` (implementado en v2 con metadatos, viewBox, tamaño,
   aliases y CRC32).
4. FreeDesktop: `rgui-iconc::freedesktop` analiza `index.theme` por secciones,
   tamaños, escalas y herencia protegida de ciclos; `compile_theme` conecta el
   filesystem leyendo sólo directorios declarados en
   `Directories`/`ScaledDirectories`, elige por distancia (Fixed, Scalable,
   Threshold), sigue `Inherits` entre temas hermanos del mismo padre, resuelve
   aliases simbólicos contenidos y compila sólo SVG compatibles. Siguen
   pendientes variables de entorno adicionales para temas no hermanos y la
   matriz exhaustiva de tipos de directorio/alias MIME.
   Enumeración XDG bajo demanda, sin compilar automáticamente temas del sistema.
   Iconos raster no compilables se omiten con diagnóstico y fallback.
5. Importación: ZIP, tar, tar.gz, tar.xz y directorio comparten la
   canalización de validación/instalación (RPACK entra por `install`). Nunca ejecutar código del tema.
   Límites explícitos de número de entradas (8192), bytes comprimidos/expandidos
   (64 MiB), SVG, profundidad (8), cantidad de segmentos, metadatos y disco;
   se rechazan rutas absolutas, traversal, enlaces, archivos especiales y
   colisiones. Se publica por staging en el mismo filesystem y rename atómico,
   preservando licencias. La extracción temporal se elimina siempre.
6. Ubicación: `$XDG_DATA_HOME/rgui/icon-packs` (por defecto
   `~/.local/share/rgui/icon-packs`) y datos locales por usuario en Windows.
   Sin daemon, tareas periódicas ni worker permanente. La CLI usa exactamente
   la biblioteca del importador; `rgui-icons` no depende de ella.
   `install_at` valida RPACK v2, exige licencia incrustada (texto y
   identificador) y conserva además la licencia adjunta. `compile`,
   `compile-theme` e `import` exigen archivo de licencia. `compile-theme`
   sigue `Inherits` entre temas hermanos del mismo padre y emite aliases para
   symlinks SVG contenidos dentro del tema.
7. rfiles: sólo después de verificar lector/importador, añadir selección,
   preview, asociaciones MIME y comandos `:icons` en el parser Vim existente;
   preservar iconos nativos como fallback. La importación costosa no debe
   bloquear la UI ni dejar procesos sin recoger.
   Ya existe vista opt-in por `RFILES_ICON_PACK`, comandos Vim `:icons` y
   selector en Settings, todo con fallback nativo. Usa viewBox/tamaño/escala
   incrustados. También existe extracción acotada de ZIP/tar/tar.gz/tar.xz
   hacia un temporal bajo `target_root`; faltan herencia FreeDesktop completa,
   asociaciones MIME amplias y benchmark formal.

## Validación y entregables

- Pruebas de equivalencia de la geometría estática con RPACK, roundtrip,
  corrupción y fuzz de offsets; índices, aliases y herencia cíclicos; escalas,
  SVG rechazados, instalación cancelada/atómica y rutas hostiles.
- Medir binarios, RSS/PSS/PSS_Anon/RssShmem/VmHWM, hilos, FDs y latencias
  iniciales, de resolución y pintura con perfil/backend/escala constantes.
  Medir `read` frente a `mmap`/file mapping antes de escoger una estrategia.
  Parcialmente hecho: `icon-packs-benchmarks.md` y el ejemplo
  `icon_pack_bench` cubren códec/lector y tamaños release; faltan perfiles de
  proceso, UI y `mmap`.
- Documentos finales: `icon-packs.md`, `icon-compiler.md`,
  `freedesktop-icons.md`, `rpack-spec.md`, `icon-packs-benchmarks.md` en rGUI;
  `docs/icon-themes.md` en rfiles. No anunciar características incompletas.
- Probar `cargo test --workspace` en rGUI y por separado `cargo test
  --features wayland` y `cargo test --features x11` en rfiles. Sincronizar
  fuentes compartidas sin ejecutar el script de **push** durante desarrollo.
