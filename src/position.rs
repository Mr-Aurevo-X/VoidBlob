// Copyright (c) 2026 Mr-Aurevo-X. All rights reserved.
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0

//! Géométrie de la fenêtre, en pixels physiques. Fonctions pures.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Rect {
    pub fn contient(&self, x: i32, y: i32) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }
}

/// Position (coin haut gauche) d'une fenêtre collée au coin bas droit
/// de la zone de travail (barre des tâches exclue), avec une marge.
pub fn coin_bas_droite(origine: (i32, i32), zone: (u32, u32), fenetre: (u32, u32), marge: i32) -> (i32, i32) {
    let x = origine.0 + zone.0 as i32 - fenetre.0 as i32 - marge;
    let y = origine.1 + zone.1 as i32 - fenetre.1 as i32 - marge;
    (x.max(origine.0), y.max(origine.1))
}

/// Une position retenue n'est reprise que si le centre du blob tombe encore
/// dans la zone de travail d'un écran (l'écran a pu être débranché).
pub fn position_valide(pos: (i32, i32), cote: i32, zones: &[Rect]) -> bool {
    let (cx, cy) = (pos.0 + cote / 2, pos.1 + cote / 2);
    zones.iter().any(|z| z.contient(cx, cy))
}

/// Nouvelle position quand la taille change : le coin bas droit du blob reste en place.
pub fn garder_coin_bas_droite(pos: (i32, i32), ancien_cote: i32, nouveau_cote: i32) -> (i32, i32) {
    (pos.0 + ancien_cote - nouveau_cote, pos.1 + ancien_cote - nouveau_cote)
}

/// Fenêtre agrandie pour afficher la bulle au-dessus du blob (ou en dessous s'il n'y a pas
/// la place), sans que le blob bouge à l'écran. Renvoie le rectangle et si la bulle est en bas.
pub fn rect_avec_bulle(blob: Rect, zone: Rect, largeur: i32, hauteur_bulle: i32) -> (Rect, bool) {
    let w = largeur.max(blob.w);
    let h = blob.h + hauteur_bulle;
    let x_ideal = blob.x + blob.w / 2 - w / 2;
    let x = x_ideal.min(zone.x + zone.w - w).max(zone.x);
    // Le blob doit rester entièrement dans la fenêtre agrandie.
    let x = x.min(blob.x).max(blob.x + blob.w - w);
    let en_bas = blob.y - hauteur_bulle < zone.y;
    let y = if en_bas { blob.y } else { blob.y - hauteur_bulle };
    (Rect { x, y, w, h }, en_bas)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ECRAN: Rect = Rect { x: 0, y: 0, w: 1920, h: 1040 };

    #[test]
    fn colle_au_coin_bas_droite_avec_marge() {
        assert_eq!(coin_bas_droite((0, 0), (1920, 1040), (160, 160), 16), (1744, 864));
    }

    #[test]
    fn tient_compte_d_un_ecran_decale() {
        assert_eq!(coin_bas_droite((-1920, 0), (1920, 1080), (100, 100), 0), (-100, 980));
    }

    #[test]
    fn ne_sort_jamais_de_la_zone_si_la_fenetre_est_trop_grande() {
        assert_eq!(coin_bas_droite((0, 0), (100, 100), (300, 300), 10), (0, 0));
    }

    #[test]
    fn position_retenue_valide_seulement_sur_un_ecran_present() {
        assert!(position_valide((1700, 800), 160, &[ECRAN]));
        assert!(!position_valide((2500, 800), 160, &[ECRAN]));
        let second = Rect { x: 1920, y: 0, w: 1920, h: 1080 };
        assert!(position_valide((2500, 800), 160, &[ECRAN, second]));
    }

    #[test]
    fn changer_de_taille_garde_le_coin_bas_droite() {
        assert_eq!(garder_coin_bas_droite((1000, 800), 160, 220), (940, 740));
        assert_eq!(garder_coin_bas_droite((1000, 800), 160, 112), (1048, 848));
    }

    #[test]
    fn bulle_au_dessus_centree_sur_le_blob() {
        let blob = Rect { x: 1000, y: 800, w: 160, h: 160 };
        let (r, en_bas) = rect_avec_bulle(blob, ECRAN, 260, 90);
        assert!(!en_bas);
        assert_eq!(r, Rect { x: 950, y: 710, w: 260, h: 250 });
    }

    #[test]
    fn bulle_recadree_contre_le_bord_droit_sans_deplacer_le_blob() {
        let blob = Rect { x: 1744, y: 864, w: 160, h: 160 };
        let (r, _) = rect_avec_bulle(blob, ECRAN, 260, 90);
        assert_eq!(r.x + r.w, 1920);
        assert!(r.x <= blob.x && r.x + r.w >= blob.x + blob.w);
        assert_eq!(r.y + r.h, blob.y + blob.h, "le bas du blob ne bouge pas");
    }

    #[test]
    fn bulle_en_dessous_quand_le_blob_est_en_haut() {
        let blob = Rect { x: 500, y: 20, w: 160, h: 160 };
        let (r, en_bas) = rect_avec_bulle(blob, ECRAN, 260, 90);
        assert!(en_bas);
        assert_eq!(r.y, 20);
        assert_eq!(r.h, 250);
    }
}
