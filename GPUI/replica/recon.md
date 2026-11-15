# Reconocimiento de BookOS Calc

Fecha: 30 de octubre de 2026. Original: Tauri 0.6.2. Destino: GPUI 0.7.0.

## Evidencias

| Fuente | Qué demuestra | Estado |
|---|---|---|
| `../../src/index.html` | Seis vistas, teclado estándar y científico, convertidores, historial y ajustes | Observado en código |
| `../../src/main.js` | Operaciones, repetición de igual, 50 registros, tasas manuales, seis categorías de unidades, atajos y pantalla completa | Observado en código |
| `../../src/style.css` | Ventana 380×620, tarjetas, teclas circulares y adaptación a ventanas grandes | Observado en código |
| `../../src-tauri/src/main.rs` | Estado en bookos-calc/state.json, idioma global de BookOS | Observado en código |
| `../../../BookOS-HIG/AI-DESIGN-SYSTEM.md` | Paleta de Settings, tokens, controles de ventana y traducciones | Requisito aportado por el usuario |
| `../../../plantilla-gpui/README.md` y `bookos-ui/src/` | Marco, entradas, tema, menús, avisos y controles compartidos | Observado en código |

## Pantallas y flujos

| ID | Pantalla | Estados y acciones |
|---|---|---|
| S01 | Estándar | Cero, entrada, operador pendiente, resultado, error; teclado, copiar, pegar |
| S02 | Científica | Expresión, DEG/RAD, funciones, constantes, resultado anterior, paréntesis y error |
| S03 | Divisas | Importe, selección de origen/destino, tasas manuales, alta, edición, borrado e importe inválido |
| S04 | Unidades | Longitud, masa, temperatura, volumen, área y tiempo; selección, importe e importe inválido |
| S05 | Historial | Vacío, registros, cargar resultado y borrar |
| S06 | Ajustes | Modo, precisión, miles, sonido, historial; idioma y tema pertenecen a Ajustes de BookOS |

F01: introducir 2 + 3 × 4, evaluar, repetir igual, borrar y recuperar tras error.
F02: seno en grados/radianes, factorial, potencia, raíz y continuación con Ans.
F03: convertir USD/EUR, modificar tasa, añadir y eliminar divisa; rechazar tasas inválidas.
F04: cambiar categoría y convertir cantidades, incluidas temperaturas negativas.
F05: guardar, reiniciar, recuperar historial de Tauri, cargar registro y limpiar.
F06: cambiar preferencias, recuperar foco tras cambios globales de tema/idioma.
F07: pantalla completa, revelar controles, volver con Escape y redimensionar.

## Datos

Se conoce el formato real, no es un modelo inferido: Estado contiene history y settings; cada registro tiene expr, result y t (milisegundos Unix). Se conservan las claves adicionales de Tauri al volver a guardar. La divisa tiene nombre y tasa relativa a USD. Las unidades y factores son datos del original.

## Decisiones

Se usa `bookos-ui` por ruta, con la misma copia local de GPUI de la plantilla. Todo el portado vive en GPUI; Tauri sigue disponible. No hay servicios nuevos, conexión de tasas ni una base de datos aparte.

La HIG prevalece sobre inconsistencias antiguas: el título se centra cuando hay espacio, los controles miden 28×28 con glifo 16×16 y gap de 4, el fundido de página no desliza, y añadir divisa está dentro de la lista. Se añade el interruptor de paleta que exige la HIG. El idioma global se detecta automáticamente, sin copiar el selector local obsoleto. No se reproduce el texto «Más modos próximamente» porque los cuatro modos ya existen.

Las mayores dificultades son conservar los estados del cálculo, encajar siete filas científicas en 340×560 y evitar divergencias entre la plantilla compartida y la HIG.
