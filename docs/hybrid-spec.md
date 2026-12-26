# Experimento híbrido Wayland

Objetivo: en `minimal-app`, no reservar SHM de tamaño ventana para contenido
que sólo contiene fondo sólido, un botón uniforme y texto escaso.

1. Opt-in explícito `App::enable_hybrid()` sólo con `wl_subcompositor`,
   `wp_single_pixel_buffer_manager_v1` y `wp_viewporter`, color de fondo opaco
   y un máximo de una región sólida independiente. Ausencia de protocolo:
   fallback raster existente sin excepciones.
2. Padre `xdg_toplevel` con single-pixel+viewport para fondo. Botón:
   subsurface single-pixel ya existente. Marco cliente: subsurface SHM de
   altura 32. Texto de contenido: **una** subsurface SHM con bounding box
   de todos los rótulos. No una superficie por texto. La subsurface de texto
   tiene input region vacía para que no intercepte los clics del botón.
3. Los SHM se pintan directamente en `memfd` y no se reutilizan hasta
   `wl_buffer.release`; cambios de tamaño usan un buffer nuevo. Cambiar texto
   actualiza sólo el plano de texto; cambiar botón sólo su single-pixel.
   No tocar el padre al estar inactivo.
4. Si las condiciones cambian y el híbrido deja de ser correcto, elegir
   fallback raster. Medir memoria de SHM y PSS, comprobar ausencia de loops
   y preservar el protocolo de `xdg_surface`.

Limitaciones aceptadas para el experimento: el plano de texto repinta su
bounding box completo en cada actualización; múltiples etiquetas separadas
entre sí pueden desperdiciar área. Una barra SHM adicional cuesta memoria,
pero mucho menos que una ventana SHM completa. No atribuir automáticamente
el PSS total al SHM.

## Resultado medido (GNOME Wayland, Debian 13, AArch64)

Mismo binario `minimal-app` release (529.120 B), 5 segundos en reposo:

| Variante | SHM mapeado | PSS | RSS | hilos | CPU idle |
|---|---:|---:|---:|---:|---:|
| híbrido (default) | 476 KiB | 620 KiB | 1.404 KiB | 1 | 0 ticks/5 s |
| raster (`RGUI_DISABLE_HYBRID=1`) | 3.140 KiB | 1.956 KiB | 4.072 KiB | 1 | 0 ticks/5 s |

SHM: −2.664 KiB (−85%); PSS: −1.336 KiB (−68%) en estas muestras.
La segunda ejecución híbrida repitió 476 KiB SHM y 620 KiB PSS.
En la sesión medida hay dos buffers de barra de 100 KiB y uno de
texto de 276 KiB: son mapeos reales, no memoria trasladada de forma
oculta. Una versión anterior de la estrategia de slots midió 376 KiB
SHM; la versión final retiene temporalmente un buffer más para no
reemplazar buffers de tamaños alternos. No son garantías para otros
tamaños o compositores.

`cargo run --release -p update-alloc -- --hybrid --text` completó
256/256 actualizaciones tras 32 de calentamiento, sin asignaciones
entre cambio de color/texto y commit (514 asignaciones incluyendo los
roundtrips fuera del tramo medido). La prueba `--hybrid --grow-text`,
que alterna dos anchos de texto, también completó 256/256 sin
asignaciones en el tramo estable: retiene hasta cuatro buffers por
plano y reutiliza el buffer del tamaño correspondiente tras su
`wl_buffer.release`. Esta caché **sí aumenta la memoria** si se
mantienen varios tamaños; está acotada.

Las muestras del compositor de `benchmarks/compositor-delta.sh minimal-app`
variaron más de 10 MiB por actividad de GNOME: **no son atribuibles**
al cliente. Los fd de SHM siguen accesibles al compositor, y las cifras
del cliente no incluyen todo el coste del servidor ni sus recursos GPU.
Queda por comprobar manualmente el clic sobre el texto superpuesto al
botón y el redimensionamiento en otros compositores.
