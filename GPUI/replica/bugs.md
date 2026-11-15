# Incidencias

Corregidas:

- S3: el resultado aparecía a la izquierda en el primer render GPUI. Se añadió alineación del contenedor; las capturas posteriores muestran expresión y resultado a la derecha.
- S3: el selector de modos se recortaba en ajustes de 380 px. Se adapta en filas sin ocultar ninguna opción; comprobado en ES/EN.
- S2: el manejador podía ignorar Intro cuando el método de entrada entrega también un salto de línea. Las teclas de control tienen precedencia sobre el texto; hay una prueba de regresión.
- S2: la validación de una tasa podía retirar el error de escritura inmediatamente después de un guardado fallido. Se limpia antes de guardar para conservar el fallo de guardado. Revisado en código; la denegación de escritura no se ha simulado en la interfaz.

Las comprobaciones visuales que quedaron pendientes por el bloqueo de sesión se completaron el 31 de octubre: temas claro/oscuro, diálogo definitivo y contraste con la paleta dinámica. Se verificaron también historial, portapapeles externo y controles de ventana. El sonido se validó mediante su señal PCM y la reproducción real de PipeWire; no se midió acústicamente el altavoz. La instalación del RPM queda fuera del alcance. No se afirma una certificación de identidad de todos los píxeles entre WebKit y GPUI.
