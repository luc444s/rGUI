# Paquetes de iconos rGUI — implementación actual

Los crates son opcionales: `rgui-iconc` compila SVG bajo demanda y lee
`index.theme`; `rgui-icons` sólo abre paquetes RPACK (sin parser SVG).
`rgui-draw::icon::IconOp` contiene las operaciones geométricas compartidas.
Ni `rgui-core` ni las aplicaciones que no usan iconos dependen de estos crates.

```sh
rgui-iconc compile ./icons --license ./LICENSE --license-id CC0-1.0 --title Demo -o icons.rpack
rgui-iconc compile-theme ./theme --size 48 --scale 1 --license ./LICENSE --license-id CC0-1.0 -o icons.rpack
rgui-iconc import ./bundle --theme Nombre --license ./LICENSE --license-id CC0-1.0 --size 48 --scale 1
rgui-iconc verify icons.rpack
rgui-iconc detect
rgui-iconc install icons.rpack --name Ejemplo --license ./LICENSE
rgui-iconc list
rgui-iconc inspect Ejemplo
rgui-iconc remove Ejemplo
```

`compile` sólo acepta directorios planos de SVG compatibles con el subconjunto
existente. `import` busca `index.theme` a profundidad acotada en un directorio
local, exige elegir variante si hay varias, compila sólo el tamaño/escala
solicitados y exige licencia explícita. No importa archivos comprimidos.
`detect` lee metadatos de carpetas de temas conocidas bajo demanda.
`install` exige una licencia, valida el paquete, publica por staging con
rename sin reemplazo en Linux, y rehúsa sobrescribir nombres existentes.

La instalación por usuario está en `$XDG_DATA_HOME/rgui/icon-packs/` (o
`~/.local/share/rgui/icon-packs/`) en Linux y en
`%LOCALAPPDATA%\rgui\icon-packs\` en Windows. Cada instalación guarda
`icons.rpack`, `manifest.json` y `licenses/LICENSE`.

**RPACK v2 ya incrusta** título, identificador y texto de licencia, viewBox,
tamaño, escala y aliases; la CLI exige licencia y `install` la verifica. Los
SVG rechazados bloquean la compilación solicitada. **Sigue pendiente** la
importación de archivos comprimidos (ZIP/tar), variantes/herencia FreeDesktop
completas y la resolución MIME amplia; no presentarlo aún como sustituto de
un importador universal. Ver `rpack-spec.md`, `freedesktop-icons.md` e
`icon-packs-spec.md` para límites, seguridad y trabajo pendiente.
