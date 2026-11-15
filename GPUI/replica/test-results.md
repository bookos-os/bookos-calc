# Resultados de validación

31 de octubre de 2026.

| Control | Resultado |
|---|---|
| `cargo build --offline --locked` | Compilación nativa correcta |
| `cargo test --offline --locked` | 11 pruebas correctas; 0 fallos |
| `cargo clippy --offline --locked --all-targets --all-features -- -D warnings` | Correcto |
| `cargo fmt -- --check` | Correcto |
| `desktop-file-validate data/bookos-calc.desktop` | Correcto |
| `bash -n empaquetar.sh` | Correcto |
| Las seis vistas en castellano e inglés | Inspeccionadas en ventana real |
| Temas claro y oscuro | Fallback y paleta real de Settings inspeccionados |
| Diálogo final | Tamaño de botones y contraste de on_accent comprobados |
| Científica a 340×560 y 900×720 | Siete filas visibles; capturas revisadas |
| F11 / Escape | Entrada y salida comprobadas |
| Maximizar / restaurar / minimizar | Controles pulsados y efecto visual comprobado |
| USD/EUR y edición de tasas | Resultado visible y persistencia comprobados |
| Alta y eliminación de divisa | Persistencia comprobada después de los eventos |
| Conversión de temperatura | 1 °C → 33.8 °F observado |
| Recuperar y borrar historial | Resultado cargado por clic y archivo vacío comprobados |
| Portapapeles externo | Copia de 5 leída por wl-paste; 123,5 publicado por wl-copy y pegado como 123.5 |
| Sonido | PCM válido de 48 kHz; pw-play real terminó con código 0 y sin errores |

Las 11 pruebas cubren precedencia, negativos, exponentes, dominio y entrada malformada, trigonometría DEG/RAD, factoriales, repetición de igual, deshacer operador, precisión y miles, compatibilidad con el JSON de Tauri, 50 entradas, conversiones, prioridad del idioma y teclas de control con texto de IME.

Las capturas de la revisión final están en clone-screens: S01-claro-es, S05-claro-es, S05-vacio-claro-es, S03-dialogo-claro-es, S03-dialogo-dinamico-claro-en, S03-dialogo-dinamico-oscuro-en, S01-dinamico-claro-en, S01-pegado-claro-es, S01-maximizada-es y S01-restaurada-es. El bloqueo que impedía esta revisión ya no está pendiente.

Para ver el claro mientras el escritorio seguía en oscuro se usó una orden de tema disponible exclusivamente con pruebas-ui. Se renderizó la ventana GPUI real con los tokens claros de la plantilla y con palette.json de Settings; no se cambió la configuración del escritorio. En producción el tema sigue siendo automático. Los perfiles y el intermediario que registró solo el sonido de la calculadora estaban en /tmp.

El resultado del sonido está en audio-validation.json: se capturó la señal generada por la aplicación y se reprodujo con el pw-play instalado. No se realizó una medición acústica del altavoz. La instalación del RPM y una certificación exhaustiva de identidad de todos los píxeles entre WebKit y GPUI quedan fuera de esta validación.
