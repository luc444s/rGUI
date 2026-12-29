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
`rgui-iconc compile-theme DIR --size 48 --scale 1 --license FILE
[--license-id ID] -o icons.rpack` compila únicamente los SVG del tema elegido
y la escala solicitada, incrustando nombre del tema, viewBox, tamaño/licencia.
Sigue `Inherits` sólo entre temas hermanos del mismo directorio padre (con
protección de ciclos y `hicolor` si está presente), sin leer fuera del
conjunto importado. Convierte symlinks SVG contenidos en aliases; rechaza
symlinks que escapan del tema. Los SVG incompatibles generan error, no una
representación truncada. Tampoco mezcla variantes independientes.
`rgui-iconc import DIR --license FILE [--license-id ID] [--theme VARIANTE]`
descubre `index.theme` anidados hasta cuatro niveles, exige selección si hay
varias variantes e instala el resultado en el directorio de rGUI; nunca
ejecuta scripts de terceros. Acepta directorios locales y archivos ZIP, tar,
tar.gz y tar.xz mediante extracción temporal acotada.

**Todavía no importa temas completos ni resuelve herencia automáticamente en el filesystem**.
Faltan variantes, resolución completa de aliases, lectura de MIME,
importación de archivos comprimidos y licencias. No escanear todos los temas
al arrancar una aplicación.

Referencias normativas:

- https://specifications.freedesktop.org/icon-theme/latest/
- https://specifications.freedesktop.org/icon-naming/
- https://specifications.freedesktop.org/shared-mime-info/latest/
