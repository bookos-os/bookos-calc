# Arquitectura

Aplicación Linux Wayland nativa, sin WebKit ni GTK. Base: app de plantilla-gpui, dependencia por ruta de bookos-ui y la misma revisión local de GPUI.

- `src/app.rs`: vistas y eventos; entradas, menús, avisos y marco compartidos.
- `src/motor.rs`: cálculo estándar y parser científico sin evaluar código; límite de longitud y profundidad.
- `src/estado.rs`: formato compatible con Tauri, historial limitado a 50, escritura temporal y reemplazo final, conversión de unidades y tasas.
- `src/idioma.rs`: AppLanguage de BookOS, después LC_ALL, LC_MESSAGES y LANG. Español e inglés. Un idioma de sistema no traducido usa inglés. No hay selección local.
- `src/sonido.rs`: tonos PCM cortos mediante pw-play, cuando existe; cola acotada para no acumular pulsaciones.
- `assets/datos.json`: factores y tasas manuales del original, con nombres traducidos. No representan cotizaciones actuales.
- `data/`: mismo app_id, icono y binario que Tauri; nombres del lanzador localizados.

No se editan ni se instalan archivos de otros proyectos. La paleta se lee con Tema de bookos-ui al arrancar, recuperar foco o cambiar apariencia. Sin paleta se usan sus tokens de fallback; el interruptor local desactiva la integración.
