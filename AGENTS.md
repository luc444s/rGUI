# rGUI

- Workspace Rust en `crates/`; `cargo test --workspace` valida cambios.
- `rfiles` mantiene copias independientes del código compartido (incluido `rgui-iconc`) en `../rfiles/vendor/rgui-*/src`. Sus manifiestos y rutas de pruebas son distintos; no los sobrescribas.
- `../rfiles/scripts/sync-rgui.sh "mensaje"` sincroniza `src`, hace commits y **pushea ambos repositorios**. No lo ejecutes sin autorización para publicar; ante conflictos, detente y resuélvelos manualmente.
- Respeta los cambios locales existentes, incluidos los de `docs/`.
