//! État pur de l'assistant : aucun accès HID dans ces tests.
#[derive(Debug, Clone)]
pub struct Session {
    pub keys: usize,
    pub cols: usize,
    pub next: usize,
    pub presses: Vec<String>,
    pub mismatches: Vec<(usize, usize)>,
    pub image: String,
    pub brightness: String,
    pub orientation: Option<bool>,
    pub active: bool,
    /// Entrées à essayer, dans l'ordre ; un écran sans dalle tactile n'en fait pas partie.
    order: Vec<usize>,
    badges: Vec<String>,
    /// Crans et glissements : un geste peut en produire plusieurs.
    momentary: Vec<usize>,
}
impl Session {
    /// Toutes les entrées du deck : touches, écrans tactiles, molettes, leviers et boutons.
    pub fn for_model(model: &super::DeviceModel) -> Self {
        let order: Vec<_> = (0..model.inputs())
            .filter(|&index| model.surface(index).is_none_or(|surface| surface.touch))
            .collect();
        Self {
            momentary: order
                .iter()
                .copied()
                .filter(|&index| model.control(index).is_some_and(|c| c.is_momentary()))
                .collect(),
            badges: (0..model.inputs()).map(|i| model.badge(i)).collect(),
            ..Self::with_order(order, model.cols as usize)
        }
    }
    pub fn new(keys: usize, cols: usize) -> Self {
        Self::with_order((0..keys).collect(), cols)
    }
    fn with_order(order: Vec<usize>, cols: usize) -> Self {
        let keys = order.len();
        Self {
            badges: (1..=keys).map(|number| number.to_string()).collect(),
            momentary: vec![],
            order,
            keys,
            cols,
            next: 0,
            presses: vec![],
            mismatches: vec![],
            image: "En attente de confirmation".into(),
            brightness: "En attente".into(),
            orientation: None,
            active: true,
        }
    }
    /// Prochaine entrée à essayer.
    pub fn expected(&self) -> Option<usize> {
        self.order.get(self.next).copied()
    }
    pub fn press(&mut self, raw: &str, index: usize) {
        let Some(expected) = self.expected().filter(|_| self.active) else {
            return;
        };
        // La fin du mouvement précédent ne compte pas comme une erreur.
        let previous = self.next.checked_sub(1).map(|step| self.order[step]);
        if previous == Some(index) && self.momentary.contains(&index) {
            return;
        }
        let badge = |index: usize| {
            self.badges
                .get(index)
                .map_or_else(|| (index + 1).to_string(), Clone::clone)
        };
        self.presses.push(format!(
            "Appui {} : brut [{}] ; décodé {} ; attendu {} — {}",
            self.next + 1,
            raw,
            badge(index),
            badge(expected),
            if index == expected { "OK" } else { "ÉCHEC" }
        ));
        if index != expected {
            self.mismatches.push((expected, index));
        }
        self.next += 1;
    }
    pub fn reversed_rows(&self) -> bool {
        self.cols > 1
            && self.next == self.keys
            && self.mismatches.len() >= self.keys / 2
            && self.mismatches.iter().all(|&(expected, got)| {
                got == expected / self.cols * self.cols + self.cols - 1 - expected % self.cols
            })
    }
    pub fn result(&self) -> String {
        let mut text = format!(
            "Touches : {}/{} appuis ; {} erreur(s)\n",
            self.next,
            self.keys,
            self.mismatches.len()
        );
        if self.reversed_rows() {
            text.push_str("Diagnostic : ordre droite→gauche probable.\n");
        }
        if self.orientation == Some(false) {
            text.push_str("Diagnostic : rotation de l'image incorrecte ?\n");
        }
        for line in &self.presses {
            text.push_str(line);
            text.push('\n');
        }
        text.push_str(&format!(
            "Images : {}\nLuminosité : {}\n",
            self.image, self.brightness
        ));
        text
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mapping_and_orientation() {
        let mut s = Session::new(6, 3);
        for i in [2, 1, 0, 5, 4, 3] {
            s.press("01 AB", i);
        }
        assert!(s.reversed_rows());
        s.orientation = Some(false);
        assert!(s.result().contains("rotation de l'image incorrecte ?"));
        assert!(s.result().contains("brut [01 AB] ; décodé 3 ; attendu 1"));
        s.press("FF", 0);
        assert_eq!(s.next, 6);
    }
    #[test]
    fn knobs_are_tried_and_display_only_screens_are_skipped() {
        let model = |id: &str| crate::devices::MODELS.iter().find(|m| m.id == id).unwrap();
        let n1 = model("n1");
        let mut s = Session::for_model(n1);
        assert_eq!(s.keys, n1.inputs() - 3);
        let order = s.order.clone();
        for &index in &order {
            assert_eq!(s.expected(), Some(index));
            s.press("01", index);
            // Un cran de trop sur une molette est sans conséquence.
            if n1.control(index).is_some_and(|c| c.is_momentary()) {
                s.press("01", index);
            }
        }
        assert_eq!((s.next, s.mismatches.len()), (s.keys, 0));
        assert!(s.result().contains("décodé M1 + ; attendu M1 +"));
        assert_eq!(Session::for_model(model("fifine_d6")).keys, 15);
    }
    #[test]
    fn incomplete_or_partial_not_declared_reversed() {
        let mut s = Session::new(6, 3);
        s.press("01", 2);
        assert!(!s.reversed_rows());
        for i in 1..6 {
            s.press("01", i);
        }
        assert!(!s.reversed_rows());
    }
}
