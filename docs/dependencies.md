# Dependency inventory

Direct runtime dependencies: `wayland-client` (Wayland connection, queue,
protocol objects; alternative raw libwayland bindings need more unsafe code),
`wayland-protocols` (generated xdg-shell, xdg-decoration with its
`unstable` feature, viewporter and single-pixel interfaces;
alternative manually generated bindings are harder to audit), `memmap2`
(safe mapped slice around a documented unsafe creation; alternative direct
`mmap` increases unsafe surface), `libc` (Linux `memfd_create`; alternative
temporary files increase filesystem lifecycle complexity). Internal crates
`rgui-core` and `rgui-draw` add no external runtime dependencies.

Transitive dependencies include `wayland-backend`, `wayland-sys`, `rustix`,
`linux-raw-sys`, `bitflags`, `smallvec`, and `downcast-rs`. Build-time
generation adds `wayland-scanner`, `quick-xml`, `proc-macro2`, `quote` and
their dependencies. Run `benchmarks/dependencies.sh` to inspect the resolved
tree and `Cargo.lock`. No GTK, SCTK, GPU runtime, or async executor is used.
