//! Placement de la fenêtre à l'écran.

/// Position (coin haut gauche) d'une fenêtre collée au coin bas droit
/// de la zone de travail (barre des tâches exclue), avec une marge.
pub fn coin_bas_droite(
    origine: (i32, i32),
    zone: (u32, u32),
    fenetre: (u32, u32),
    marge: i32,
) -> (i32, i32) {
    let x = origine.0 + zone.0 as i32 - fenetre.0 as i32 - marge;
    let y = origine.1 + zone.1 as i32 - fenetre.1 as i32 - marge;
    (x.max(origine.0), y.max(origine.1))
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
