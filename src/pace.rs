//! Cadence des images envoyées au deck : réveil immédiat de la boucle de fond et minuterie précise.
use std::sync::{Condvar, Mutex};
use std::time::{Duration, Instant};

/// Une image prête ou un accusé du deck réveille la boucle de fond : relayés par le tick de 50 ms,
/// ils arriveraient par paquets et l'animation avancerait par à-coups.
static WAKE: (Mutex<bool>, Condvar) = (Mutex::new(false), Condvar::new());

pub fn wake() {
    *WAKE.0.lock().unwrap_or_else(|e| e.into_inner()) = true;
    WAKE.1.notify_all();
}
/// Attend un réveil au plus `timeout` ; vrai s'il a eu lieu.
pub fn wait(timeout: Duration) -> bool {
    let ready = WAKE.0.lock().unwrap_or_else(|e| e.into_inner());
    let (mut ready, _) = WAKE
        .1
        .wait_timeout_while(ready, timeout, |ready| !*ready)
        .unwrap_or_else(|e| e.into_inner());
    std::mem::take(&mut *ready)
}

/// Prochaine échéance, comptée depuis la précédente : le temps de calcul et de réveil ne s'ajoute
/// pas à chaque image. Après un vrai retard, la cadence repart de maintenant, sans rafale.
pub fn next_due(due: Instant, now: Instant, interval: Duration) -> Instant {
    if now.saturating_duration_since(due) < interval {
        due + interval
    } else {
        now + interval
    }
}

/// Minuterie de Windows à 1 ms tant que la valeur existe. Par défaut, une attente de 33 ms en dure
/// 31 ou 47 : c'est ce qui rend une animation irrégulière. Réservée aux animations en cours, car
/// elle réveille le processeur plus souvent.
pub struct Precise(());
impl Precise {
    pub fn new() -> Self {
        // SAFETY: simple compteur par processus, rendu par `Drop`.
        unsafe { windows_sys::Win32::Media::timeBeginPeriod(1) };
        Self(())
    }
    /// Garde la minuterie précise seulement si `needed`.
    pub fn hold(slot: &mut Option<Self>, needed: bool) {
        if needed != slot.is_some() {
            *slot = needed.then(Self::new);
        }
    }
}
impl Drop for Precise {
    fn drop(&mut self) {
        // SAFETY: équilibre l'appel de `new`.
        unsafe { windows_sys::Win32::Media::timeEndPeriod(1) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lateness_does_not_accumulate_and_never_bursts() {
        let start = Instant::now();
        let step = Duration::from_millis(33);
        let mut due = start;
        for frame in 1..=30 {
            // Chaque image part 9 ms en retard.
            due = next_due(due, due + Duration::from_millis(9), step);
            assert_eq!(due, start + step * frame);
        }
        let late = due + Duration::from_millis(200);
        assert_eq!(next_due(due, late, step), late + step);
    }

    #[test]
    fn precise_timer_is_held_only_while_needed() {
        let mut slot = None;
        Precise::hold(&mut slot, true);
        assert!(slot.is_some());
        Precise::hold(&mut slot, true);
        assert!(slot.is_some());
        Precise::hold(&mut slot, false);
        assert!(slot.is_none());
    }
}
