# Galería `app-example`

```sh
cargo run --release -p app-example
benchmarks/measure.sh app-example 5
```

Ventana Wayland `xdg_toplevel` sin título, sin barra superior y sin
decoración cliente. La `×` dentro de la app cierra la ventana; el
compositor conserva sus opciones habituales de cierre por teclado.
La barra lateral muestra navegación seleccionable; «Crear archivo» y
el botón circular suman al contador **de ejemplo** (no escriben archivos);
«Restablecer» lo pone a cero. Los dos interruptores se activan y
desactivan y las tarjetas de la lista actualizan la selección. No hay
animaciones, temporizadores, trabajo asíncrono ni fuentes rasterizadas
durante la ejecución.

Formas antialias con cobertura de 16 muestras por píxel, con mezcla
premultiplicada ARGB8888. El fondo raíz, la barra lateral y los siete
fondos de tarjeta (cinco tarjetas principales y las dos filas
seleccionables) usan buffers single-pixel estirados con viewporter.
Solo las cuatro esquinas del radio de cada tarjeta y los 18 paneles de
contenido usan SHM, a escala física 2×. Los buffers de color de las
tarjetas se cachean por color para no asignar en cada actualización; los
paneles reutilizan hasta cuatro slots solo después de `wl_buffer.release`.
Las modificaciones invalidan únicamente las regiones afectadas; en
reposo el bucle espera eventos. Si faltan los protocolos híbridos,
funciona el fallback raster existente a escala 1×.

El diseño es una demostración estática de componentes, no un motor de
maquetación adaptativa: los controles mantienen sus coordenadas si
se redimensiona la ventana. Tampoco se afirma que los rótulos de
navegación cambien de vista completa: cambian su estado visual.

## Memoria medida (GNOME Wayland, escala 2×, muestras de 5 s)

| Revisión | SHM mapeado | PSS en reposo | Superficies |
|---|---:|---:|---:|
| Inicial, cinco paneles grandes | 10248 KiB | ~5700 KiB | 22 |
| Fondos single-pixel y paneles acotados | 7992 KiB | 3248–3252 KiB | 32 |
| Cuatro esquinas por tarjeta y regiones separadas | 5504 KiB | 2282 KiB | 45 |
| Filas con fondo single-pixel dinámico | 4972 KiB | 2008 KiB | 55 |
| Límites de texto por tinta real de glifos | 3068 KiB | 1637–1912 KiB | 55 |

En la última revisión, tres muestras de reposo dieron 3068 KiB de SHM
mapeado, 3704 KiB RSS, 1637–1912 KiB PSS (la variación es la atribución
de páginas compartidas; mediana 1912 KiB), 1246 KiB de PSS_SHMem,
248 KiB anónimo, 418 KiB de archivos en las muestras de PSS 1912,
1 hilo, 0 ticks CPU y 0 fallos de página durante el intervalo. El
binario release mide 791264 B. La muestra con `--benchmark` tras 256
actualizaciones (contador, botón, interruptor y selección) registró
0 asignaciones / 0 bytes dentro de actualización, renderizado y commit,
y 1783 KiB PSS / 3240 KiB SHM mapeado por los slots adicionales de
anchos de texto alternativos, sin roundtrips incluidos en el tramo de
asignaciones.

Se usan 55 superficies Wayland en total: 9 buffers single-pixel y 46
buffers SHM (18 paneles de contenido y 28 esquinas). Convertir también
botones, pistas de interruptores o fondos de navegación en tarjetas
sólidas reduciría algunos KB más, pero añadiría decenas de superficies
y trabajo al compositor para una ganancia menor; se rechazó por ese
equilibrio. Tampoco se usa un arena SHM compartido: con este número de
buffers pequeños el ahorro de espacio sería menor que el coste de
gestión y fragmentación.
