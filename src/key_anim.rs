//! Modèle et calcul pur des transitions de jauge (aucun accès UI ou HID).
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct KeyAnim {
    pub overlay: ValueOverlay,
    pub duration_ms: u16,
    pub easing: Easing,
    pub frames: u8,
}
impl Default for KeyAnim {
    fn default() -> Self {
        Self {
            overlay: ValueOverlay::default(),
            duration_ms: 300,
            easing: Easing::EaseOut,
            frames: 8,
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Easing {
    Linear,
    #[default]
    EaseOut,
    EaseInOut,
}
impl Easing {
    pub fn sample(self, t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        match self {
            Self::Linear => t,
            Self::EaseOut => 1.0 - (1.0 - t).powi(3),
            Self::EaseInOut => t * t * (3.0 - 2.0 * t),
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GaugeStyle {
    #[default]
    Bar,
    Ring,
    Arc,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GaugePosition {
    #[default]
    Bottom,
    Center,
}
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ValueSource {
    #[default]
    Auto,
    DeviceVolume {
        input: bool,
        device: String,
    },
    AppVolume {
        target: String,
        include_children: bool,
    },
    PluginNumber {
        state_id: String,
    },
    PluginBool {
        state_id: String,
    },
    Encoder {
        index: usize,
    },
    #[serde(other)]
    Unknown,
}
fn default_max() -> f32 {
    100.0
}
fn default_hold() -> u16 {
    700
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ValueOverlay {
    pub source: ValueSource,
    pub style: GaugeStyle,
    pub min: f32,
    #[serde(default = "default_max")]
    pub max: f32,
    #[serde(default = "default_hold")]
    pub hold_ms: u16,
    pub position: GaugePosition,
}
impl Default for ValueOverlay {
    fn default() -> Self {
        Self {
            source: ValueSource::Auto,
            style: GaugeStyle::Bar,
            min: 0.0,
            max: 100.0,
            hold_ms: 700,
            position: GaugePosition::Bottom,
        }
    }
}
impl KeyAnim {
    pub fn validate(&self) -> anyhow::Result<()> {
        anyhow::ensure!(
            (100..=1000).contains(&self.duration_ms),
            "Animation : durée de 100 à 1000 ms"
        );
        anyhow::ensure!((6..=10).contains(&self.frames), "Animation : 6 à 10 images");
        anyhow::ensure!(
            self.overlay.min.is_finite()
                && self.overlay.max.is_finite()
                && self.overlay.min < self.overlay.max,
            "Jauge : minimum inférieur au maximum et valeurs finies"
        );
        Ok(())
    }
    pub fn normalize(&self, value: f32) -> Option<f32> {
        value.is_finite().then(|| {
            ((value - self.overlay.min) / (self.overlay.max - self.overlay.min)).clamp(0.0, 1.0)
        })
    }
    pub fn frames_from(&self, start: f32, target: f32) -> Vec<f32> {
        (0..self.frames)
            .map(|i| {
                let t = (i + 1) as f32 / self.frames as f32;
                start + (target - start) * self.easing.sample(t)
            })
            .collect()
    }
}
/// Une seule cible par touche. Une nouvelle cible reprend à la valeur interpolée courante.
#[derive(Clone, Debug, Default)]
pub struct Transition {
    start: f32,
    target: f32,
    started_ms: u64,
    pending: Option<f32>,
    last_render_ms: Option<u64>,
}
impl Transition {
    pub fn value_at(&self, now_ms: u64, anim: &KeyAnim) -> f32 {
        let t = now_ms.saturating_sub(self.started_ms) as f32 / anim.duration_ms as f32;
        self.start + (self.target - self.start) * anim.easing.sample(t)
    }
    pub fn submit(&mut self, value: f32) {
        if value.is_finite() {
            self.pending = Some(value.clamp(0.0, 1.0));
        }
    }
    pub fn delta(&mut self, delta: i32, step: f32) {
        let base = self.pending.unwrap_or(self.target);
        self.submit(base + delta as f32 * step);
    }
    /// Rend au plus une fois toutes les 80 ms pendant un flot de modifications.
    pub fn flush(&mut self, now_ms: u64, anim: &KeyAnim) -> Option<Vec<f32>> {
        if self
            .last_render_ms
            .is_some_and(|last| now_ms.saturating_sub(last) < 80)
        {
            return None;
        }
        let target = self.pending.take()?;
        let current = self.value_at(now_ms, anim);
        self.start = current;
        self.target = target;
        self.started_ms = now_ms;
        self.last_render_ms = Some(now_ms);
        Some(anim.frames_from(current, target))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_validation_and_unknown_source() {
        let anim: KeyAnim = serde_json::from_str("{}").unwrap();
        anim.validate().unwrap();
        assert_eq!(anim.frames_from(0.0, 1.0).len(), 8);
        assert!(
            serde_json::from_str::<ValueSource>("{\"type\":\"future\"}").unwrap()
                == ValueSource::Unknown
        );
        assert!(KeyAnim {
            frames: 5,
            ..anim.clone()
        }
        .validate()
        .is_err());
        assert!(KeyAnim {
            duration_ms: 1001,
            ..anim.clone()
        }
        .validate()
        .is_err());
        assert!(KeyAnim {
            overlay: ValueOverlay {
                max: 0.0,
                ..anim.overlay
            },
            ..anim
        }
        .validate()
        .is_err());
    }
    #[test]
    fn coalescing_and_encoder_clamp() {
        let anim = KeyAnim::default();
        let mut transition = Transition::default();
        for _ in 0..1000 {
            transition.delta(1, 0.01);
        }
        assert_eq!(
            transition.flush(100, &anim).unwrap().last().copied(),
            Some(1.0)
        );
        transition.submit(0.0);
        assert!(transition.flush(150, &anim).is_none());
        let current = transition.value_at(200, &anim);
        let frames = transition.flush(200, &anim).unwrap();
        assert!(frames[0] <= current);
        assert_eq!(frames.last().copied(), Some(0.0));
        assert!(transition.flush(300, &anim).is_none());
    }
}
