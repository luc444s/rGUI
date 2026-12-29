# Paquetes de iconos rGUI — implementación actual

Los crates son opcionales: `rgui-iconc` compila SVG bajo demanda y lee
`index.theme`; `rgui-icons` sólo abre paquetes RPACK (sin parser SVG).
`rgui-draw::icon::IconOp` contiene las operaciones geométricas compartidas.
Ni `rgui-core` ni las aplicaciones que no usan iconos dependen de estos crates.

```sh
rgui-iconc compile ./icons -o icons.rpack
rgui-iconc compile-theme ./theme --size 48 --scale 1 -o icons.rpack
rgui-iconc verify icons.rpack
rgui-iconc detect
rgui-iconc install icons.rpack --name Ejemplo --license ./LICENSE
rgui-iconc list
rgui-iconc inspect Ejemplo
rgui-iconc remove Ejemplo
```

`compile` sólo acepta directorios planos de SVG compatibles con el subconjunto
existente. No importa automáticamente un tema FreeDesktop ni archivos
comprimidos. `detect` lee metadatos de carpetas de temas conocidas bajo demanda.
`install` exige una licencia, valida el paquete, publica por staging con
rename sin reemplazo en Linux, y rehúsa sobrescribir nombres existentes.

La instalación por usuario está en `$XDG_DATA_HOME/rgui/icon-packs/` (o
`~/.local/share/rgui/icon-packs/`) en Linux y en
`%LOCALAPPDATA%\rgui\icon-packs\` en Windows. Cada instalación guarda
`icons.rpack`, `manifest.json` y `licenses/LICENSE`.

**El formato todavía es provisional:** no lleva licencias, viewBox, tamaños,
variantes ni aliases dentro del binario. La licencia se guarda en el
manifiesto externo y los SVG rechazados bloquean la compilación solicitada.
No usarlo aún como sustituto de un importador universal FreeDesktop. Ver
`rpack-spec.md`, `freedesktop-icons.md` e `icon-packs-spec.md` para límites,
seguridad y trabajo pendiente.
