use std::{env, path::PathBuf};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Idioma {
    Castellano,
    Ingles,
}

pub fn configuracion() -> Option<PathBuf> {
    env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
}

impl Idioma {
    pub fn detectar() -> Self {
        let ajustes = configuracion()
            .and_then(|p| std::fs::read_to_string(p.join("bookos/settings.json")).ok())
            .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok());
        let global = ajustes
            .as_ref()
            .and_then(|a| a.get("AppLanguage"))
            .and_then(|v| v.as_str());
        let locale = ["LC_ALL", "LC_MESSAGES", "LANG"]
            .iter()
            .find_map(|k| env::var(k).ok().filter(|s| !s.is_empty()))
            .unwrap_or_else(|| "es".into());
        Self::resolver(global, &locale)
    }
    pub fn resolver(global: Option<&str>, locale: &str) -> Self {
        match global {
            Some("es") => Self::Castellano,
            Some("en") => Self::Ingles,
            _ if locale.to_ascii_lowercase().starts_with("es") => Self::Castellano,
            _ => Self::Ingles,
        }
    }
    pub fn t(self, castellano: &'static str, ingles: &'static str) -> &'static str {
        match self {
            Self::Castellano => castellano,
            Self::Ingles => ingles,
        }
    }
    pub fn nombre<'a>(self, castellano: &'a str, ingles: &'a str) -> &'a str {
        match self {
            Self::Castellano => castellano,
            Self::Ingles => ingles,
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn el_idioma_global_prevalece_sobre_la_region_sin_selector_local() {
        assert_eq!(Idioma::resolver(Some("en"), "es_ES.UTF-8"), Idioma::Ingles);
        assert_eq!(
            Idioma::resolver(Some("es"), "en_US.UTF-8"),
            Idioma::Castellano
        );
        assert_eq!(
            Idioma::resolver(Some("auto"), "es_MX.UTF-8"),
            Idioma::Castellano
        );
        assert_eq!(Idioma::resolver(None, "en_GB.UTF-8"), Idioma::Ingles);
        assert_eq!(Idioma::resolver(None, "de_DE.UTF-8"), Idioma::Ingles);
    }
}
