# FreeDesktop Icon Theme — estado del importador

`rgui-iconc::freedesktop::ThemeIndex::parse` lee `index.theme` bajo demanda.
Conserva `Name`, `Comment`, `Inherits`, `Hidden`, `Example`, `Directories` y
`ScaledDirectories`. Cada directorio declara `Size`, `Scale`, `Type`,
`Context`, `MinSize`, `MaxSize` y `Threshold`; se valida la ruta para evitar
traversal. `best_directory` prioriza la escala solicitada y después la
distancia de tamaño. `inheritance_chain` corta ciclos y termina en `hicolor`.
`rgui-iconc detect` enumera sólo subdirectorios inmediatos de las raíces XDG
estándar; no compila los temas encontrados ni crea procesos residentes.
`resolve_svg` busca sólo en los directorios declarados, prioriza tamaño y
escala y acepta aliases simbólicos únicamente cuando permanecen dentro del
árbol del tema. Los PNG se omiten para que la aplicación use su fallback.
`rgui-iconc compile-theme DIR --size 48 --scale 1 -o icons.rpack` compila
únicamente los SVG del tema elegido y la escala solicitada; no importa
variantes ni temas heredados. Los SVG incompatibles generan error, no una
representación truncada.

**Todavía no importa temas completos ni resuelve herencia automáticamente en el filesystem**.
Faltan variantes, resolución completa de aliases, lectura de MIME,
importación de archivos comprimidos y licencias. No escanear todos los temas
al arrancar una aplicación.

Referencias normativas:

- https://specifications.freedesktop.org/icon-theme/latest/
- https://specifications.freedesktop.org/icon-naming/
- https://specifications.freedesktop.org/shared-mime-info/latest/
