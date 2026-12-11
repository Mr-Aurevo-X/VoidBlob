// Copyright (c) 2026 Mr-Aurevo-X. All rights reserved.
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0

//! Couleurs Void Glow, en composantes de 0 à 1.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rvb(pub f32, pub f32, pub f32);

/// Couleur à partir d'un code 0xRRVVBB.
pub const fn hex(c: u32) -> Rvb {
    Rvb(
        ((c >> 16) & 255) as f32 / 255.0,
        ((c >> 8) & 255) as f32 / 255.0,
        (c & 255) as f32 / 255.0,
    )
}

pub const CYAN: Rvb = hex(0x6a9bb8);
pub const ROUGE: Rvb = hex(0xe03545);
pub const BLANC: Rvb = hex(0xffffff);
pub const NUIT: Rvb = hex(0x0e161e);

/// Interpolation linéaire entre deux couleurs ; `t` est borné entre 0 et 1.
pub fn melanger(a: Rvb, b: Rvb, t: f32) -> Rvb {
    let k = t.clamp(0.0, 1.0);
    let m = |x: f32, y: f32| x * (1.0 - k) + y * k;
    Rvb(m(a.0, b.0), m(a.1, b.1), m(a.2, b.2))
}

/// Couleur du blob selon son niveau de stress : 0 = cyan calme, 1 = rouge.
pub fn couleur_stress(stress: f32) -> Rvb {
    melanger(CYAN, ROUGE, stress)
}

#[cfg(test)]
impl Rvb {
    /// Code 0xRRVVBB arrondi (pratique pour les tests).
    pub fn en_hex(self) -> u32 {
        let c = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u32;
        (c(self.0) << 16) | (c(self.1) << 8) | c(self.2)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_couleurs_void_glow() {
        assert_eq!(CYAN.en_hex(), 0x6a9bb8);
        assert_eq!(ROUGE.en_hex(), 0xe03545);
    }

    #[test]
    fn le_stress_va_du_cyan_au_rouge() {
        assert_eq!(couleur_stress(0.0).en_hex(), 0x6a9bb8);
        assert_eq!(couleur_stress(1.0).en_hex(), 0xe03545);
        assert_eq!(couleur_stress(0.5).en_hex(), 0xa5687f);
    }

    #[test]
    fn le_melange_est_borne() {
        assert_eq!(melanger(CYAN, ROUGE, -3.0), CYAN);
        assert_eq!(melanger(CYAN, ROUGE, 7.0), ROUGE);
    }
}
