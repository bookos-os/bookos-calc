use crate::{
    idioma::{Idioma, configuracion},
    motor,
};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, io};

#[derive(Clone, Copy, Default, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Modo {
    #[default]
    Standard,
    Scientific,
    Currency,
    Units,
}
impl Modo {
    pub const TODOS: [Self; 4] = [
        Self::Standard,
        Self::Scientific,
        Self::Currency,
        Self::Units,
    ];
    pub fn titulo(self, i: Idioma) -> &'static str {
        match self {
            Self::Standard => i.t("Estándar", "Standard"),
            Self::Scientific => i.t("Científica", "Scientific"),
            Self::Currency => i.t("Monetaria", "Currency"),
            Self::Units => i.t("Unidades", "Units"),
        }
    }
}

#[derive(Serialize, Deserialize)]
pub struct Registro {
    pub expr: String,
    pub result: String,
    pub t: u64,
}
#[derive(Serialize, Deserialize)]
pub struct Divisa {
    pub name: String,
    pub rate: f64,
}

#[derive(Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Ajustes {
    pub mode: Modo,
    pub precision: usize,
    pub thousands: bool,
    pub key_sound: bool,
    pub angle_unit: String,
    pub rates: Option<BTreeMap<String, Divisa>>,
    pub rate_from: String,
    pub rate_to: String,
    pub unit_cat: String,
    pub unit_from: Option<String>,
    pub unit_to: Option<String>,
    #[serde(rename = "bookos.dynamicPalette")]
    pub paleta_dinamica: bool,
    #[serde(flatten)]
    pub otros: BTreeMap<String, serde_json::Value>,
}
impl Default for Ajustes {
    fn default() -> Self {
        Self {
            mode: Modo::Standard,
            precision: 12,
            thousands: false,
            key_sound: false,
            angle_unit: "deg".into(),
            rates: None,
            rate_from: "USD".into(),
            rate_to: "EUR".into(),
            unit_cat: "length".into(),
            unit_from: None,
            unit_to: None,
            paleta_dinamica: true,
            otros: BTreeMap::new(),
        }
    }
}
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Estado {
    pub history: Vec<Registro>,
    pub settings: Ajustes,
    #[serde(flatten)]
    pub otros: BTreeMap<String, serde_json::Value>,
}
impl Estado {
    pub fn cargar() -> (Self, Option<io::Error>) {
        let ruta = configuracion().map(|p| p.join("bookos-calc/state.json"));
        let Some(ruta) = ruta else {
            return (
                Self::default(),
                Some(io::Error::other("configuración sin ruta")),
            );
        };
        match std::fs::read(&ruta) {
            Ok(s) => match serde_json::from_slice(&s) {
                Ok(e) => (e, None),
                Err(e) => (
                    Self::default(),
                    Some(io::Error::new(io::ErrorKind::InvalidData, e)),
                ),
            },
            Err(e) if e.kind() == io::ErrorKind::NotFound => (Self::default(), None),
            Err(e) => (Self::default(), Some(e)),
        }
    }
    pub fn guardar(&self) -> io::Result<()> {
        let ruta = configuracion()
            .ok_or_else(|| io::Error::other("configuración sin ruta"))?
            .join("bookos-calc/state.json");
        let padre = ruta.parent().expect("state.json tiene directorio padre");
        std::fs::create_dir_all(padre)?;
        let temporal = ruta.with_extension(format!("{}.tmp", std::process::id()));
        // Reemplazar al final conserva el historial anterior si la escritura se interrumpe.
        std::fs::write(&temporal, serde_json::to_vec_pretty(self)?)?;
        std::fs::rename(temporal, ruta)
    }
    pub fn registrar(&mut self, expr: String, result: String) {
        let t = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64;
        self.history.insert(0, Registro { expr, result, t });
        self.history.truncate(50);
    }
}

#[derive(Deserialize)]
pub struct Unidad {
    pub code: String,
    pub name: String,
    pub en: String,
    pub f: f64,
}
#[derive(Deserialize)]
pub struct Categoria {
    pub label: String,
    pub en: String,
    pub items: Vec<Unidad>,
}
#[derive(Deserialize)]
pub struct DivisaBase {
    pub name: String,
    pub en: String,
    pub rate: f64,
}
#[derive(Deserialize)]
pub struct Datos {
    pub rates: BTreeMap<String, DivisaBase>,
    pub units: BTreeMap<String, Categoria>,
}
impl Datos {
    pub fn cargar() -> Self {
        serde_json::from_str(include_str!("../assets/datos.json"))
            .expect("catálogo de unidades y divisas validado al compilar")
    }
    pub fn preparar(&self, e: &mut Estado) {
        if e.settings.rates.as_ref().is_none_or(|r| r.len() < 2) {
            e.settings.rates = Some(
                self.rates
                    .iter()
                    .map(|(c, r)| {
                        (
                            c.clone(),
                            Divisa {
                                name: r.name.clone(),
                                rate: r.rate,
                            },
                        )
                    })
                    .collect(),
            );
        }
        e.settings.precision = match e.settings.precision {
            6 | 10 | 12 => e.settings.precision,
            _ => 12,
        };
        if !self.units.contains_key(&e.settings.unit_cat) {
            e.settings.unit_cat = "length".into();
        }
        e.history.truncate(50);
    }
    pub fn convertir(&self, categoria: &str, desde: &str, hasta: &str, n: f64) -> Option<f64> {
        let unidades = &self.units.get(categoria)?.items;
        let a = unidades.iter().find(|u| u.code == desde)?;
        let b = unidades.iter().find(|u| u.code == hasta)?;
        let r = if categoria == "temperature" {
            let c = match desde {
                "C" => n,
                "F" => (n - 32.) * 5. / 9.,
                "K" => n - 273.15,
                _ => return None,
            };
            match hasta {
                "C" => c,
                "F" => c * 9. / 5. + 32.,
                "K" => c + 273.15,
                _ => return None,
            }
        } else {
            n * a.f / b.f
        };
        r.is_finite().then_some(r)
    }
}
pub fn numero(s: &str) -> Option<f64> {
    s.trim()
        .replace(',', ".")
        .parse::<f64>()
        .ok()
        .filter(|n| n.is_finite())
}
pub fn convertir_divisa(
    r: &BTreeMap<String, Divisa>,
    desde: &str,
    hasta: &str,
    n: f64,
    precision: usize,
) -> Option<String> {
    let a = r.get(desde)?.rate;
    let b = r.get(hasta)?.rate;
    (a.is_finite() && a > 0. && b.is_finite() && b > 0.)
        .then(|| motor::formato(n / a * b, precision))
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn importa_estado_tauri_y_conserva_las_claves_ajenas() {
        let mut e: Estado=serde_json::from_str(r#"{"theme":"dark","history":[{"expr":"2 + 3","result":"5","t":1}],"settings":{"mode":"scientific","uiLang":"en","precision":10,"rateFrom":"GBP","rates":{"USD":{"name":"Dólar","rate":1},"GBP":{"name":"Libra","rate":0.79}}}}"#).expect("estado Tauri válido");
        Datos::cargar().preparar(&mut e);
        assert_eq!(e.history[0].result, "5");
        assert_eq!(e.settings.mode, Modo::Scientific);
        assert_eq!(e.settings.rate_from, "GBP");
        let v = serde_json::to_value(e).expect("estado serializable");
        assert_eq!(v["theme"], "dark");
        assert_eq!(v["settings"]["uiLang"], "en");
    }
    #[test]
    fn convierte_las_seis_categorias_y_temperaturas_negativas() {
        let d = Datos::cargar();
        for (c, a, b, n, r) in [
            ("length", "mi", "m", 1., 1609.344),
            ("mass", "kg", "g", 2., 2000.),
            ("temperature", "F", "C", -40., -40.),
            ("volume", "L", "ml", 2., 2000.),
            ("area", "ha", "m2", 1., 10000.),
            ("time", "h", "min", 2., 120.),
        ] {
            assert!((d.convertir(c, a, b, n).expect("unidades del catálogo") - r).abs() < 1e-8);
        }
        assert!(
            (d.convertir("temperature", "K", "F", 273.15)
                .expect("temperatura válida")
                - 32.)
                .abs()
                < 1e-9
        );
    }
    #[test]
    fn tasas_manuales_y_limite_de_historial() {
        let d = Datos::cargar();
        let mut e = Estado::default();
        d.preparar(&mut e);
        assert_eq!(
            convertir_divisa(
                e.settings.rates.as_ref().expect("tasas inicializadas"),
                "USD",
                "EUR",
                100.,
                12
            ),
            Some("92".into())
        );
        for n in 0..60 {
            e.registrar(n.to_string(), n.to_string());
        }
        assert_eq!(e.history.len(), 50);
        assert_eq!(e.history[0].result, "59");
    }
}
