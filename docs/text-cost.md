# Coste experimental del texto bitmap

Implementación: fuente original 5×7 en `rgui-draw`, escala entera ×1–×4,
sin FreeType, atlas, carga de fuentes ni asignaciones durante el dibujo
estable. `App::add_text` almacena una cadena y `set_text` invalida la unión
de las áreas anterior y nueva. `examples/minimal-app` simula una app pequeña:
título, etiquetas, botón y contador actualizable. Sólo se dibuja con cambios;
no es un campo de edición.

Medidas en Debian 13, AArch64, GNOME Shell Wayland, perfil release
`opt-level=z`, 800×600 *solicitado* (el compositor puede configurar
otro tamaño), 5 s en reposo, una ejecución por variante:

| Variante | PSS | RSS | SHM mapeado | binario | CPU idle |
|---|---:|---:|---:|---:|---:|
| ventana con barra y título bitmap | 1.936 KiB | 4.052 KiB | 3.140 KiB | 529.120 B | 0 ticks/5 s |
| misma ventana, título desactivado | 1.924 KiB | 4.040 KiB | 3.140 KiB | 529.120 B | 1 tick/5 s |
| app simulada con cinco textos y botón | 1.948 KiB | 4.064 KiB | 3.140 KiB | 529.120 B | 0 ticks/5 s |

Esta última fila corresponde a la versión raster **anterior** al
experimento híbrido. `minimal-app` usa ahora el híbrido por defecto:
consulta [hybrid-spec.md](hybrid-spec.md) (620 frente a 1.956 KiB PSS
para el mismo binario con y sin híbrido).

Repetir el raster con
`RGUI_DISABLE_HYBRID=1 benchmarks/measure.sh minimal-app 10` y
`RGUI_DISABLE_TITLE_TEXT=1 benchmarks/measure.sh minimal-window 10`.
La diferencia de ~12 KiB entre procesos **no es una huella causal exacta
de los glifos**: la memoria se contabiliza por páginas y el compositor
manda eventos que cambian entre muestras. El framebuffer SHM de esta
prueba ya era necesario para la decoración cliente; añadir texto no
reservó otro framebuffer.

Antes de añadir texto, el binario mínimo medido ocupaba 463.584 B;
ahora ocupa 529.120 B (+65.536 B). En esta máquina AArch64 los
segmentos ELF están alineados a 64 KiB (`readelf -l`), por lo que ese
salto incluye **relleno de alineación**, además de código y datos de
texto. El objetivo de binario ≤500 KiB **no se cumple** en esta
configuración; no se fuerza un tamaño de página menor que pudiera
romper sistemas AArch64 de 64 KiB.

`update-alloc` (32 updates de calentamiento, 256 medidas; alterna el
color del rectángulo, y con `--text` también `CLICKS: 0/1`):

| Modo | mediana de tres corridas | asignaciones update+render |
|---|---:|---:|
| sin texto | 128.428 µs / 256 updates | 0 |
| con texto | 143.570 µs / 256 updates | 0 |

La diferencia de 15.142 µs (~59 µs/update) **no aísla el rasterizado**
porque cada update incluye un roundtrip Wayland y hay variabilidad entre
corridas. Ambos modos registraron 514 llamadas de asignación en el
proceso completo, principalmente fuera del tramo update+render. Estas
mediciones son exploratorias, no una garantía de latencia.
