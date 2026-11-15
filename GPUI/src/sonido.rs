use std::{
    io::Write,
    process::{Command, Stdio},
    sync::mpsc::{self, SyncSender},
};

pub struct Sonido {
    canal: Option<SyncSender<u32>>,
}
impl Sonido {
    pub fn nuevo() -> Self {
        // El reproductor ya forma parte de la sesión PipeWire; no se añade otra biblioteca de audio.
        let disponible = std::env::var_os("PATH")
            .is_some_and(|p| std::env::split_paths(&p).any(|p| p.join("pw-play").is_file()));
        if !disponible {
            return Self { canal: None };
        }
        let (tx, rx) = mpsc::sync_channel::<u32>(1);
        std::thread::spawn(move || {
            while let Ok(frecuencia) = rx.recv() {
                let muestras = 4320u32;
                let mut wav = Vec::with_capacity((44 + muestras * 2) as usize);
                wav.extend(b"RIFF");
                wav.extend((36 + muestras * 2).to_le_bytes());
                wav.extend(b"WAVEfmt ");
                wav.extend(16u32.to_le_bytes());
                wav.extend(1u16.to_le_bytes());
                wav.extend(1u16.to_le_bytes());
                wav.extend(48000u32.to_le_bytes());
                wav.extend(96000u32.to_le_bytes());
                wav.extend(2u16.to_le_bytes());
                wav.extend(16u16.to_le_bytes());
                wav.extend(b"data");
                wav.extend((muestras * 2).to_le_bytes());
                for i in 0..muestras {
                    let t = f64::from(i) / 48000.;
                    let amplitud = if t < 0.005 {
                        t / 0.005
                    } else {
                        (-((t - 0.005) * 85.)).exp()
                    };
                    let valor = (f64::from(frecuencia) * t * std::f64::consts::TAU).sin()
                        * amplitud
                        * 1966.;
                    wav.extend((valor as i16).to_le_bytes());
                }
                let resultado = (|| -> std::io::Result<()> {
                    let mut hijo = Command::new("pw-play")
                        .arg("-")
                        .stdin(Stdio::piped())
                        .stdout(Stdio::null())
                        .stderr(Stdio::piped())
                        .spawn()?;
                    hijo.stdin
                        .take()
                        .expect("entrada de audio canalizada")
                        .write_all(&wav)?;
                    let salida = hijo.wait_with_output()?;
                    if !salida.status.success() {
                        return Err(std::io::Error::other(
                            String::from_utf8_lossy(&salida.stderr).into_owned(),
                        ));
                    }
                    Ok(())
                })();
                if let Err(e) = resultado {
                    eprintln!("No se pudo reproducir la tecla: {e}");
                }
            }
        });
        Self { canal: Some(tx) }
    }
    pub fn disponible(&self) -> bool {
        self.canal.is_some()
    }
    pub fn tocar(&self, k: &str) {
        let f = match k {
            "=" => 880,
            "+" | "−" | "×" | "÷" => 740,
            "C" | "borrar" => 520,
            _ => 660,
        };
        if let Some(c) = &self.canal {
            match c.try_send(f) {
                Ok(()) | Err(mpsc::TrySendError::Full(_)) => (),
                Err(e) => eprintln!("Canal de sonido cerrado: {e}"),
            }
        }
    }
}
