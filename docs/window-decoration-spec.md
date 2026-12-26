# Spec: ventanas Wayland decoradas (v0.0.1)

## Problema

`App` ya crea `wl_surface` + `xdg_surface` + `xdg_toplevel`: no es una
seudoventana. Pero GNOME no ofrece necesariamente decoración de servidor
para este cliente; el contenido sin marco aparenta ser una superficie
superpuesta y no se puede mover con el ratón.

## Contrato

1. Detectar `zxdg_decoration_manager_v1` dinámicamente, crear la decoración
   para el `xdg_toplevel` **antes del primer commit**, pedir
   `server_side` y obedecer `configure` (no suponer que la petición se acepta).
2. Sin decoración de servidor, reservar una banda cliente de 32 píxeles.
   Pintar barra, título bitmap ASCII, borde fino y botón visible de cierre.
   `xdg_toplevel.set_title` suministra además el título al WM.
3. Pulsación primaria con serial válido: botón -> cierre; banda -> petición
   `xdg_toplevel.move`; borde de 5 píxeles -> `xdg_toplevel.resize` con
   borde/esquina correcto. No iniciar movimientos sin serial de entrada.
   Eventos de contenido conservan sus coordenadas actuales; los controles
   de ventana no llegan al callback de la aplicación.
4. Cambios de modo y tamaño invalidan el marco. Sin repintar en reposo.
   El modo servidor mantiene el render single-pixel para la ventana mínima;
   el modo cliente necesita SHM y se medirá su coste. No crear ventanas
   adicionales ni usar `wl_subsurface` como si fuera un `xdg_toplevel`.
5. Destruir decoración antes del toplevel y manager al final. Los protocol
   globals ausentes no provocan errores.

## Verificación

- `cargo test --workspace`, Clippy, ejecución de los ejemplos en GNOME.
- Registrar modo negociado y coste de la ventana mínima mediante
  `benchmarks/measure.sh`; no atribuir memoria del compositor sin control.
- Limitaciones: sin cursor personalizado ni tipografía escalable; caracteres
  fuera del subconjunto bitmap se sustituyen por `?`. Decoraciones cliente
  y servidor pueden diferir estéticamente.

## Resultado en este entorno

GNOME Shell Wayland, AArch64: el compositor no proporcionó decoración
de servidor para la prueba. Se mostró la barra cliente y el render
pasó a SHM. `benchmarks/measure.sh minimal-window 5` registró PSS
de 1.936 KiB, RSS de 4.052 KiB, 3.140 KiB mapeados en SHM, un hilo
y cero ticks de CPU o cambios de contexto durante los cinco segundos
inactivos. Antes del marco cliente, la ventana mínima con single-pixel
registraba 358 KiB PSS: **la diferencia es el coste real de ofrecer
controles en este compositor**, no una regresión oculta. Las acciones
de ratón se implementaron con seriales Wayland, pero no se automatizó
una prueba física de arrastre/redimensionado en GNOME.
