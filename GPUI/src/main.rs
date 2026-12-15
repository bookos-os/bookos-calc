mod app;
mod estado;
mod idioma;
mod motor;
#[cfg(feature = "pruebas-ui")]
mod pruebas_ui;
mod sonido;

use bookos_ui::{Recursos, entrada, ventana};
use gpui::{App, AppContext, px, size};

const APP_ID: &str = "bookos-calc";
fn iconos(ruta: &str) -> Option<&'static [u8]> {
    macro_rules! incluir { ($($n:literal),*) => { match ruta { $(concat!("iconos/",$n,".svg")=>Some(include_bytes!(concat!("../assets/iconos/",$n,".svg")).as_slice()),)* _=>None } }; }
    incluir!(
        "ajustes",
        "historial",
        "pantalla",
        "borrar",
        "papelera",
        "intercambiar",
        "atras",
        "anadir"
    )
}
fn main() {
    gpui_platform::application()
        .with_assets(Recursos(iconos))
        .run(|cx: &mut App| {
            cx.bind_keys(entrada::atajos());
            let opciones = ventana::opciones(
                APP_ID,
                size(px(360.), px(580.)),
                size(px(340.), px(560.)),
                cx,
            );
            let ventana = cx.open_window(opciones, |w, cx| cx.new(|cx| app::Vista::nueva(w, cx)));
            if let Err(e) = &ventana {
                eprintln!("No se pudo abrir la calculadora: {e}");
                cx.quit();
                return;
            }
            #[cfg(feature = "pruebas-ui")]
            pruebas_ui::escuchar(ventana.expect("ventana abierta"), cx);
            cx.on_window_closed(|cx, _| cx.quit()).detach();
            cx.activate(true);
        });
}
