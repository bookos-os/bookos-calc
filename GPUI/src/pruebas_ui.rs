//! Solo se compila con pruebas-ui. Inyecta eventos en la ventana real de GPUI;
//! no mueve el ratón ni envía teclas a otras aplicaciones de la sesión.
use crate::app::Vista;
use gpui::{
    AnyWindowHandle, App, KeyUpEvent, Keystroke, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, PlatformInput, ScrollDelta, ScrollWheelEvent, TouchPhase, WindowHandle, point,
    px, size,
};
use serde::Deserialize;
use std::{path::PathBuf, time::Duration};

#[derive(Deserialize)]
#[serde(tag = "accion")]
enum Orden {
    #[serde(rename = "tecla")]
    Tecla { tecla: String },
    #[serde(rename = "clic")]
    Clic {
        x: f32,
        y: f32,
        #[serde(default)]
        doble: bool,
    },
    #[serde(rename = "mover")]
    Mover { x: f32, y: f32 },
    #[serde(rename = "rueda")]
    Rueda { x: f32, y: f32 },
    #[serde(rename = "tamano")]
    Tamano { ancho: f32, alto: f32 },
    #[serde(rename = "comprobar")]
    Comprobar { resultado: String },
    #[serde(rename = "vista")]
    Vista { pagina: String, modo: String },
    #[serde(rename = "tema")]
    Tema { oscuro: bool },
    #[serde(rename = "cerrar")]
    Cerrar,
}
pub fn escuchar(ventana: WindowHandle<Vista>, cx: &App) {
    let Some(ruta) = std::env::var_os("BOOKOS_CALC_PRUEBAS").map(PathBuf::from) else {
        return;
    };
    let recibo = ruta.with_extension("resultado");
    let any: AnyWindowHandle = ventana.into();
    cx.spawn(async move |cx| {
        loop {
            cx.background_executor()
                .timer(Duration::from_millis(100))
                .await;
            let texto = match std::fs::read_to_string(&ruta) {
                Ok(s) => s,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
                Err(e) => {
                    eprintln!("No se pudo leer la orden de prueba: {e}");
                    break;
                }
            };
            if let Err(e) = std::fs::remove_file(&ruta) {
                eprintln!("No se pudo retirar la orden de prueba: {e}");
                break;
            }
            let orden: Orden = match serde_json::from_str(&texto) {
                Ok(o) => o,
                Err(e) => {
                    eprintln!("Orden de prueba inválida: {e}");
                    break;
                }
            };
            let resultado = match orden {
                Orden::Tema { oscuro } => ventana
                    .update(cx, |v, _, cx| v.tema_de_prueba(oscuro, cx))
                    .map_err(|e| e.to_string()),
                Orden::Vista { pagina, modo } => ventana
                    .read_with(cx, |v, _| v.comprobar_vista(&pagina, &modo))
                    .map_err(|e| e.to_string())
                    .and_then(|r| r),
                Orden::Comprobar { resultado } => ventana
                    .read_with(cx, |v, _| {
                        if v.resultado() == resultado {
                            Ok(())
                        } else {
                            Err(format!(
                                "Se esperaba {resultado}, se obtuvo {}",
                                v.resultado()
                            ))
                        }
                    })
                    .map_err(|e| e.to_string())
                    .and_then(|r| r),
                otra => any
                    .update(cx, |_, w, cx| match otra {
                        Orden::Tecla { tecla } => {
                            let mut keystroke =
                                Keystroke::parse(&tecla).expect("tecla de la prueba válida");
                            if tecla.chars().count() == 1 {
                                keystroke.key_char = Some(tecla);
                            }
                            w.dispatch_keystroke(keystroke.clone(), cx);
                            w.dispatch_event(PlatformInput::KeyUp(KeyUpEvent { keystroke }), cx);
                        }
                        Orden::Clic { x, y, doble } => {
                            let position = point(px(x), px(y));
                            let click_count = if doble { 2 } else { 1 };
                            w.dispatch_event(
                                PlatformInput::MouseMove(MouseMoveEvent {
                                    position,
                                    pressed_button: None,
                                    modifiers: Default::default(),
                                }),
                                cx,
                            );
                            w.dispatch_event(
                                PlatformInput::MouseDown(MouseDownEvent {
                                    position,
                                    button: MouseButton::Left,
                                    click_count,
                                    ..Default::default()
                                }),
                                cx,
                            );
                            w.dispatch_event(
                                PlatformInput::MouseUp(MouseUpEvent {
                                    position,
                                    button: MouseButton::Left,
                                    click_count,
                                    ..Default::default()
                                }),
                                cx,
                            );
                        }
                        Orden::Mover { x, y } => {
                            w.dispatch_event(
                                PlatformInput::MouseMove(MouseMoveEvent {
                                    position: point(px(x), px(y)),
                                    pressed_button: None,
                                    modifiers: Default::default(),
                                }),
                                cx,
                            );
                        }
                        Orden::Rueda { x, y } => {
                            w.dispatch_event(
                                PlatformInput::ScrollWheel(ScrollWheelEvent {
                                    position: point(px(250.), px(450.)),
                                    delta: ScrollDelta::Pixels(point(px(x), px(y))),
                                    modifiers: Default::default(),
                                    touch_phase: TouchPhase::Moved,
                                }),
                                cx,
                            );
                        }
                        Orden::Tamano { ancho, alto } => w.resize(size(px(ancho), px(alto))),
                        Orden::Cerrar => w.remove_window(),
                        Orden::Tema { .. } | Orden::Vista { .. } | Orden::Comprobar { .. } => {
                            unreachable!("las comprobaciones leen fuera del despacho de eventos")
                        }
                    })
                    .map_err(|e| e.to_string()),
            };
            let respuesta = match resultado {
                Ok(()) => "correcto".into(),
                Err(e) => format!("fallo: {e}"),
            };
            if let Err(e) = std::fs::write(&recibo, respuesta) {
                eprintln!("No se pudo guardar el resultado de prueba: {e}");
                break;
            }
        }
    })
    .detach();
}
