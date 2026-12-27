# Especificación: unificación progresiva de la lógica de render entre backends

## Estado y alcance

Esta especificación define el trabajo; los cambios implementados y resultados medidos están en [backend-unification-report.md](backend-unification-report.md). La referencia inicial es `crates/rgui-core/src/lib.rs`, `crates/rgui-{x11,win32}/src/render_api.rs` y `crates/rgui-wayland/src/render/{api,shapes,text,diagnostics}.rs`. La API pública de `App` y `Shape` de cada crate es un contrato existente, especialmente para rfiles. No se requiere unificar tipos `App`, eventos ni renderizadores.

El objetivo es trasladar únicamente reglas independientes del sistema operativo a `rgui-core`, en cambios pequeños que puedan verificarse por separado. Los futuros backends TUI, Web, Android y macOS podrán reutilizar esas reglas sin imponerles el modelo de ventanas o superficies actual. Mantener archivos enfocados (máximo 400 líneas para archivos nuevos o modificados cuando sea posible); no crear un nuevo módulo monolítico.

## Inventario y límites de la abstracción

| Tema | Estado actual | Destino propuesto |
|---|---|---|
| `Rect`, `Color`, `Dirty` | Ya viven en `rgui-core` | Conservar; añadir solo operaciones geométricas justificadas por usos repetidos |
| Validación de regiones | Duplicada en los tres backends; pintura: 12, híbrido Wayland: 24 | Función pura en `rgui-core` con límite como argumento |
| IDs, cambios de texto/color/clip, daño | X11/Win32 casi idénticos; Wayland añade invalidación híbrida, cartas sólidas y superficies independientes | Extraer operaciones puras o estado retenido pequeño por etapas; conservar hooks explícitos en Wayland |
| `Text::bounds` y pintura de `Decoration` | Duplicados en `types.rs` de X11/Win32 y `lib.rs` de Wayland; la decoración Wayland incluye `solid_card` | Evaluar mover cálculo/pintura comunes a un módulo pequeño reutilizable; no trasladar el campo específico de Wayland |
| Buffers, presentación, ventanas, DPI, overlays/ghost, eventos y optimizaciones | Semánticas diferentes por plataforma | Permanecen en cada backend |

La coincidencia de nombres públicos **no implica** coincidencia de comportamiento interno: `set_paint_regions` en Wayland requiere modo híbrido y drena paneles; X11/Win32 usan un framebuffer. `set_ghost` en Wayland exige híbrido; en X11/Win32 invalida rectángulos. `set_window_size` habla con sistemas de ventanas distintos. `release_idle_buffers` respeta reglas de propiedad diferentes. Ninguna de esas operaciones se debe convertir en un trait universal solo para reducir líneas.

## Invariantes de compatibilidad

- Mantener nombres, firmas, visibilidad, rutas públicas, IDs devueltos, errores/resultados y comportamiento observable de los métodos de `App` y `Shape`. En particular, no modificar las llamadas que rfiles hace a `set_paint_regions`, `request_repaint`, `request_layout`, `set_overlay`, `set_ghost`, métodos de texto y color, ni `run_state`.
- Mantener el rechazo sin efectos laterales de entradas inválidas. Aceptar regiones contiguas (intersección vacía) y rechazar intersección de área positiva, regiones vacías y regiones fuera de los límites; respetar el máximo de cada operación. `set_paint_regions` sigue rechazando una lista vacía; `set_hybrid_regions` conserva la semántica actual de lista vacía si el modo híbrido lo permite.
- Preservar IDs por colección y orden de inserción, `Dirty::content`/`layout` y los cambios de área sucia al editar texto, clip o color. No introducir asignaciones nuevas en el camino de render estable.
- No perder `text_dirty`, `title_dirty`, `card.dirty`, democión de superficies independientes ni destrucción/release de planos al cambiar el estado Wayland. Mantener single-pixel, SHM y liberación tras inactividad.
- Sin dependencias externas nuevas salvo justificación y medición; sin runtime asíncrono, hilos/timers/servicios residentes nuevos ni cambio de render CPU. Preferir funciones concretas y despacho estático; evitar traits de backend prematuros.

## Etapas de implementación

### 0. Línea base reproducible

Registrar commit, arquitectura/target, compilador, perfil, entorno gráfico, compositor, resolución, escala y workload. Medir antes de editar. Separar mediciones del proceso de las del compositor; no mezclar cifras históricas de `docs/measurements.md` con una ejecución actual. Guardar salida, comandos, repeticiones y variación en el informe final. Si faltan sesión gráfica o herramientas, dejar los campos como **no medidos**, nunca como cero.

### 1. Validaciones y geometría

Añadir a `rgui-core` una función pura, por ejemplo `valid_regions(regions: &[Rect], bounds: Rect, max: usize, allow_empty: bool) -> bool`. No asignar memoria ni ordenar/cambiar el slice. Reemplazar los bucles duplicados en `set_paint_regions` de los tres backends y `set_hybrid_regions` de Wayland; ejecutar primero los chequeos específicos del backend que deban preceder a cambios de estado. Mantener 12/24 como límites en los llamadores. No cambiar `Rect::intersect` ni `Dirty` salvo que una prueba demuestre necesidad.

Pruebas de `rgui-core`: lista vacía permitida/prohibida; 12/13 y 24/25; rectángulo de dimensión cero; dentro/fuera del borde; vecinos que se tocan sin solaparse; solapamiento positivo; coordenadas negativas y cercanas a límites enteros. Pruebas de backend: estado intacto tras rechazar y mismas transiciones aceptadas.

### 2. Estado retenido común, en incrementos

Extraer primero el cálculo idéntico de límites de `Text` y la geometría/pintura básica de `Decoration`, si el diff confirma equivalencia; dejar `solid_card` y la omisión de cartas sólidas en Wayland. Después evaluar helpers concretos para añadir/modificar elementos, devolver índices y calcular `Rect` anterior/nuevo. La mutación de `self.dirty` y los efectos secundarios de protocolos siguen explícitos en cada backend cuando no sean idénticos. Evitar un `Scene` genérico o un trait `Backend` sin casos reales que lo justifiquen.

Para cada extracción: localizar llamadores, demostrar equivalencia con tests, migrar un backend, comparar, migrar los demás, medir y poder revertir **solo el incremento propio** si aparece una regresión. Mantener el tipo público `Shape` accesible por la misma ruta (mediante reexportación solo si se preserva la compatibilidad de construcción, campos y tipos). No cambiar la semántica de las fuentes compiladas ni el factor de escala Wayland.

### 3. Documentación y cierre

Actualizar `docs/architecture.md` con la nueva frontera `rgui-core`/backends y las excepciones intencionadas. Documentar duplicación residual y por qué se conserva. No declarar soporte funcional para futuros backends: solo reutilización de primitivas.

## Verificación y mediciones

Ejecutar después de **cada etapa** `cargo test --workspace --locked`, pruebas unitarias de la extracción y builds de los tres backends. Para Win32, intentar target Windows con toolchain instalado; si falta, registrar target/comando/error y dejar compilación cruzada o ejecución nativa como pendiente. Repetir builds en un entorno Windows real cuando esté disponible. Verificar rfiles desde su repositorio autorizado o checkout local, incluyendo su variante vendorizada si existe; si no hay acceso, indicar explícitamente que su compilación y pruebas quedan pendientes. Una build de rGUI no demuestra por sí sola compatibilidad de rfiles.

Comparar antes/después con **el mismo** target, flags, resolución, escenario y número de iteraciones:

| Métrica | Fuente o procedimiento | Condición |
|---|---|---|
 RSS, PSS, PSS_Anon, PSS_Shmem | `/proc/$pid/smaps_rollup` | Ventana abierta, tras calentamiento y en reposo; Linux |
 VmHWM, hilos | `/proc/$pid/status` | Pico y reposo; Linux |
 Tamaño de ejecutable | bytes del binario release (`stat`) | Mismo perfil, toolchain y stripping |
 CPU en reposo | deltas de ticks `/proc/$pid/stat` en intervalo fijo, repetir | Sin actividad de usuario |
 Asignaciones de actualización/render | `benchmarks/update-alloc` y contadores acotados existentes | Separar update+render de dispatch/roundtrip |
 Latencia de actualización | benchmark controlado y repeticiones; informar mediana y dispersión | Idéntico número de commits y workload |
 Duplicación | conteo de bloques/líneas equivalentes identificados antes y después, con rutas | Distinguir líneas movidas de duplicación eliminada |

Repetir al menos cinco veces donde sea posible, informar unidades, condiciones, rangos y cambios absolutos/porcentuales; no atribuir causalidad a diferencias dentro del ruido. `benchmarks/measure.sh` y `benchmarks/update-alloc` sirven como punto de partida; adaptar scripts solo si es imprescindible y sin añadir carga al render normal. Las métricas de `/proc` no aplican directamente a Win32; usar medidas nativas equivalentes cuando haya host y marcar su fuente, sin compararlas como si fueran idénticas.

## Criterios de aceptación

1. La validación compartida está en `rgui-core` y los tres backends preservan sus reglas y casos límite.
2. Cada extracción de escena retenida elimina duplicación real sin alterar IDs, daño, clipping, escala, texto ni invalidaciones Wayland.
3. API pública y aplicaciones existentes compilan sin cambios; rfiles se verifica realmente cuando su checkout esté disponible.
4. Pruebas y builds documentadas pasan; las plataformas no ejecutables se identifican como pendientes de prueba nativa.
5. Informe antes/después con todas las métricas solicitadas o motivo explícito por cada dato no disponible; sin regresiones reproducibles de memoria, latencia o asignaciones estables sin justificación.
6. `docs/architecture.md` refleja la propiedad de cada responsabilidad; ningún archivo nuevo es monolítico y no se añade infraestructura de ejecución innecesaria.
