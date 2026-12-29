# FreeDesktop Icon Theme — estado del importador

`rgui-iconc::freedesktop::ThemeIndex::parse` lee `index.theme` bajo demanda.
Conserva `Name`, `Comment`, `Inherits`, `Hidden`, `Example`, `Directories` y
`ScaledDirectories`. Cada directorio declara `Size`, `Scale`, `Type`,
`Context`, `MinSize`, `MaxSize` y `Threshold`; se valida la ruta para evitar
traversal. `best_directory` prioriza la escala solicitada y después la
distancia de tamaño. `inheritance_chain` corta ciclos y termina en `hicolor`.

**Todavía no instala temas ni resuelve un icono por nombre en el filesystem**.
Faltan enumeración XDG, variantes, enlaces simbólicos/aliases, selección de
archivos entre directorios, lectura de MIME, importación de archivos comprimidos
y licencias. No escanear todos los temas al arrancar una aplicación.

Referencias normativas:

- https://specifications.freedesktop.org/icon-theme/latest/
- https://specifications.freedesktop.org/icon-naming/
- https://specifications.freedesktop.org/shared-mime-info/latest/
