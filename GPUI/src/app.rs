use crate::{
    estado::{Datos, Divisa, Estado, Modo, convertir_divisa, numero},
    idioma::Idioma,
    motor::{self, Calculadora, Cientifica},
    sonido::Sonido,
};
use bookos_ui::{
    ItemMenu, Menu, Tema, Toast,
    controles::{self, EstiloBoton},
    entrada::{Cambio, Entrada},
    icono, menu, toast, ventana,
};
use gpui::{
    Animation, AnimationExt, AnyElement, ClickEvent, Context, Entity, FocusHandle, Focusable,
    FontWeight, KeyDownEvent, MouseButton, Pixels, Point, SharedString, Window, div, point,
    prelude::*, px,
};
use std::time::Duration;

#[derive(Clone, Copy, PartialEq)]
enum Pagina {
    Calculo,
    Historial,
    Ajustes,
}
#[derive(Clone)]
enum Accion {
    Modo(Modo),
    Divisa(bool, String),
    Unidad(bool, String),
}
struct NuevaDivisa {
    codigo: Entity<Entrada>,
    nombre: Entity<Entrada>,
    tasa: Entity<Entrada>,
}

pub struct Vista {
    tema: Tema,
    idioma: Idioma,
    estado: Estado,
    datos: Datos,
    pagina: Pagina,
    calculadora: Calculadora,
    cientifica: Cientifica,
    foco: FocusHandle,
    menu: Option<Menu<Accion>>,
    toast: Option<Toast>,
    error: Option<String>,
    importe: Entity<Entrada>,
    cantidad: Entity<Entrada>,
    tasas: Vec<(String, Entity<Entrada>)>,
    nueva_divisa: Option<NuevaDivisa>,
    sonido: Sonido,
    cabecera_visible: bool,
    entrada_pagina: usize,
    _subs: Vec<gpui::Subscription>,
    subs_tasas: Vec<gpui::Subscription>,
}
impl Vista {
    pub fn nueva(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let (mut estado, error) = Estado::cargar();
        let datos = Datos::cargar();
        datos.preparar(&mut estado);
        let idioma = Idioma::detectar();
        let tema = Self::tema_actual(estado.settings.paleta_dinamica, window);
        let foco = cx.focus_handle();
        foco.focus(window, cx);
        let importe = cx.new(|cx| Entrada::new("1", "", cx));
        let cantidad = cx.new(|cx| Entrada::new("1", "", cx));
        let subs = vec![
            cx.observe_window_appearance(window, |v, w, cx| v.recargar(w, cx)),
            cx.observe_window_activation(window, |v, w, cx| {
                if w.is_window_active() {
                    v.recargar(w, cx);
                }
            }),
            cx.subscribe(&importe, |_, _, _: &Cambio, cx| cx.notify()),
            cx.subscribe(&cantidad, |_, _, _: &Cambio, cx| cx.notify()),
        ];
        let mut v = Self {
            tema,
            idioma,
            estado,
            datos,
            pagina: Pagina::Calculo,
            calculadora: Calculadora::nueva(),
            cientifica: Cientifica::nueva(),
            foco,
            menu: None,
            toast: None,
            error: error.map(|e| {
                format!(
                    "{}: {e}",
                    idioma.t(
                        "No se pudo leer el historial guardado",
                        "Could not read saved history"
                    )
                )
            }),
            importe,
            cantidad,
            tasas: Vec::new(),
            nueva_divisa: None,
            sonido: Sonido::nuevo(),
            cabecera_visible: false,
            entrada_pagina: 0,
            _subs: subs,
            subs_tasas: Vec::new(),
        };
        v.preparar_tasas(cx);
        v.colorear(cx);
        v
    }
    fn t(&self, es: &'static str, en: &'static str) -> &'static str {
        self.idioma.t(es, en)
    }
    fn tema_actual(dinamica: bool, w: &Window) -> Tema {
        if dinamica {
            Tema::para_ventana("auto", w)
        } else if matches!(
            w.appearance(),
            gpui::WindowAppearance::Dark | gpui::WindowAppearance::VibrantDark
        ) {
            Tema::oscuro()
        } else {
            Tema::claro()
        }
    }
    fn recargar(&mut self, w: &Window, cx: &mut Context<Self>) {
        self.idioma = Idioma::detectar();
        self.tema = Self::tema_actual(self.estado.settings.paleta_dinamica, w);
        self.colorear(cx);
        cx.notify();
    }
    fn colorear(&self, cx: &mut Context<Self>) {
        let actualizar = |e: &Entity<Entrada>, cx: &mut Context<Self>| {
            e.update(cx, |e, _| {
                e.color_pista = self.tema.tx2;
                e.color_cursor = self.tema.blue;
            })
        };
        actualizar(&self.importe, cx);
        actualizar(&self.cantidad, cx);
        for (_, e) in &self.tasas {
            actualizar(e, cx);
        }
        if let Some(n) = &self.nueva_divisa {
            actualizar(&n.codigo, cx);
            actualizar(&n.nombre, cx);
            actualizar(&n.tasa, cx);
        }
    }
    fn guardar(&mut self, cx: &mut Context<Self>) {
        if let Err(e) = self.estado.guardar() {
            self.error = Some(format!(
                "{}: {e}",
                self.t(
                    "No se pudieron guardar los cambios",
                    "Could not save changes"
                )
            ));
        }
        cx.notify();
    }
    fn aviso(&mut self, s: impl Into<SharedString>, error: bool, cx: &mut Context<Self>) {
        toast::mostrar(|v: &mut Self| &mut v.toast, self, s, error, cx);
    }
    fn navegar(&mut self, p: Pagina, w: &mut Window, cx: &mut Context<Self>) {
        if w.is_fullscreen() && p != Pagina::Calculo {
            return;
        }
        if self.pagina != p {
            self.entrada_pagina += 1;
        }
        self.pagina = p;
        self.menu = None;
        self.foco.focus(w, cx);
        cx.notify();
    }
    fn cambiar_modo(&mut self, m: Modo, w: &mut Window, cx: &mut Context<Self>) {
        if self.estado.settings.mode != m {
            self.entrada_pagina += 1;
        }
        self.estado.settings.mode = m;
        self.pagina = Pagina::Calculo;
        self.menu = None;
        self.foco.focus(w, cx);
        self.guardar(cx);
    }
    fn pulsar(&mut self, k: &str, cx: &mut Context<Self>) {
        if self.estado.settings.key_sound {
            self.sonido.tocar(k);
        }
        let a = &mut self.estado.settings;
        let registro = if a.mode == Modo::Scientific {
            if k == "deg" {
                a.angle_unit = if a.angle_unit == "deg" { "rad" } else { "deg" }.into();
                self.guardar(cx);
                return;
            }
            self.cientifica
                .pulsar(k, a.angle_unit != "rad", a.precision)
        } else {
            self.calculadora.pulsar(k, a.precision)
        };
        if let Some((expr, result)) = registro {
            self.estado.registrar(expr, result);
            self.guardar(cx);
        }
        cx.notify();
    }
    #[cfg(feature = "pruebas-ui")]
    pub(crate) fn tema_de_prueba(&mut self, oscuro: bool, cx: &mut Context<Self>) {
        self.tema = if self.estado.settings.paleta_dinamica {
            Tema::cargar(oscuro)
        } else if oscuro {
            Tema::oscuro()
        } else {
            Tema::claro()
        };
        self.colorear(cx);
        cx.notify();
    }

    #[cfg(feature = "pruebas-ui")]
    pub(crate) fn comprobar_vista(&self, pagina: &str, modo: &str) -> Result<(), String> {
        let actual = match self.pagina {
            Pagina::Calculo => "calculo",
            Pagina::Historial => "historial",
            Pagina::Ajustes => "ajustes",
        };
        let modo_actual = match self.estado.settings.mode {
            Modo::Standard => "standard",
            Modo::Scientific => "scientific",
            Modo::Currency => "currency",
            Modo::Units => "units",
        };
        if actual == pagina && modo_actual == modo {
            Ok(())
        } else {
            Err(format!(
                "Vista esperada {pagina}/{modo}; vista real {actual}/{modo_actual}"
            ))
        }
    }
    pub(crate) fn resultado(&self) -> &str {
        if self.estado.settings.mode == Modo::Scientific {
            &self.cientifica.resultado
        } else {
            &self.calculadora.actual
        }
    }
    fn copiar(&mut self, cx: &mut Context<Self>) {
        let s = self.resultado().to_owned();
        if s == "Error" {
            return;
        }
        cx.write_to_clipboard(gpui::ClipboardItem::new_string(s.clone()));
        self.aviso(format!("{}: {s}", self.t("Copiado", "Copied")), false, cx);
    }
    fn pegar(&mut self, cx: &mut Context<Self>) {
        let n = cx
            .read_from_clipboard()
            .and_then(|c| c.text())
            .and_then(|s| numero(&s));
        if let Some(n) = n {
            let p = self.estado.settings.precision;
            if self.estado.settings.mode == Modo::Scientific {
                self.cientifica = Cientifica::nueva();
                let s = motor::formato(n, p);
                self.cientifica.tokens.push((s.clone(), s));
            } else {
                self.calculadora.pegar(n, p);
            }
            cx.notify();
        } else {
            self.aviso(
                self.t(
                    "El portapapeles no contiene un número válido",
                    "Clipboard does not contain a valid number",
                ),
                true,
                cx,
            );
        }
    }
    fn teclado(&mut self, e: &KeyDownEvent, w: &mut Window, cx: &mut Context<Self>) {
        let k = e.keystroke.key.as_str();
        let modificador = e.keystroke.modifiers.control || e.keystroke.modifiers.platform;
        if k == "tab" {
            if e.keystroke.modifiers.shift {
                w.focus_prev(cx);
            } else {
                w.focus_next(cx);
            }
            cx.stop_propagation();
            return;
        }
        if k == "f11" {
            self.pantalla_completa(w, cx);
            cx.stop_propagation();
            return;
        }
        if k == "escape" {
            if self.nueva_divisa.take().is_some() {
                self.foco.focus(w, cx);
                cx.notify();
                return;
            }
            if self.menu.take().is_some() {
                cx.notify();
                return;
            }
            if w.is_fullscreen() {
                self.pantalla_completa(w, cx);
                return;
            }
            if self.pagina != Pagina::Calculo {
                self.navegar(Pagina::Calculo, w, cx);
                return;
            }
        }
        if modificador {
            match k {
                "q" => w.remove_window(),
                "h" => self.navegar(
                    if self.pagina == Pagina::Historial {
                        Pagina::Calculo
                    } else {
                        Pagina::Historial
                    },
                    w,
                    cx,
                ),
                "," | "." => self.navegar(
                    if self.pagina == Pagina::Ajustes {
                        Pagina::Calculo
                    } else {
                        Pagina::Ajustes
                    },
                    w,
                    cx,
                ),
                "c" if self.foco.is_focused(w) => self.copiar(cx),
                "v" if self.foco.is_focused(w) => self.pegar(cx),
                _ => return,
            }
            cx.stop_propagation();
            return;
        }
        if !self.foco.is_focused(w)
            || self.pagina != Pagina::Calculo
            || !matches!(self.estado.settings.mode, Modo::Standard | Modo::Scientific)
        {
            return;
        }
        let tecla = tecla_calculadora(k, e.keystroke.key_char.as_deref());
        if (tecla.len() == 1 && tecla.as_bytes()[0].is_ascii_digit())
            || matches!(
                tecla,
                "+" | "−" | "×" | "÷" | "=" | "borrar" | "C" | "." | "%" | "(" | ")"
            )
        {
            self.pulsar(tecla, cx);
            w.prevent_default();
            cx.stop_propagation();
        }
    }
    fn pantalla_completa(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.pagina = Pagina::Calculo;
        self.cabecera_visible = false;
        w.toggle_fullscreen();
        cx.notify();
    }
    fn abrir_modos(&mut self, pos: Point<Pixels>, cx: &mut Context<Self>) {
        let items = Modo::TODOS
            .into_iter()
            .map(|m| ItemMenu::Boton {
                icono: None,
                etiqueta: m.titulo(self.idioma).into(),
                atajo: None,
                activo: m == self.estado.settings.mode,
                peligro: false,
                deshabilitado: false,
                accion: Accion::Modo(m),
            })
            .collect();
        menu::abrir(|v: &mut Self| &mut v.menu, self, pos, false, items, cx);
    }
    fn elegir(&mut self, a: Accion, w: &mut Window, cx: &mut Context<Self>) {
        match a {
            Accion::Modo(m) => self.cambiar_modo(m, w, cx),
            Accion::Divisa(desde, c) => {
                if desde {
                    self.estado.settings.rate_from = c;
                } else {
                    self.estado.settings.rate_to = c;
                }
                self.guardar(cx);
            }
            Accion::Unidad(desde, c) => {
                if desde {
                    self.estado.settings.unit_from = Some(c);
                } else {
                    self.estado.settings.unit_to = Some(c);
                }
                self.guardar(cx);
            }
        }
        self.foco.focus(w, cx);
    }
    fn boton_icono(
        &self,
        id: &'static str,
        nombre: &'static str,
        etiqueta: &'static str,
        activo: bool,
        cx: &Context<Self>,
        accion: fn(&mut Self, &mut Window, &mut Context<Self>),
    ) -> AnyElement {
        let tm = self.tema;
        div()
            .id(id)
            .focusable()
            .focus_visible(move |s| s.bg(tm.hov))
            .size(px(28.))
            .flex_none()
            .rounded(px(6.))
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .bg(if activo {
                tm.hov
            } else {
                gpui::transparent_black()
            })
            .hover(move |s| s.bg(tm.hov))
            .tooltip(move |_, cx| cx.new(|_| Ayuda(etiqueta, tm)).into())
            .child(icono(
                nombre,
                16.,
                if activo { tm.blue } else { tm.tx.opacity(0.55) },
            ))
            .on_click(cx.listener(move |v, _, w, cx| accion(v, w, cx)))
            .into_any_element()
    }
    fn barra(&self, w: &Window, cx: &Context<Self>) -> AnyElement {
        let tm = self.tema;
        let maximizada = w.is_maximized();
        let ancho = f32::from(w.viewport_size().width);
        let titulo = match self.pagina {
            Pagina::Historial => self.t("Historial", "History"),
            Pagina::Ajustes => self.t("Ajustes", "Settings"),
            Pagina::Calculo => {
                if self.estado.settings.mode == Modo::Standard {
                    self.t("Calculadora", "Calculator")
                } else {
                    self.estado.settings.mode.titulo(self.idioma)
                }
            }
        };
        let wm = |id: &'static str,
                  svg: &'static str,
                  cerrar: bool,
                  etiqueta: &'static str,
                  accion: fn(&mut Window)| {
            let grupo: SharedString = format!("wm-{id}").into();
            div()
                .id(id)
                .group(grupo.clone())
                .size(px(28.))
                .flex_none()
                .rounded(px(6.))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(move |s| {
                    s.bg(if cerrar {
                        tm.red
                    } else {
                        tm.tx.opacity(if tm.oscuro { 0.17 } else { 0.14 })
                    })
                })
                .tooltip(move |_, cx| cx.new(|_| Ayuda(etiqueta, tm)).into())
                .child(
                    icono(
                        svg,
                        16.,
                        tm.tx
                            .opacity(if w.is_window_active() { 0.55 } else { 0.30 }),
                    )
                    .group_hover(grupo, move |s| {
                        s.text_color(if cerrar { gpui::white() } else { tm.tx })
                    }),
                )
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_click(move |_, w, _| accion(w))
        };
        div()
            .id("cabecera-calculadora")
            .absolute()
            .top(px(1.))
            .left(px(1.))
            .right(px(1.))
            .h(px(41.))
            .px(px(6.))
            .rounded_t(px(20.))
            .bg(tm.bg)
            .flex()
            .items_center()
            .on_mouse_down(MouseButton::Left, |e, w, _| {
                if e.click_count == 2 {
                    w.zoom_window()
                } else {
                    w.start_window_move()
                }
            })
            .when(ancho > 650., |d| {
                d.child(
                    div()
                        .absolute()
                        .inset_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_size(px(13.))
                        .text_color(tm.tx2)
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(titulo),
                )
            })
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .flex_1()
                    .min_w_0()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .child(
                        div()
                            .id("modo")
                            .focusable()
                            .focus_visible(move |s| s.bg(tm.hov))
                            .ml(px(6.))
                            .px(px(9.))
                            .py(px(4.))
                            .rounded(px(13.))
                            .bg(tm.sbg)
                            .text_size(px(11.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .cursor_pointer()
                            .flex()
                            .items_center()
                            .gap(px(5.))
                            .child(self.estado.settings.mode.titulo(self.idioma))
                            .child(icono("chevron", 11., tm.tx2))
                            .on_click(cx.listener(|v, e: &ClickEvent, _, cx| {
                                v.abrir_modos(point(e.position().x, px(42.)), cx);
                            })),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(1.))
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .child(self.boton_icono(
                        "ajustes",
                        "ajustes",
                        self.t("Ajustes", "Settings"),
                        self.pagina == Pagina::Ajustes,
                        cx,
                        |v, w, cx| {
                            v.navegar(
                                if v.pagina == Pagina::Ajustes {
                                    Pagina::Calculo
                                } else {
                                    Pagina::Ajustes
                                },
                                w,
                                cx,
                            )
                        },
                    ))
                    .child(self.boton_icono(
                        "historial",
                        "historial",
                        self.t("Historial", "History"),
                        self.pagina == Pagina::Historial,
                        cx,
                        |v, w, cx| {
                            v.navegar(
                                if v.pagina == Pagina::Historial {
                                    Pagina::Calculo
                                } else {
                                    Pagina::Historial
                                },
                                w,
                                cx,
                            )
                        },
                    ))
                    .child(self.boton_icono(
                        "pantalla",
                        "pantalla",
                        self.t("Pantalla completa", "Fullscreen"),
                        false,
                        cx,
                        Self::pantalla_completa,
                    ))
                    .child(
                        div()
                            .ml(px(4.))
                            .flex()
                            .gap(px(4.))
                            .child(wm(
                                "minimizar",
                                "ventana-minimizar",
                                false,
                                self.t("Minimizar", "Minimize"),
                                |w| w.minimize_window(),
                            ))
                            .child(wm(
                                "maximizar",
                                if maximizada {
                                    "ventana-restaurar"
                                } else {
                                    "ventana-maximizar"
                                },
                                false,
                                self.t("Maximizar", "Maximize"),
                                |w| w.zoom_window(),
                            ))
                            .child(wm(
                                "cerrar",
                                "ventana-cerrar",
                                true,
                                self.t("Cerrar", "Close"),
                                |w| w.remove_window(),
                            )),
                    ),
            )
            .into_any_element()
    }
    fn calculo(&self, w: &Window, cx: &Context<Self>) -> AnyElement {
        let cientifica = self.estado.settings.mode == Modo::Scientific;
        let vp = w.viewport_size();
        let ancho = f32::from(vp.width);
        let alto = f32::from(vp.height) - if w.is_fullscreen() { 0. } else { 42. };
        let grande = ancho >= 700. && alto + 42. >= 680.;
        let margen = if grande { 28. } else { 20. };
        let superior = if grande { 14. } else { 8. };
        let inferior = if grande { 24. } else { 22. };
        let hueco = alto - superior - inferior;
        let ancho_util = ancho - 2. * margen;
        let k = 84f32
            .min((ancho_util - 30.) / 4.)
            .min((hueco - 114.) / 5.76)
            .max(24.);
        let gap = if cientifica {
            7.
        } else if grande && ancho >= 1500. && alto + 42. >= 900. {
            14.
        } else if grande && ancho >= 1100. && alto + 42. >= 780. {
            12.
        } else {
            10.
        };
        let filas = if cientifica { 7. } else { 5. };
        let altura_tecla = if cientifica {
            48f32.min((hueco - 189.) / 7.).max(24.)
        } else if grande {
            if ancho >= 1500. && alto + 42. >= 900. {
                84.
            } else if ancho >= 1100. && alto + 42. >= 780. {
                76.
            } else {
                68.
            }
        } else {
            k
        };
        let altura_tecla = if grande && cientifica {
            84f32.min((hueco - 304.) / 7.).max(24.)
        } else {
            altura_tecla
        };
        let ancho_marco = if grande {
            ancho_util
        } else if cientifica {
            ancho_util.min(680.)
        } else {
            4. * k + 30.
        };
        let ancho_tecla = (ancho_marco - (if cientifica { 5. } else { 3. }) * gap)
            / (if cientifica { 6. } else { 4. });
        let tm = self.tema;
        let resultado = motor::miles(self.resultado(), self.estado.settings.thousands);
        let expresion = if cientifica {
            self.cientifica.expresion()
        } else {
            self.calculadora.expresion.clone()
        };
        let base = if grande {
            120f32.min((alto + 42.) * 0.16)
        } else if cientifica {
            57.6
        } else {
            k * 0.72
        };
        let fuente = if resultado.len() > 14 {
            base * 0.5833
        } else if resultado.len() > 10 {
            base * 0.7639
        } else {
            base
        };
        let estandar: &[&[&str]] = &[
            &["C", "±", "%", "÷"],
            &["7", "8", "9", "×"],
            &["4", "5", "6", "−"],
            &["1", "2", "3", "+"],
            &["borrar", "0", ".", "="],
        ];
        let cientifico: &[&[&str]] = &[
            &["deg", "sin", "cos", "tan", "ln", "log"],
            &["(", ")", "π", "e", "x²", "xʸ"],
            &["√", "1/x", "!", "C", "±", "÷"],
            &["abs", "7", "8", "9", "%", "×"],
            &["exp", "4", "5", "6", "borrar", "−"],
            &["mod", "1", "2", "3", ".", "+"],
            &["ans", "0", "ee", "00", "="],
        ];
        let filas_teclas = if cientifica { cientifico } else { estandar };
        div()
            .size_full()
            .px(px(margen))
            .pt(px(superior))
            .pb(px(inferior))
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .w(px(ancho_marco))
                    .h_full()
                    .max_h(px(if cientifica {
                        780.
                    } else if grande {
                        hueco
                    } else {
                        720.
                    }))
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .flex_1()
                            .min_h_0()
                            .mb(px(if grande { 16. } else { 14. }))
                            .rounded(px(22.))
                            .bg(tm.card)
                            .px(px(if grande { 22. } else { 20. }))
                            .pt(px(12.))
                            .pb(px(if grande { 20. } else { 14. }))
                            .flex()
                            .flex_col()
                            .justify_end()
                            .overflow_hidden()
                            .child(
                                div()
                                    .id("expresion")
                                    .flex()
                                    .justify_end()
                                    .w_full()
                                    .overflow_x_scroll()
                                    .text_right()
                                    .text_size(px(if grande {
                                        26f32.min((alto + 42.) * 0.03)
                                    } else {
                                        18.
                                    }))
                                    .text_color(tm.tx2)
                                    .font_weight(FontWeight::MEDIUM)
                                    .min_h(px(24.))
                                    .child(expresion),
                            )
                            .child(
                                div()
                                    .id("resultado")
                                    .flex()
                                    .justify_end()
                                    .mt(px(6.))
                                    .w_full()
                                    .overflow_x_scroll()
                                    .text_right()
                                    .text_size(px(fuente))
                                    .line_height(px(fuente * 1.05))
                                    .font_weight(FontWeight::NORMAL)
                                    .cursor_pointer()
                                    .text_color(if self.resultado() == "Error" {
                                        tm.red
                                    } else {
                                        tm.tx
                                    })
                                    .on_click(cx.listener(|v, _, _, cx| v.copiar(cx)))
                                    .child(resultado),
                            ),
                    )
                    .child(
                        div()
                            .flex_none()
                            .flex()
                            .flex_col()
                            .gap(px(gap))
                            .h(px(filas * altura_tecla + (filas - 1.) * gap))
                            .children(filas_teclas.iter().enumerate().map(|(fila, teclas)| {
                                div().flex().gap(px(gap)).h(px(altura_tecla)).children(
                                    teclas.iter().enumerate().map(|(col, &k)| {
                                        let operador = matches!(k, "+" | "−" | "×" | "÷");
                                        let funcion = if cientifica {
                                            !matches!(
                                                k,
                                                "0" | "1"
                                                    | "2"
                                                    | "3"
                                                    | "4"
                                                    | "5"
                                                    | "6"
                                                    | "7"
                                                    | "8"
                                                    | "9"
                                                    | "00"
                                                    | "."
                                            )
                                        } else {
                                            matches!(k, "C" | "±" | "%")
                                        };
                                        let seleccionado = k == "="
                                            || (!cientifica && self.calculadora.operador_activo(k));
                                        let color = if seleccionado {
                                            tm.on_accent
                                        } else if k == "borrar" {
                                            tm.red
                                        } else if operador || funcion {
                                            tm.blue
                                        } else {
                                            tm.tx
                                        };
                                        let texto = match k {
                                            "deg" => self.estado.settings.angle_unit.to_uppercase(),
                                            "!" => "n!".into(),
                                            "abs" => "|x|".into(),
                                            "exp" => "EXP".into(),
                                            "ans" => "Ans".into(),
                                            "ee" => "·10ⁿ".into(),
                                            _ => k.into(),
                                        };
                                        div()
                                            .id(("tecla", fila * 6 + col))
                                            .focusable()
                                            .focus_visible(move |s| {
                                                s.border_2().border_color(tm.blue)
                                            })
                                            .w(px(if cientifica && k == "=" {
                                                ancho_tecla * 2. + gap
                                            } else {
                                                ancho_tecla
                                            }))
                                            .h(px(altura_tecla))
                                            .flex_none()
                                            .rounded(px(if grande {
                                                if ancho >= 1500. {
                                                    22.
                                                } else if ancho >= 1100. {
                                                    20.
                                                } else {
                                                    18.
                                                }
                                            } else {
                                                999.
                                            }))
                                            .bg(if seleccionado { tm.blue } else { tm.card })
                                            .text_color(color)
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .cursor_pointer()
                                            .font_weight(if operador || k == "=" {
                                                FontWeight::SEMIBOLD
                                            } else {
                                                FontWeight::MEDIUM
                                            })
                                            .text_size(px(if cientifica {
                                                if operador || k == "=" {
                                                    18.
                                                } else if funcion {
                                                    13.
                                                } else {
                                                    16.
                                                }
                                            } else if grande {
                                                if k == "=" { 24. } else { 20. }
                                            } else {
                                                k_len_tamano(k, ancho_tecla)
                                            }))
                                            .hover(move |s| {
                                                s.bg(if seleccionado {
                                                    tm.blue.opacity(0.90)
                                                } else {
                                                    bookos_ui::tema::mezclar(tm.card, tm.tx, 0.92)
                                                })
                                            })
                                            .active(move |s| s.bg(tm.act))
                                            .on_click(cx.listener(move |v, _, w, cx| {
                                                v.foco.focus(w, cx);
                                                v.pulsar(k, cx);
                                            }))
                                            .child(if k == "borrar" {
                                                icono(
                                                    "borrar",
                                                    if cientifica { 18. } else { 20. },
                                                    color,
                                                )
                                                .into_any_element()
                                            } else {
                                                div().child(texto).into_any_element()
                                            })
                                    }),
                                )
                            })),
                    ),
            )
            .into_any_element()
    }
    fn titulo(&self, t: &'static str, cx: &Context<Self>) -> AnyElement {
        div()
            .flex()
            .items_center()
            .gap(px(10.))
            .mt(px(14.))
            .mb(px(12.))
            .child(self.boton_icono(
                "volver",
                "atras",
                self.t("Volver", "Back"),
                false,
                cx,
                |v, w, cx| v.navegar(Pagina::Calculo, w, cx),
            ))
            .child(
                div()
                    .text_size(px(22.))
                    .font_weight(FontWeight::BOLD)
                    .child(t),
            )
            .into_any_element()
    }
    fn historial(&self, cx: &Context<Self>) -> AnyElement {
        let tm = self.tema;
        let lista = div()
            .id("lista-historial")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .rounded(px(22.))
            .bg(tm.card)
            .children(self.estado.history.iter().enumerate().map(|(i, h)| {
                div()
                    .id(("registro", i))
                    .focusable()
                    .focus_visible(move |s| s.bg(tm.hov))
                    .px(px(18.))
                    .py(px(14.))
                    .flex()
                    .flex_col()
                    .items_end()
                    .gap(px(2.))
                    .cursor_pointer()
                    .when(i > 0, |d| d.border_t(px(0.5)).border_color(tm.div))
                    .hover(move |s| s.bg(tm.hov))
                    .child(
                        div()
                            .text_size(px(13.))
                            .text_color(tm.tx2)
                            .child(h.expr.clone()),
                    )
                    .child(
                        div()
                            .text_size(px(21.))
                            .font_weight(FontWeight::MEDIUM)
                            .child(h.result.clone()),
                    )
                    .on_click(cx.listener(move |v, _, w, cx| {
                        let s = v.estado.history[i].result.clone();
                        v.calculadora.cargar(&s);
                        v.estado.settings.mode = Modo::Standard;
                        v.navegar(Pagina::Calculo, w, cx);
                        v.guardar(cx);
                    }))
            }));
        div()
            .size_full()
            .px(px(18.))
            .pb(px(18.))
            .flex()
            .flex_col()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(self.titulo(self.t("Historial", "History"), cx))
                    .child(self.boton_icono(
                        "limpiar-historial",
                        "papelera",
                        self.t("Limpiar historial", "Clear history"),
                        false,
                        cx,
                        |v, _, cx| {
                            v.estado.history.clear();
                            v.guardar(cx);
                        },
                    )),
            )
            .child(if self.estado.history.is_empty() {
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(px(14.))
                    .text_color(tm.tx2)
                    .child(icono("historial", 44., tm.tx2))
                    .child(self.t("Sin operaciones todavía", "No calculations yet"))
                    .into_any_element()
            } else {
                lista.into_any_element()
            })
            .into_any_element()
    }
    fn ajustes(&self, cx: &Context<Self>) -> AnyElement {
        let tm = self.tema;
        let i = self.idioma;
        let a = &self.estado.settings;
        let modos = Modo::TODOS.map(|m| m.titulo(i));
        let elegido = Modo::TODOS
            .iter()
            .position(|m| *m == a.mode)
            .expect("modo del catálogo");
        let precision = match a.precision {
            6 => 0,
            10 => 1,
            _ => 2,
        };
        let mut filas = vec![
            controles::fila_bajo(
                &tm,
                "fila-modo",
                self.t("Tipo", "Type"),
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(3.))
                    .p(px(3.))
                    .rounded(px(12.))
                    .bg(tm.sbg)
                    .children(modos.into_iter().enumerate().map(|(j, etiqueta)| {
                        div()
                            .id(("modo-ajustes", j))
                            .focusable()
                            .min_w(px(112.))
                            .flex_1()
                            .px(px(12.))
                            .py(px(6.))
                            .rounded(px(10.))
                            .text_center()
                            .text_size(px(13.))
                            .font_weight(FontWeight::MEDIUM)
                            .cursor_pointer()
                            .bg(if j == elegido {
                                tm.card
                            } else {
                                gpui::transparent_black()
                            })
                            .text_color(if j == elegido { tm.blue } else { tm.tx2 })
                            .focus_visible(move |s| s.bg(tm.hov))
                            .child(etiqueta)
                            .on_click(cx.listener(move |v, _, _, cx| {
                                v.estado.settings.mode = Modo::TODOS[j];
                                v.guardar(cx);
                            }))
                    })),
            ),
            controles::fila(
                &tm,
                "fila-precision",
                self.t("Precisión decimal", "Decimal precision"),
                Some(
                    self.t(
                        "Dígitos significativos en resultado",
                        "Significant digits in result",
                    )
                    .into(),
                ),
                Some(
                    controles::segmentado(
                        &tm,
                        "precision",
                        &["6", "10", "12"],
                        precision,
                        cx,
                        |v, n, cx| {
                            v.estado.settings.precision = [6, 10, 12][n];
                            if let Some(n) = numero(&v.calculadora.actual) {
                                v.calculadora.actual =
                                    motor::formato(n, v.estado.settings.precision);
                            }
                            if let Some(n) = numero(&v.cientifica.resultado) {
                                v.cientifica.resultado =
                                    motor::formato(n, v.estado.settings.precision);
                            }
                            v.guardar(cx);
                        },
                    )
                    .into_any_element(),
                ),
            ),
            controles::fila(
                &tm,
                "fila-miles",
                self.t("Separador de miles", "Thousands separator"),
                Some(self.t("Formato 1,234,567.89", "Format 1,234,567.89").into()),
                Some(
                    controles::interruptor(
                        &tm,
                        "miles",
                        a.thousands,
                        cx.listener(|v, _, _, cx| {
                            v.estado.settings.thousands = !v.estado.settings.thousands;
                            v.guardar(cx);
                        }),
                    )
                    .into_any_element(),
                ),
            ),
        ];
        if self.sonido.disponible() {
            filas.push(controles::fila(
                &tm,
                "fila-sonido",
                self.t("Sonido de tecla", "Key sound"),
                Some(self.t("Tono suave al pulsar", "Soft tone on press").into()),
                Some(
                    controles::interruptor(
                        &tm,
                        "sonido",
                        a.key_sound,
                        cx.listener(|v, _, _, cx| {
                            v.estado.settings.key_sound = !v.estado.settings.key_sound;
                            v.guardar(cx);
                        }),
                    )
                    .into_any_element(),
                ),
            ));
        }
        div()
            .id("pagina-ajustes")
            .size_full()
            .px(px(20.))
            .pb(px(20.))
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .child(
                div()
                    .w_full()
                    .max_w(px(640.))
                    .mx_auto()
                    .child(self.titulo(self.t("Ajustes", "Settings"), cx))
                    .child(controles::seccion(&tm, self.t("Apariencia", "Appearance")))
                    .child(controles::tarjeta(
                        &tm,
                        vec![controles::fila(
                            &tm,
                            "fila-paleta",
                            self.t("Paleta dinámica", "Dynamic palette"),
                            Some(
                                self.t(
                                    "Usa los colores de Ajustes de BookOS",
                                    "Use the colours from BookOS Settings",
                                )
                                .into(),
                            ),
                            Some(
                                controles::interruptor(
                                    &tm,
                                    "paleta",
                                    a.paleta_dinamica,
                                    cx.listener(|v, _, w, cx| {
                                        v.estado.settings.paleta_dinamica =
                                            !v.estado.settings.paleta_dinamica;
                                        v.recargar(w, cx);
                                        v.guardar(cx);
                                    }),
                                )
                                .into_any_element(),
                            ),
                        )],
                    ))
                    .child(controles::seccion(&tm, self.t("Calculadora", "Calculator")))
                    .child(controles::tarjeta(&tm, filas))
                    .child(controles::seccion(&tm, self.t("Datos", "Data")))
                    .child(controles::tarjeta(
                        &tm,
                        vec![
                            controles::fila(
                                &tm,
                                "limpiar",
                                self.t("Limpiar historial", "Clear history"),
                                Some(
                                    format!(
                                        "{} {}",
                                        self.estado.history.len(),
                                        self.t("entradas guardadas", "saved entries")
                                    )
                                    .into(),
                                ),
                                None,
                            )
                            .text_color(tm.red)
                            .cursor_pointer()
                            .hover(move |s| s.bg(tm.hov))
                            .on_click(cx.listener(|v, _, _, cx| {
                                v.estado.history.clear();
                                v.guardar(cx);
                            })),
                        ],
                    ))
                    .child(controles::seccion(&tm, self.t("Acerca de", "About")))
                    .child(controles::tarjeta(
                        &tm,
                        vec![controles::fila(
                            &tm,
                            "acerca",
                            "BookOS Calc",
                            Some(
                                format!(
                                    "{} {} · BookOS · GPUI",
                                    self.t("Versión", "Version"),
                                    env!("CARGO_PKG_VERSION")
                                )
                                .into(),
                            ),
                            None,
                        )],
                    )),
            )
            .into_any_element()
    }
    fn preparar_tasas(&mut self, cx: &mut Context<Self>) {
        self.tasas.clear();
        self.subs_tasas.clear();
        for (c, r) in self
            .estado
            .settings
            .rates
            .as_ref()
            .expect("tasas inicializadas")
        {
            let e = cx.new(|cx| Entrada::new(r.rate.to_string(), "", cx));
            let codigo = c.clone();
            self.subs_tasas
                .push(cx.subscribe(&e, move |v, e, _: &Cambio, cx| {
                    let valor = numero(e.read(cx).texto()).filter(|n| *n > 0.);
                    if let Some(n) = valor {
                        v.error = None;
                        if let Some(r) = v
                            .estado
                            .settings
                            .rates
                            .as_mut()
                            .and_then(|r| r.get_mut(&codigo))
                        {
                            r.rate = n;
                            v.guardar(cx);
                        }
                    } else {
                        v.error = Some(
                            v.t(
                                "La tasa debe ser un número mayor que cero",
                                "The rate must be a number greater than zero",
                            )
                            .into(),
                        );
                    }
                    cx.notify();
                }));
            self.tasas.push((c.clone(), e));
        }
    }
    fn divisa_elegida(&self, desde: bool) -> &str {
        let a = &self.estado.settings;
        let r = a.rates.as_ref().expect("tasas inicializadas");
        let c = if desde { &a.rate_from } else { &a.rate_to };
        if r.contains_key(c) {
            c
        } else {
            r.keys()
                .nth(if desde { 0 } else { 1 })
                .expect("al menos dos divisas")
        }
    }
    fn unidades_elegidas(&self) -> (&str, &str) {
        let a = &self.estado.settings;
        let unidades = &self.datos.units[&a.unit_cat].items;
        let elegir = |c: Option<&str>, indice| {
            unidades
                .iter()
                .find(|u| Some(u.code.as_str()) == c)
                .unwrap_or(&unidades[indice])
                .code
                .as_str()
        };
        (
            elegir(a.unit_from.as_deref(), 0),
            elegir(a.unit_to.as_deref(), 1),
        )
    }
    fn abrir_selector(&mut self, desde: bool, pos: Point<Pixels>, cx: &mut Context<Self>) {
        let items = if self.estado.settings.mode == Modo::Currency {
            self.estado
                .settings
                .rates
                .as_ref()
                .expect("tasas inicializadas")
                .iter()
                .map(|(c, r)| {
                    let nombre = self.nombre_divisa(c, r);
                    ItemMenu::boton(format!("{c} — {nombre}"), Accion::Divisa(desde, c.clone()))
                })
                .collect()
        } else {
            self.datos.units[&self.estado.settings.unit_cat]
                .items
                .iter()
                .map(|u| {
                    ItemMenu::boton(
                        format!("{} — {}", u.code, self.idioma.nombre(&u.name, &u.en)),
                        Accion::Unidad(desde, u.code.clone()),
                    )
                })
                .collect()
        };
        menu::abrir(|v: &mut Self| &mut v.menu, self, pos, false, items, cx);
    }
    fn nombre_divisa<'a>(&'a self, c: &str, r: &'a Divisa) -> &'a str {
        self.datos
            .rates
            .get(c)
            .filter(|base| base.name == r.name)
            .map_or(r.name.as_str(), |base| {
                self.idioma.nombre(&base.name, &base.en)
            })
    }
    fn conversor(&self, cx: &Context<Self>) -> AnyElement {
        let tm = self.tema;
        let divisas = self.estado.settings.mode == Modo::Currency;
        let a = &self.estado.settings;
        let entrada = if divisas {
            &self.importe
        } else {
            &self.cantidad
        };
        let (desde, hasta) = if divisas {
            (self.divisa_elegida(true), self.divisa_elegida(false))
        } else {
            self.unidades_elegidas()
        };
        let nombre = |c: &str| {
            if divisas {
                format!(
                    "{c} — {}",
                    self.nombre_divisa(c, &a.rates.as_ref().expect("tasas inicializadas")[c])
                )
            } else {
                let u = self.datos.units[&a.unit_cat]
                    .items
                    .iter()
                    .find(|u| u.code == c)
                    .expect("unidad del catálogo");
                format!("{c} — {}", self.idioma.nombre(&u.name, &u.en))
            }
        };
        let n = numero(entrada.read(cx).texto());
        let resultado = n.and_then(|n| {
            if divisas {
                convertir_divisa(
                    a.rates.as_ref().expect("tasas inicializadas"),
                    desde,
                    hasta,
                    n,
                    a.precision,
                )
            } else {
                self.datos
                    .convertir(&a.unit_cat, desde, hasta, n)
                    .map(|n| motor::formato(n, a.precision))
            }
        });
        let fila = |origen: bool| {
            div()
                .flex()
                .items_center()
                .gap(px(10.))
                .p(px(18.))
                .child(
                    controles::selector(
                        &tm,
                        if origen { "desde" } else { "hasta" },
                        nombre(if origen { desde } else { hasta }),
                    )
                    .min_w_0()
                    .focusable()
                    .focus_visible(move |s| s.border_color(tm.blue))
                    .max_w(gpui::relative(0.62))
                    .on_click(cx.listener(move |v, e: &ClickEvent, _, cx| {
                        v.abrir_selector(origen, e.position(), cx)
                    })),
                )
                .child(
                    div()
                        .w_full()
                        .min_h(px(30.))
                        .text_size(px(24.))
                        .text_color(tm.tx)
                        .child(if origen {
                            div().w_full().child(entrada.clone()).into_any_element()
                        } else {
                            div()
                                .text_right()
                                .child(resultado.clone().unwrap_or_else(|| "—".into()))
                                .into_any_element()
                        }),
                )
        };
        let categorias = ["length", "mass", "temperature", "volume", "area", "time"];
        div()
            .id("pagina-conversor")
            .size_full()
            .px(px(20.))
            .pb(px(18.))
            .overflow_y_scroll()
            .child(
                div()
                    .w_full()
                    .max_w(px(560.))
                    .mx_auto()
                    .child(self.titulo(
                        if divisas {
                            self.t("Monetaria", "Currency")
                        } else {
                            self.t("Unidades", "Units")
                        },
                        cx,
                    ))
                    .when(!divisas, |d| {
                        d.child(
                            div()
                                .flex()
                                .flex_wrap()
                                .gap(px(3.))
                                .rounded(px(12.))
                                .p(px(3.))
                                .bg(tm.sbg)
                                .children(categorias.into_iter().enumerate().map(|(j, c)| {
                                    let cat = &self.datos.units[c];
                                    let label = self.idioma.nombre(&cat.label, &cat.en).to_owned();
                                    let elegida = a.unit_cat == c;
                                    div()
                                        .id(("categoria", j))
                                        .focusable()
                                        .focus_visible(move |s| s.bg(tm.hov))
                                        .px(px(10.))
                                        .py(px(6.))
                                        .rounded(px(10.))
                                        .text_size(px(12.5))
                                        .cursor_pointer()
                                        .bg(if elegida {
                                            tm.blue
                                        } else {
                                            gpui::transparent_black()
                                        })
                                        .text_color(if elegida { tm.on_accent } else { tm.tx2 })
                                        .child(label)
                                        .on_click(cx.listener(move |v, _, _, cx| {
                                            v.estado.settings.unit_cat = c.into();
                                            v.estado.settings.unit_from = None;
                                            v.estado.settings.unit_to = None;
                                            v.guardar(cx);
                                        }))
                                })),
                        )
                    })
                    .child(
                        div()
                            .mt(px(14.))
                            .mb(px(16.))
                            .rounded(px(22.))
                            .bg(tm.card)
                            .child(fila(true))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .h(px(24.))
                                    .child(icono("intercambiar", 22., tm.tx2)),
                            )
                            .child(fila(false)),
                    )
                    .when(n.is_none() && !entrada.read(cx).texto().is_empty(), |d| {
                        d.child(
                            div().text_size(px(13.)).text_color(tm.red).child(
                                self.t("Introduce un número válido", "Enter a valid number"),
                            ),
                        )
                    })
                    .when(divisas, |d| {
                        d.child(controles::seccion(
                            &tm,
                            self.t("Tasas (base USD)", "Rates (USD base)"),
                        ))
                        .child(self.lista_tasas(cx))
                        .child(
                            div()
                                .mt(px(14.))
                                .text_center()
                                .text_size(px(11.))
                                .text_color(tm.tx2)
                                .child(self.t(
                                    "Tasas editables manualmente. Sin red.",
                                    "Manually editable rates. No network.",
                                )),
                        )
                    }),
            )
            .into_any_element()
    }
    fn lista_tasas(&self, cx: &Context<Self>) -> AnyElement {
        let tm = self.tema;
        let r = self
            .estado
            .settings
            .rates
            .as_ref()
            .expect("tasas inicializadas");
        div()
            .rounded(px(22.))
            .bg(tm.card)
            .flex()
            .flex_col()
            .children(self.tasas.iter().enumerate().map(|(j, (c, e))| {
                let nombre = self.nombre_divisa(c, &r[c]).to_owned();
                let codigo = c.clone();
                div()
                    .id(("tasa", j))
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .px(px(18.))
                    .py(px(12.))
                    .when(j > 0, |d| d.border_t(px(0.5)).border_color(tm.div))
                    .child(
                        div()
                            .w(px(40.))
                            .text_size(px(14.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(c.clone()),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_size(px(12.))
                            .text_color(tm.tx2)
                            .child(nombre),
                    )
                    .child(
                        div()
                            .w(px(80.))
                            .p(px(6.))
                            .rounded(px(10.))
                            .bg(tm.sbg)
                            .child(e.clone()),
                    )
                    .when(c != "USD" && r.len() > 2, |d| {
                        d.child(
                            div()
                                .id(("borrar-tasa", j))
                                .size(px(24.))
                                .cursor_pointer()
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(icono("ventana-cerrar", 14., tm.red))
                                .on_click(cx.listener(move |v, _, _, cx| {
                                    v.estado
                                        .settings
                                        .rates
                                        .as_mut()
                                        .expect("tasas inicializadas")
                                        .remove(&codigo);
                                    v.preparar_tasas(cx);
                                    v.colorear(cx);
                                    v.guardar(cx);
                                })),
                        )
                    })
            }))
            .child(
                div()
                    .id("anadir-divisa")
                    .focusable()
                    .focus_visible(move |s| s.bg(tm.hov))
                    .px(px(18.))
                    .py(px(14.))
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .text_color(tm.blue)
                    .text_size(px(14.))
                    .cursor_pointer()
                    .child(icono("anadir", 18., tm.blue))
                    .child(self.t("Añadir divisa", "Add currency"))
                    .on_click(cx.listener(|v, _, w, cx| {
                        let codigo = cx.new(|cx| Entrada::new("", "NZD", cx));
                        let nombre = cx.new(|cx| Entrada::new("", "", cx));
                        let tasa = cx.new(|cx| Entrada::new("1", "", cx));
                        codigo.focus_handle(cx).focus(w, cx);
                        v.nueva_divisa = Some(NuevaDivisa {
                            codigo,
                            nombre,
                            tasa,
                        });
                        v.colorear(cx);
                        cx.notify();
                    })),
            )
            .into_any_element()
    }
    fn confirmar_divisa(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let Some(n) = &self.nueva_divisa else {
            return;
        };
        let c = n.codigo.read(cx).texto().trim().to_ascii_uppercase();
        let nombre = n.nombre.read(cx).texto().trim().to_owned();
        let tasa = numero(n.tasa.read(cx).texto());
        if !(2..=5).contains(&c.len())
            || !c.bytes().all(|b| b.is_ascii_uppercase())
            || tasa.is_none_or(|n| n <= 0.)
        {
            self.aviso(
                self.t(
                    "Usa un código de 2 a 5 letras y una tasa positiva",
                    "Use a 2–5 letter code and a positive rate",
                ),
                true,
                cx,
            );
            return;
        }
        if self
            .estado
            .settings
            .rates
            .as_ref()
            .expect("tasas inicializadas")
            .contains_key(&c)
        {
            self.aviso(
                self.t("La divisa ya existe", "Currency already exists"),
                true,
                cx,
            );
            return;
        }
        let rate = tasa.expect("tasa positiva validada");
        self.estado
            .settings
            .rates
            .as_mut()
            .expect("tasas inicializadas")
            .insert(
                c.clone(),
                Divisa {
                    name: if nombre.is_empty() { c } else { nombre },
                    rate,
                },
            );
        self.nueva_divisa = None;
        self.preparar_tasas(cx);
        self.colorear(cx);
        self.foco.focus(w, cx);
        self.guardar(cx);
    }
    fn dialogo_divisa(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let n = self.nueva_divisa.as_ref()?;
        let tm = self.tema;
        let campo = |etiqueta: &'static str, e: &Entity<Entrada>| {
            div().mt(px(12.)).text_size(px(13.)).child(etiqueta).child(
                div()
                    .mt(px(6.))
                    .p(px(10.))
                    .rounded(px(14.))
                    .bg(tm.sbg)
                    .child(e.clone()),
            )
        };
        Some(
            div()
                .absolute()
                .inset_0()
                .bg(tm.scrim)
                .flex()
                .items_center()
                .justify_center()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(
                    div()
                        .w(px(310.))
                        .p(px(24.))
                        .rounded(px(26.))
                        .bg(tm.card)
                        .shadow(bookos_ui::tema::sombra_modal())
                        .child(
                            div()
                                .text_center()
                                .text_size(px(17.))
                                .font_weight(FontWeight::BOLD)
                                .child(self.t("Añadir divisa", "Add currency")),
                        )
                        .child(campo(self.t("Código", "Code"), &n.codigo))
                        .child(campo(self.t("Nombre", "Name"), &n.nombre))
                        .child(campo(self.t("Tasa por 1 USD", "Rate per 1 USD"), &n.tasa))
                        .child(
                            div()
                                .mt(px(20.))
                                .flex()
                                .gap(px(10.))
                                .child(
                                    controles::boton(
                                        &tm,
                                        "cancelar-divisa",
                                        self.t("Cancelar", "Cancel"),
                                        EstiloBoton::Secundario,
                                    )
                                    .focusable()
                                    .focus_visible(move |s| s.bg(tm.act))
                                    .h(px(48.))
                                    .rounded(px(14.))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .flex_1()
                                    .on_click(cx.listener(
                                        |v, _, w, cx| {
                                            v.nueva_divisa = None;
                                            v.foco.focus(w, cx);
                                            cx.notify();
                                        },
                                    )),
                                )
                                .child(
                                    controles::boton(
                                        &tm,
                                        "guardar-divisa",
                                        self.t("Añadir", "Add"),
                                        EstiloBoton::Primario,
                                    )
                                    .text_color(tm.on_accent)
                                    .focusable()
                                    .focus_visible(move |s| s.opacity(0.85))
                                    .h(px(48.))
                                    .rounded(px(14.))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .flex_1()
                                    .on_click(cx.listener(|v, _, w, cx| v.confirmar_divisa(w, cx))),
                                ),
                        ),
                )
                .into_any_element(),
        )
    }
}
fn tecla_calculadora<'a>(tecla: &'a str, caracter: Option<&'a str>) -> &'a str {
    match tecla {
        "enter" => "=",
        "backspace" => "borrar",
        "escape" | "delete" => "C",
        _ => match caracter.unwrap_or(tecla) {
            "=" => "=",
            "-" => "−",
            "*" | "x" | "X" => "×",
            "/" => "÷",
            "," => ".",
            otra => otra,
        },
    }
}

fn k_len_tamano(k: &str, ancho: f32) -> f32 {
    ancho
        * if k == "=" {
            0.34
        } else if matches!(k, "+" | "−" | "×" | "÷") {
            0.32
        } else {
            0.29
        }
}
struct Ayuda(&'static str, Tema);
impl Render for Ayuda {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .px(px(10.))
            .py(px(6.))
            .rounded(px(14.))
            .bg(self.1.card)
            .border_1()
            .border_color(self.1.brd)
            .text_color(self.1.tx)
            .text_size(px(12.))
            .child(self.0)
    }
}
impl Render for Vista {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tm = self.tema;
        let pantalla_completa = w.is_fullscreen();
        w.set_window_title(self.t("Calculadora", "Calculator"));
        let pagina = match self.pagina {
            Pagina::Historial => self.historial(cx),
            Pagina::Ajustes => self.ajustes(cx),
            Pagina::Calculo => match self.estado.settings.mode {
                Modo::Standard | Modo::Scientific => self.calculo(w, cx),
                Modo::Currency | Modo::Units => self.conversor(cx),
            },
        };
        let contenido = div()
            .size_full()
            .flex()
            .flex_col()
            .when(!pantalla_completa, |d| d.pt(px(6.)))
            .children(self.error.as_ref().map(|e| {
                div()
                    .p(px(12.))
                    .text_size(px(13.))
                    .text_color(tm.red)
                    .child(e.clone())
                    .child(
                        controles::boton(
                            &tm,
                            "reintentar",
                            self.t("Reintentar", "Retry"),
                            EstiloBoton::Secundario,
                        )
                        .on_click(cx.listener(|v, _, _, cx| {
                            v.error = None;
                            v.guardar(cx);
                        })),
                    )
            }))
            .child(div().flex_1().min_h_0().child(pagina).with_animation(
                ("entrada-pagina", self.entrada_pagina),
                Animation::new(Duration::from_millis(140)),
                |d, t| d.opacity(0.55 + 0.45 * t),
            ));
        let mut capas = Vec::new();
        if !pantalla_completa || self.cabecera_visible {
            capas.push(self.barra(w, cx));
        }
        if let Some(m) = &self.menu {
            capas.push(
                menu::pintar(m, &tm, w, cx, |v: &mut Self| &mut v.menu, Self::elegir)
                    .into_any_element(),
            );
        }
        if let Some(d) = self.dialogo_divisa(cx) {
            capas.push(d);
        }
        if let Some(t) = &self.toast {
            capas.push(toast::pintar(t, &tm).into_any_element());
        }
        let marco = if pantalla_completa {
            div()
                .size_full()
                .relative()
                .bg(tm.bg)
                .font_family(bookos_ui::FUENTE_UI)
                .text_color(tm.tx)
                .child(contenido)
                .children(capas)
        } else {
            ventana::marco(&tm, w, None, None, contenido, capas)
        };
        marco
            .id("calculadora")
            .track_focus(&self.foco)
            .on_key_down(cx.listener(Self::teclado))
            .on_mouse_move(cx.listener(|v, e: &gpui::MouseMoveEvent, w, cx| {
                if w.is_fullscreen() {
                    let visible = e.position.y < px(if v.cabecera_visible { 42. } else { 14. });
                    if visible != v.cabecera_visible {
                        v.cabecera_visible = visible;
                        cx.notify();
                    }
                }
            }))
    }
}

#[cfg(test)]
mod pruebas {
    use super::tecla_calculadora;

    #[test]
    fn intro_y_borrado_prevalecen_sobre_el_texto_del_metodo_de_entrada() {
        assert_eq!(tecla_calculadora("enter", Some("\n")), "=");
        assert_eq!(tecla_calculadora("enter", None), "=");
        assert_eq!(tecla_calculadora("backspace", Some("\u{8}")), "borrar");
        assert_eq!(tecla_calculadora("escape", Some("\u{1b}")), "C");
        assert_eq!(tecla_calculadora("8", Some("*")), "×");
        assert_eq!(tecla_calculadora(",", Some(",")), ".");
    }
}
