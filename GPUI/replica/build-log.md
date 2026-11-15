# Construcción y comprobación

30–31 de octubre de 2026. Portado de Tauri 0.6.2 a GPUI 0.7.0, dentro de GPUI.

| Pantalla | Resultado observado | Evidencia |
|---|---|---|
| S01 estándar | Operaciones con precedencia, resultado alineado y teclado completo | clone-screens/S01-estandar-es.png; pruebas del motor |
| S02 científica | Multiplicación por teclado y sin(30)=0.5 mediante botones; siete filas visibles en mínimo y grande | S02-cientifica-es.png; S02-cientifica-en.png; S02-minimo-en.png; S02-grande-en.png |
| S03 divisas | 100 USD → 92 EUR; edición ARS a 1200 guardada; alta NZD a 1.6 y eliminación verificadas en state.json temporal | S03-divisas-importe-en.png; S03-anadir-en.png; S03-divisa-anadida-en.png |
| S04 unidades | Longitud y volumen; 1 °C → 33.8 °F | S04-unidades-es.png; S04-unidades-en.png; S04-temperatura-en.png |
| S05 historial | Lista de resultados; formato Tauri y límite de 50 comprobados en tests | S05-historial-es.png; tests de estado |
| S06 ajustes | Textos ES/EN, modos sin recortes, controles compartidos | S06-ajustes-es.png; S06-ajustes-en.png |
| Pantalla completa | Entrada y salida con F11/Escape; teclado científico completo | S02-pantalla-completa-en.png |

Se compiló también Tauri 0.6.2 desde el código actual para revisar la referencia real; su captura local está en screens/S01-tauri-0.6.2-es.png (excluida de Git).

Los perfiles de pruebas se aislaron con XDG_CONFIG_HOME en /tmp; no se usó el historial del usuario. La instrumentación pruebas-ui envía eventos al árbol real de GPUI, sin controlar otras ventanas. No se presenta una captura con un nombre de pantalla como prueba suficiente: se inspeccionaron las imágenes y se comprobaron estados/resultados y los archivos persistidos pertinentes.

El 31 de octubre se completó la revisión pendiente: tema claro, historial vacío, recuperación y borrado de registros, diálogo definitivo, copiar y pegar con wl-copy/wl-paste, maximizar, restaurar y minimizar. Las capturas claras y los diálogos con paleta dinámica están en clone-screens.

Como el escritorio seguía en oscuro, el tema claro se fijó únicamente mediante la instrumentación de pruebas de la propia ventana GPUI. No se cambió el tema global. Se probaron tanto los tokens de fallback como la paleta clara real que escribe Settings. En el ejecutable normal no existe ese control de tema; sigue la apariencia del sistema.

La señal de sonido generada por la calculadora se validó (PCM mono de 48 kHz y 4320 muestras) y se pasó al pw-play real; terminó con código 0 y sin errores. Los datos están en audio-validation.json. Esto comprueba generación y reproducción por PipeWire; no mide la salida acústica del altavoz.

No se instaló el RPM ni se realizó una certificación de igualdad de todos los píxeles entre motores de render.
