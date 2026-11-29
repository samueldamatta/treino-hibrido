use std::{sync::Mutex, time::Duration};

use tokio::time::Instant;

/// Limite global de tentativas de login: após `max_falhas` seguidas, bloqueia por `bloqueio`.
pub struct Limitador {
    max_falhas: u32,
    bloqueio: Duration,
    estado: Mutex<Estado>,
}

#[derive(Default)]
struct Estado {
    falhas: u32,
    bloqueado_ate: Option<Instant>,
}

impl Limitador {
    pub fn new(max_falhas: u32, bloqueio: Duration) -> Self {
        Self { max_falhas, bloqueio, estado: Mutex::default() }
    }

    fn estado(&self) -> std::sync::MutexGuard<'_, Estado> {
        let mut e = self.estado.lock().unwrap();
        if e.bloqueado_ate.is_some_and(|ate| Instant::now() >= ate) {
            *e = Estado::default();
        }
        e
    }

    pub fn bloqueado(&self) -> bool {
        self.estado().bloqueado_ate.is_some()
    }

    pub fn registrar_falha(&self) {
        let mut e = self.estado();
        if e.bloqueado_ate.is_some() {
            return;
        }
        e.falhas += 1;
        if e.falhas >= self.max_falhas {
            e.bloqueado_ate = Some(Instant::now() + self.bloqueio);
        }
    }

    pub fn registrar_sucesso(&self) {
        *self.estado.lock().unwrap() = Estado::default();
    }
}
