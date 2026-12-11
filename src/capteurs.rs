// Copyright (c) 2026 Mr-Aurevo-X. All rights reserved.
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0

//! Lecture de l'état du PC. Lecture seule : rien n'est modifié, aucune frappe,
//! aucun titre de fenêtre, aucun contenu n'est lu. Seul le nom de fichier du processus
//! au premier plan est comparé à la liste de jeux, puis oublié.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use sysinfo::{CpuRefreshKind, Disks, MemoryRefreshKind, RefreshKind, System};

use crate::humeur::{est_un_jeu, Mesure};

/// Le remplissage du disque bouge lentement : on ne le relit qu'une fois par minute.
const PERIODE_DISQUE: Duration = Duration::from_secs(60);

pub struct Capteurs {
    systeme: System,
    disques: Option<Disks>,
    racine_systeme: PathBuf,
    disque_lu: Option<Instant>,
    disque_pct: Option<f32>,
    jeux: Vec<String>,
}

impl Capteurs {
    pub fn new(jeux: Vec<String>) -> Self {
        let systeme = System::new_with_specifics(
            RefreshKind::new()
                .with_cpu(CpuRefreshKind::new().with_cpu_usage())
                .with_memory(MemoryRefreshKind::new().with_ram()),
        );
        let lecteur = std::env::var("SystemDrive").unwrap_or_else(|_| "C:".into());
        Self {
            systeme,
            disques: None,
            racine_systeme: PathBuf::from(format!("{lecteur}\\")),
            disque_lu: None,
            disque_pct: None,
            jeux,
        }
    }

    /// Mesure complète : CPU, RAM, disque système, inactivité, plein écran, heure.
    pub fn mesurer(&mut self) -> Mesure {
        self.systeme.refresh_cpu_usage();
        self.systeme.refresh_memory_specifics(MemoryRefreshKind::new().with_ram());
        let total = self.systeme.total_memory();
        let ram_pct = (total > 0).then(|| self.systeme.used_memory() as f32 * 100.0 / total as f32);
        Mesure {
            cpu_pct: Some(self.systeme.global_cpu_usage()),
            ram_pct,
            disque_pct: self.disque(),
            inactif_s: inactivite_s(),
            plein_ecran: self.en_jeu(),
            heure: heure_locale(),
        }
    }

    /// Mesure minimale pour la veille de jeu : seulement le plein écran et l'heure.
    pub fn mesurer_en_jeu(&self) -> Mesure {
        Mesure { plein_ecran: self.en_jeu(), heure: heure_locale(), ..Mesure::default() }
    }

    /// Plein écran signalé par Windows, ou jeu de la liste au premier plan.
    fn en_jeu(&self) -> bool {
        plein_ecran()
            || (!self.jeux.is_empty() && processus_premier_plan().is_some_and(|exe| est_un_jeu(&exe, &self.jeux)))
    }

    fn disque(&mut self) -> Option<f32> {
        if self.disque_lu.is_some_and(|t| t.elapsed() < PERIODE_DISQUE) {
            return self.disque_pct;
        }
        self.disque_lu = Some(Instant::now());
        let disques = self.disques.get_or_insert_with(Disks::new_with_refreshed_list);
        disques.refresh();
        self.disque_pct = disques
            .list()
            .iter()
            .find(|d| d.mount_point() == self.racine_systeme)
            .filter(|d| d.total_space() > 0)
            .map(|d| (d.total_space() - d.available_space()) as f32 * 100.0 / d.total_space() as f32);
        self.disque_pct
    }
}

/// Secondes écoulées depuis la dernière action au clavier ou à la souris
/// (seulement l'instant, jamais la touche).
#[cfg(windows)]
pub fn inactivite_s() -> Option<u64> {
    use windows_sys::Win32::System::SystemInformation::GetTickCount;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
    let mut info = LASTINPUTINFO { cbSize: size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
    // SAFETY : `info` est une structure valide dont la taille est renseignée.
    if unsafe { GetLastInputInfo(&mut info) } == 0 {
        return None;
    }
    // SAFETY : aucun argument.
    let maintenant = unsafe { GetTickCount() };
    Some(u64::from(maintenant.wrapping_sub(info.dwTime)) / 1000)
}

/// Vrai quand Windows signale une application en plein écran (jeu Direct3D, présentation, vidéo).
#[cfg(windows)]
pub fn plein_ecran() -> bool {
    use windows_sys::Win32::UI::Shell::{
        SHQueryUserNotificationState, QUNS_BUSY, QUNS_PRESENTATION_MODE, QUNS_RUNNING_D3D_FULL_SCREEN,
    };
    let mut etat = 0;
    // SAFETY : `etat` est un entier valide où Windows écrit l'état.
    let hr = unsafe { SHQueryUserNotificationState(&mut etat) };
    hr >= 0 && matches!(etat, QUNS_BUSY | QUNS_RUNNING_D3D_FULL_SCREEN | QUNS_PRESENTATION_MODE)
}

/// Nom de fichier (ex. `cs2.exe`) du processus qui possède la fenêtre au premier plan.
#[cfg(windows)]
pub fn processus_premier_plan() -> Option<String> {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};
    // SAFETY : appels sans pointeur, ou avec des tampons locaux dont la taille est donnée.
    unsafe {
        let fenetre = GetForegroundWindow();
        if fenetre.is_null() {
            return None;
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(fenetre, &mut pid);
        if pid == 0 {
            return None;
        }
        let processus = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if processus.is_null() {
            return None;
        }
        let mut tampon = [0u16; 1024];
        let mut longueur = tampon.len() as u32;
        let ok = QueryFullProcessImageNameW(processus, PROCESS_NAME_WIN32, tampon.as_mut_ptr(), &mut longueur);
        CloseHandle(processus);
        if ok == 0 {
            return None;
        }
        let chemin = String::from_utf16_lossy(&tampon[..longueur as usize]);
        chemin.rsplit(['\\', '/']).next().map(str::to_string)
    }
}

/// Heure locale exacte, avec le jour de la semaine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Moment {
    pub heure: u8,
    pub minute: u8,
    /// 0 = dimanche, 6 = samedi.
    pub jour: u8,
}

impl Moment {
    pub fn week_end(self) -> bool {
        self.jour == 0 || self.jour == 6
    }
}

#[cfg(windows)]
pub fn moment_local() -> Moment {
    use windows_sys::Win32::Foundation::SYSTEMTIME;
    use windows_sys::Win32::System::SystemInformation::GetLocalTime;
    // SAFETY : SYSTEMTIME est une structure de données simple, remplie par Windows.
    let mut t: SYSTEMTIME = unsafe { std::mem::zeroed() };
    unsafe { GetLocalTime(&mut t) };
    Moment { heure: t.wHour as u8, minute: t.wMinute as u8, jour: t.wDayOfWeek as u8 }
}

pub fn heure_locale() -> u8 {
    moment_local().heure
}

#[cfg(not(windows))]
pub fn inactivite_s() -> Option<u64> {
    None
}
#[cfg(not(windows))]
pub fn plein_ecran() -> bool {
    false
}
#[cfg(not(windows))]
pub fn processus_premier_plan() -> Option<String> {
    None
}
#[cfg(not(windows))]
pub fn moment_local() -> Moment {
    Moment { heure: 12, minute: 0, jour: 3 }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Lit le vrai système : lancer avec `cargo test -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn mesure_reelle() {
        let mut c = Capteurs::new(Vec::new());
        c.mesurer();
        std::thread::sleep(Duration::from_millis(500));
        let m = c.mesurer();
        println!("{m:?}, premier plan : {:?}", processus_premier_plan());
        assert!(m.cpu_pct.is_some_and(|v| (0.0..=100.0).contains(&v)));
        assert!(m.ram_pct.is_some_and(|v| v > 0.0 && v <= 100.0));
        assert!(m.disque_pct.is_some_and(|v| v > 0.0 && v <= 100.0));
        assert!(m.inactif_s.is_some());
        assert!(m.heure < 24);
    }
}
