# Referencia visual

La referencia es el código Tauri 0.6.2 y AI-DESIGN-SYSTEM.md del usuario. Se usa la copia local de plantilla-gpui/bookos-ui por ruta.

- Ventana inicial 380×620; mínimo 340×560. Marco con radio 20; cabecera de 42. El marco y las asas proceden de la plantilla; la capa superior adapta sus botones a la HIG (28×28, gap 4, SVG 16×16).
- Estándar: cuatro columnas, cinco filas y teclas circulares; cálculo del diámetro limitado por ancho y alto. Tarjeta de resultado alinea números a la derecha.
- Científica: seis columnas y siete filas; igual ocupa dos columnas. Las filas se reducen antes de recortar el teclado. Las ventanas grandes usan las dimensiones y los cambios de forma del CSS original.
- Historial y convertidores conservan tarjetas, orden, contenido y acciones. Los controles nativos de entrada y selección usan los de la plantilla.
- Ajustes usan sus filas, tarjetas, interruptores y selector de precisión. Los cuatro modos se distribuyen en dos filas cuando no caben.
- Colores procedentes de Tema y palette.json; sin paleta se usan los tokens de la plantilla. El contraste de igual y de confirmar divisa usa on_accent.
- Iconos Heroicons Outline de la copia local de BookOS-HIG, con trazo 2. Se conserva el icono de la calculadora ajustando el fondo a rx=80; su PNG se genera a partir del SVG.
- Idioma y tema globales, sin controles locales que compitan con Ajustes de BookOS. La integración con la paleta tiene su propio interruptor persistente.

La inspección visual es una comparación de ventanas renderizadas, no una afirmación de identidad píxel a píxel entre WebKit y el motor tipográfico de GPUI. La plantilla fija métricas propias de fuentes y controles compartidos; las diferencias intencionadas respecto a Tauri están en ../recon.md.
