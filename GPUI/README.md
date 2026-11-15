# BookOS Calc · GPUI

Portado nativo de la calculadora Tauri, basado en `../../plantilla-gpui`. Reutiliza `bookos-ui` por ruta y la misma copia local de GPUI que la plantilla. La versión Tauri permanece en la raíz.

```sh
cargo run --manifest-path GPUI/Cargo.toml --locked
cargo test --manifest-path GPUI/Cargo.toml --locked
cargo clippy --manifest-path GPUI/Cargo.toml --locked -- -D warnings
cargo fmt --manifest-path GPUI/Cargo.toml -- --check
```

Desde esta carpeta también sirve `cargo run --locked`. Requiere el árbol BookOS con `plantilla-gpui` y `fonts/vendor/gpui`, además de los requisitos de compilación de la plantilla. El binario se genera en `GPUI/target/debug/bookos-calc`; release con `cargo build --release --locked`.

Incluye los cuatro modos, historial, preferencias y controles de ventana. Conserva `~/.config/bookos-calc/state.json` (o el directorio definido por XDG_CONFIG_HOME), incluidas las claves de Tauri que no utiliza. No ejecutes ambas versiones a la vez: comparten el estado.

El idioma se obtiene de `bookos/settings.json`, clave AppLanguage; en automático se respeta LC_ALL, LC_MESSAGES y LANG, por ese orden. Español e inglés, sin selector local. El idioma y la paleta se recargan al recuperar foco. La paleta usa `~/.config/bookos/palette.json` a través de la plantilla; puede desactivarse en Ajustes de la calculadora. El tema sigue la apariencia del sistema.

Las tasas de divisas son manuales y se conservan los valores iniciales de Tauri. No hay cotizaciones de Internet. El sonido requiere `pw-play` de PipeWire, ya habitual en BookOS; su ajuste se oculta cuando no está instalado.

Atajos: números, operadores, Enter/=, punto/coma, Backspace, Escape/Delete, %, Ctrl+C/V, Ctrl+H (historial), Ctrl+, o Ctrl+. (ajustes), F11 y Ctrl+Q. Escape cierra primero un diálogo/menú o sale de pantalla completa.

`./empaquetar.sh` compila y prepara el RPM con el `.spec` adaptado de la plantilla. Necesita rpmbuild y deja el resultado en `BookOS/Build/bookos-calc`. El paquete sustituye la versión anterior porque mantiene el nombre del binario y del lanzador. No se instala automáticamente.

El reconocimiento, las pruebas y las diferencias verificadas se documentan en `replica/`.

Para pruebas de interacción propias existe la feature `pruebas-ui`. Solo con esa feature y `BOOKOS_CALC_PRUEBAS` apuntando a un archivo se activa la entrada de órdenes de prueba. Acepta JSON con `accion` (`tecla`, `clic`, `mover`, `rueda`, `tamano`, `comprobar`, `vista`, `tema`, `cerrar`) y escribe el recibo en el mismo nombre con extensión `.resultado`. El ejecutable normal no incluye ese sondeo. Los resultados y los límites de las pruebas realizadas están en `replica/test-results.md`.
