#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ErrorCalculo {
    Expresion,
    Dominio,
}

pub fn evaluar(texto: &str, grados: bool, anterior: f64) -> Result<f64, ErrorCalculo> {
    // Un límite local impide que una expresión pegada agote la pila del parser.
    if texto.len() > 4096 {
        return Err(ErrorCalculo::Expresion);
    }
    let mut p = Analizador {
        texto: texto.as_bytes(),
        pos: 0,
        grados,
        anterior,
        profundidad: 0,
    };
    let valor = p.expresion(0)?;
    p.espacios();
    if p.pos != p.texto.len() {
        return Err(ErrorCalculo::Expresion);
    }
    finito(valor)
}

fn finito(n: f64) -> Result<f64, ErrorCalculo> {
    if n.is_finite() {
        Ok(n)
    } else {
        Err(ErrorCalculo::Dominio)
    }
}

struct Analizador<'a> {
    texto: &'a [u8],
    pos: usize,
    grados: bool,
    anterior: f64,
    profundidad: usize,
}

impl Analizador<'_> {
    fn espacios(&mut self) {
        while self
            .texto
            .get(self.pos)
            .is_some_and(u8::is_ascii_whitespace)
        {
            self.pos += 1;
        }
    }

    fn tomar(&mut self, s: &[u8]) -> bool {
        self.espacios();
        if self.texto[self.pos..].starts_with(s) {
            self.pos += s.len();
            true
        } else {
            false
        }
    }

    fn expresion(&mut self, minimo: u8) -> Result<f64, ErrorCalculo> {
        self.profundidad += 1;
        if self.profundidad > 128 {
            return Err(ErrorCalculo::Expresion);
        }
        let resultado = self.expresion_interna(minimo);
        self.profundidad -= 1;
        resultado
    }

    fn expresion_interna(&mut self, minimo: u8) -> Result<f64, ErrorCalculo> {
        let mut izq = if self.tomar(b"-") {
            -self.expresion(5)?
        } else if self.tomar(b"+") {
            self.expresion(5)?
        } else if self.tomar(b"(") {
            let n = self.expresion(0)?;
            if !self.tomar(b")") {
                return Err(ErrorCalculo::Expresion);
            }
            n
        } else {
            self.espacios();
            let inicio = self.pos;
            if self
                .texto
                .get(self.pos)
                .is_some_and(u8::is_ascii_alphabetic)
            {
                while self
                    .texto
                    .get(self.pos)
                    .is_some_and(u8::is_ascii_alphabetic)
                {
                    self.pos += 1;
                }
                let nombre = &self.texto[inicio..self.pos];
                match nombre {
                    b"pi" => std::f64::consts::PI,
                    b"e" => std::f64::consts::E,
                    b"ans" => self.anterior,
                    _ => {
                        if !self.tomar(b"(") {
                            return Err(ErrorCalculo::Expresion);
                        }
                        let x = self.expresion(0)?;
                        if !self.tomar(b")") {
                            return Err(ErrorCalculo::Expresion);
                        }
                        let angulo = if self.grados { x.to_radians() } else { x };
                        match nombre {
                            b"sin" => angulo.sin(),
                            b"cos" => angulo.cos(),
                            b"tan" => angulo.tan(),
                            b"ln" => x.ln(),
                            b"log" => x.log10(),
                            b"sqrt" => x.sqrt(),
                            b"abs" => x.abs(),
                            b"exp" => x.exp(),
                            b"fact" => factorial(x)?,
                            _ => return Err(ErrorCalculo::Expresion),
                        }
                    }
                }
            } else {
                while self
                    .texto
                    .get(self.pos)
                    .is_some_and(|b| b.is_ascii_digit() || *b == b'.')
                {
                    self.pos += 1;
                }
                if self
                    .texto
                    .get(self.pos)
                    .is_some_and(|b| *b == b'e' || *b == b'E')
                {
                    self.pos += 1;
                    if self
                        .texto
                        .get(self.pos)
                        .is_some_and(|b| *b == b'+' || *b == b'-')
                    {
                        self.pos += 1;
                    }
                    while self.texto.get(self.pos).is_some_and(u8::is_ascii_digit) {
                        self.pos += 1;
                    }
                }
                std::str::from_utf8(&self.texto[inicio..self.pos])
                    .ok()
                    .and_then(|s| s.parse().ok())
                    .ok_or(ErrorCalculo::Expresion)?
            }
        };
        loop {
            self.espacios();
            if self.texto.get(self.pos) == Some(&b'!') {
                if 9 < minimo {
                    break;
                }
                self.pos += 1;
                izq = factorial(izq)?;
                continue;
            }
            let (op, izquierda, derecha, longitud) = match self.texto.get(self.pos) {
                Some(b'+') => (b'+', 1, 2, 1),
                Some(b'-') => (b'-', 1, 2, 1),
                Some(b'*') if self.texto.get(self.pos + 1) == Some(&b'*') => (b'^', 7, 6, 2),
                Some(b'^') => (b'^', 7, 6, 1),
                Some(b'*') => (b'*', 3, 4, 1),
                Some(b'/') => (b'/', 3, 4, 1),
                Some(b'%') => (b'%', 3, 4, 1),
                _ => break,
            };
            if izquierda < minimo {
                break;
            }
            self.pos += longitud;
            let der = self.expresion(derecha)?;
            izq = finito(match op {
                b'+' => izq + der,
                b'-' => izq - der,
                b'*' => izq * der,
                b'/' => izq / der,
                b'%' => izq % der,
                b'^' => izq.powf(der),
                _ => unreachable!("operador seleccionado por el analizador"),
            })?;
        }
        finito(izq)
    }
}

fn factorial(n: f64) -> Result<f64, ErrorCalculo> {
    if !(0. ..=170.).contains(&n) || n.fract() != 0. {
        return Err(ErrorCalculo::Dominio);
    }
    Ok((2..=n as u32).fold(1., |a, x| a * f64::from(x)))
}

pub fn formato(n: f64, precision: usize) -> String {
    if !n.is_finite() {
        return "Error".into();
    }
    if n == 0. {
        return "0".into();
    }
    let p = precision.clamp(1, 15);
    let redondeado: f64 = format!("{:.*e}", p - 1, n)
        .parse()
        .expect("número finito formateado por Rust");
    if redondeado.abs() >= 1e12 || redondeado.abs() < 1e-6 {
        let s = format!("{redondeado:.6e}");
        let (mantisa, exponente) = s
            .split_once('e')
            .expect("formato exponencial con exponente");
        return format!(
            "{}e{}",
            mantisa.trim_end_matches('0').trim_end_matches('.'),
            exponente
        );
    }
    redondeado.to_string()
}

pub fn miles(s: &str, activar: bool) -> String {
    if !activar || s.contains(['e', 'E']) || s == "Error" {
        return s.into();
    }
    let (entero, decimales) = s.split_once('.').map_or((s, None), |(a, b)| (a, Some(b)));
    let mut salida = String::new();
    for (i, c) in entero.chars().enumerate() {
        if i > 0
            && (entero.len() - i).is_multiple_of(3)
            && c.is_ascii_digit()
            && entero.as_bytes()[i - 1] != b'-'
        {
            salida.push(',');
        }
        salida.push(c);
    }
    if let Some(d) = decimales {
        salida.push('.');
        salida.push_str(d);
    }
    salida
}

#[derive(Default)]
pub struct Calculadora {
    pub actual: String,
    pub expresion: String,
    terminos: Vec<String>,
    visibles: Vec<String>,
    espera: bool,
    evaluado: bool,
    repeticion: Option<(String, String)>,
}

impl Calculadora {
    pub fn nueva() -> Self {
        Self {
            actual: "0".into(),
            ..Default::default()
        }
    }
    pub fn limpiar(&mut self) {
        *self = Self::nueva();
    }
    pub fn cargar(&mut self, n: &str) {
        self.limpiar();
        self.actual = n.into();
    }
    pub fn pegar(&mut self, n: f64, p: usize) {
        if self.evaluado {
            self.limpiar();
        }
        self.actual = formato(n, p);
        self.espera = false;
    }
    pub fn operador_activo(&self, tecla: &str) -> bool {
        self.espera && self.visibles.last().is_some_and(|s| s == tecla)
    }
    pub fn pulsar(&mut self, k: &str, p: usize) -> Option<(String, String)> {
        if self.actual == "Error" && k != "C" {
            if k == "borrar" {
                self.limpiar();
            }
            return None;
        }
        if k.len() == 1 && k.as_bytes()[0].is_ascii_digit() {
            if self.evaluado {
                self.limpiar();
            }
            if self.espera || self.actual == "0" {
                self.actual = k.into();
            } else if self.actual == "-0" {
                self.actual = format!("-{k}");
            } else {
                self.actual.push_str(k);
            }
            self.espera = false;
        } else if k == "." {
            if self.evaluado {
                self.limpiar();
            }
            if self.espera {
                self.actual = "0.".into();
                self.espera = false;
            } else if !self.actual.contains('.') {
                self.actual.push('.');
            }
        } else if let Some(op) = operador(k) {
            self.evaluado = false;
            if self.espera {
                if let Some(ultimo) = self.terminos.last_mut() {
                    *ultimo = op.into();
                }
                if let Some(ultimo) = self.visibles.last_mut() {
                    *ultimo = k.into();
                }
            } else {
                self.terminos.extend([self.actual.clone(), op.into()]);
                self.visibles.extend([self.actual.clone(), k.into()]);
                let parcial = self.terminos[..self.terminos.len() - 1].concat();
                if let Ok(n) = evaluar(&parcial, true, 0.) {
                    self.actual = formato(n, p);
                }
                self.espera = true;
            }
            self.expresion = self.visibles.join(" ");
        } else {
            match k {
                "=" => {
                    let (canon, visible) = if self.evaluado {
                        let (op, n) = self.repeticion.as_ref()?;
                        (
                            format!("{}{op}{n}", self.actual),
                            format!("{} {} {n}", self.actual, mostrar_operador(op)),
                        )
                    } else {
                        let op = self.terminos.last()?.clone();
                        self.repeticion = Some((op, self.actual.clone()));
                        (
                            format!("{}{}", self.terminos.concat(), self.actual),
                            format!("{} {}", self.visibles.join(" "), self.actual),
                        )
                    };
                    match evaluar(&canon, true, 0.) {
                        Ok(n) => {
                            self.actual = formato(n, p);
                            self.expresion = format!("{visible} =");
                            self.terminos.clear();
                            self.visibles.clear();
                            self.evaluado = true;
                            self.espera = false;
                            return Some((visible, self.actual.clone()));
                        }
                        Err(_) => {
                            self.actual = "Error".into();
                            self.expresion = visible;
                        }
                    }
                }
                "C" => self.limpiar(),
                "borrar" if self.evaluado => self.limpiar(),
                "borrar" if self.espera => {
                    self.terminos.pop();
                    self.visibles.pop();
                    self.actual = self.terminos.pop().unwrap_or_else(|| "0".into());
                    self.visibles.pop();
                    self.espera = false;
                    self.expresion = self.visibles.join(" ");
                }
                "borrar" => {
                    self.actual.pop();
                    if self.actual.is_empty() || self.actual == "-" {
                        self.actual = "0".into();
                    }
                }
                "±" if self.actual != "0" => {
                    self.actual = self
                        .actual
                        .strip_prefix('-')
                        .map_or_else(|| format!("-{}", self.actual), str::to_owned);
                }
                "%" => {
                    if let Ok(n) = self.actual.parse::<f64>() {
                        self.actual = formato(n / 100., p);
                        self.evaluado = false;
                    }
                }
                _ => (),
            }
        }
        None
    }
}
fn operador(k: &str) -> Option<&'static str> {
    match k {
        "+" => Some("+"),
        "−" => Some("-"),
        "×" => Some("*"),
        "÷" => Some("/"),
        _ => None,
    }
}
fn mostrar_operador(k: &str) -> &str {
    match k {
        "-" => "−",
        "*" => "×",
        "/" => "÷",
        _ => k,
    }
}

#[derive(Default)]
pub struct Cientifica {
    pub tokens: Vec<(String, String)>,
    pub resultado: String,
    pub anterior: f64,
    pub evaluado: bool,
}
impl Cientifica {
    pub fn nueva() -> Self {
        Self {
            resultado: "0".into(),
            ..Default::default()
        }
    }
    pub fn expresion(&self) -> String {
        self.tokens.iter().map(|t| t.1.as_str()).collect::<String>()
            + if self.evaluado { " =" } else { "" }
    }
    pub fn pulsar(&mut self, k: &str, grados: bool, p: usize) -> Option<(String, String)> {
        if self.resultado == "Error" && k != "C" {
            if k == "borrar" {
                *self = Self::nueva();
            }
            return None;
        }
        match k {
            "C" => {
                self.tokens.clear();
                self.resultado = "0".into();
                self.evaluado = false;
            }
            "borrar" => {
                if self.evaluado {
                    self.tokens.clear();
                    self.resultado = "0".into();
                    self.evaluado = false;
                } else {
                    self.tokens.pop();
                }
            }
            "=" => {
                let mut canon: String = self.tokens.iter().map(|t| t.0.as_str()).collect();
                let mut visible = self.expresion();
                let faltan = canon
                    .matches('(')
                    .count()
                    .saturating_sub(canon.matches(')').count());
                canon.push_str(&")".repeat(faltan));
                visible.push_str(&")".repeat(faltan));
                match evaluar(&canon, grados, self.anterior) {
                    Ok(n) => {
                        self.resultado = formato(n, p);
                        self.anterior = n;
                        self.tokens = vec![(canon, visible.clone())];
                        self.evaluado = true;
                        return Some((visible, self.resultado.clone()));
                    }
                    Err(_) => self.resultado = "Error".into(),
                }
            }
            _ => {
                if self.evaluado {
                    self.tokens.clear();
                    if operador(k).is_some() || matches!(k, "x²" | "xʸ" | "!" | "mod" | "ee" | "%")
                    {
                        self.tokens.push(("ans".into(), "Ans".into()));
                    }
                    self.evaluado = false;
                }
                let (canon, visible) = match k {
                    "−" => ("-", " − "),
                    "×" => ("*", " × "),
                    "÷" => ("/", " ÷ "),
                    "+" => ("+", " + "),
                    "π" => ("pi", "π"),
                    "√" => ("sqrt(", "√("),
                    "x²" => ("**2", "²"),
                    "xʸ" => ("**", "^"),
                    "1/x" => ("1/(", "1/("),
                    "!" => ("!", "!"),
                    "abs" => ("abs(", "|"),
                    "sin" => ("sin(", "sin("),
                    "cos" => ("cos(", "cos("),
                    "tan" => ("tan(", "tan("),
                    "ln" => ("ln(", "ln("),
                    "log" => ("log(", "log("),
                    "exp" => ("exp(", "exp("),
                    "mod" => ("%", " mod "),
                    "ee" => ("*10**", "·10^"),
                    "ans" => ("ans", "Ans"),
                    "%" => ("/100", "%"),
                    "±" => ("*(-1)", "×(-1)"),
                    _ => (k, k),
                };
                self.tokens.push((canon.into(), visible.into()));
            }
        }
        None
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn respeta_precedencia_negativos_y_exponentes() {
        assert_eq!(evaluar("2+3*4", true, 0.), Ok(14.));
        assert_eq!(evaluar("-2**2", true, 0.), Ok(-4.));
        assert_eq!(evaluar("2**3**2", true, 0.), Ok(512.));
        assert_eq!(evaluar("1e-7+2e-7", true, 0.), Ok(3e-7));
        assert_eq!(evaluar("2*-3", true, 0.), Ok(-6.));
    }
    #[test]
    fn rechaza_dominios_invalidos_y_entrada_malformada() {
        for s in [
            "1/0", "sqrt(-1)", "ln(0)", "171!", "(-1)!", "1.2.3", "sin(", "1;2",
        ] {
            assert!(evaluar(s, true, 0.).is_err(), "{s}");
        }
        assert!(evaluar(&"(".repeat(200), true, 0.).is_err());
    }
    #[test]
    fn cientifica_calcula_grados_radianes_y_factoriales() {
        assert!((evaluar("sin(30)", true, 0.).expect("seno definido") - 0.5).abs() < 1e-12);
        assert!((evaluar("sin(pi/2)", false, 0.).expect("seno definido") - 1.).abs() < 1e-12);
        assert_eq!(evaluar("(2+3)!+ans", true, 7.), Ok(127.));
    }
    #[test]
    fn repite_igual_y_sustituye_el_operador() {
        let mut c = Calculadora::nueva();
        for k in ["5", "+", "×", "3", "="] {
            c.pulsar(k, 12);
        }
        assert_eq!(c.actual, "15");
        c.pulsar("=", 12);
        assert_eq!(c.actual, "45");
        c.pulsar("borrar", 12);
        assert_eq!(c.actual, "0");
    }
    #[test]
    fn deshace_operador_y_respeta_precedencia_al_teclear() {
        let mut c = Calculadora::nueva();
        for k in ["2", "+", "3", "×", "borrar", "×", "4", "="] {
            c.pulsar(k, 12);
        }
        assert_eq!(c.actual, "14");
    }
    #[test]
    fn formatea_precision_y_miles_sin_perder_el_signo() {
        assert_eq!(formato(0.1 + 0.2, 12), "0.3");
        assert_eq!(formato(1. / 3., 6), "0.333333");
        assert_eq!(miles("-1234567.89", true), "-1,234,567.89");
        assert_eq!(formato(1e-7, 12), "1e-7");
    }
}
