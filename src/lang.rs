//! UI strings. Adding a language = one entry in `LANGS` (plus its NSIS name in
//! `installer/installer.nsi`). Codes are ISO 639-1, matched against the primary
//! subtag of the Windows locale (`pt-BR` -> `pt`). The first entry is the fallback.

pub struct Txt {
    pub title: &'static str,
    pub hours: &'static str,
    pub minutes: &'static str,
    pub start: &'static str,
    pub cancel: &'static str,
    pub shutdown_in: &'static str,
    pub failed: &'static str,
    pub warning: &'static str,
}

pub static LANGS: &[(&str, Txt)] = &[
    (
        "en",
        Txt {
            title: "Shutdown Timer",
            hours: "hours",
            minutes: "minutes",
            start: "Start timer",
            cancel: "Cancel",
            shutdown_in: "PC will shut down in",
            failed: "Shutdown failed",
            warning: "Forced shutdown: unsaved work will be lost.\nClosing this window cancels the timer.",
        },
    ),
    (
        "cs",
        Txt {
            title: "Časovač vypnutí",
            hours: "hodiny",
            minutes: "minuty",
            start: "Spustit časovač",
            cancel: "Zrušit",
            shutdown_in: "PC se vypne za",
            failed: "Vypnutí se nezdařilo",
            warning: "Vynucené vypnutí: neuložená práce bude ztracena.\nZavřením tohoto okna časovač zrušíte.",
        },
    ),
    (
        "de",
        Txt {
            title: "Abschalt-Timer",
            hours: "Stunden",
            minutes: "Minuten",
            start: "Timer starten",
            cancel: "Abbrechen",
            shutdown_in: "PC fährt herunter in",
            failed: "Herunterfahren fehlgeschlagen",
            warning: "Erzwungenes Herunterfahren: Nicht gespeicherte Arbeit geht verloren.\nSchließen dieses Fensters bricht den Timer ab.",
        },
    ),
    (
        "el",
        Txt {
            title: "Χρονόμετρο τερματισμού",
            hours: "ώρες",
            minutes: "λεπτά",
            start: "Έναρξη",
            cancel: "Ακύρωση",
            shutdown_in: "Τερματισμός σε",
            failed: "Ο τερματισμός απέτυχε",
            warning: "Αναγκαστικός τερματισμός: η μη αποθηκευμένη εργασία θα χαθεί.\nΤο κλείσιμο του παραθύρου ακυρώνει το χρονόμετρο.",
        },
    ),
    (
        "es",
        Txt {
            title: "Temporizador de apagado",
            hours: "horas",
            minutes: "minutos",
            start: "Iniciar",
            cancel: "Cancelar",
            shutdown_in: "El PC se apagará en",
            failed: "Error al apagar",
            warning: "Apagado forzado: se perderá el trabajo no guardado.\nCerrar esta ventana cancela el temporizador.",
        },
    ),
    (
        "fi",
        Txt {
            title: "Sammutusajastin",
            hours: "tuntia",
            minutes: "minuuttia",
            start: "Käynnistä ajastin",
            cancel: "Peruuta",
            shutdown_in: "Sammutukseen",
            failed: "Sammutus epäonnistui",
            warning: "Pakotettu sammutus: tallentamattomat työt menetetään.\nIkkunan sulkeminen peruuttaa ajastimen.",
        },
    ),
    (
        "fr",
        Txt {
            title: "Minuteur d'arrêt",
            hours: "heures",
            minutes: "minutes",
            start: "Démarrer",
            cancel: "Annuler",
            shutdown_in: "Le PC s'éteindra dans",
            failed: "Échec de l'arrêt",
            warning: "Arrêt forcé : le travail non enregistré sera perdu.\nFermer cette fenêtre annule le minuteur.",
        },
    ),
    (
        "hu",
        Txt {
            title: "Leállítási időzítő",
            hours: "óra",
            minutes: "perc",
            start: "Időzítő indítása",
            cancel: "Mégse",
            shutdown_in: "Leállításig",
            failed: "A leállítás sikertelen",
            warning: "Kényszerített leállítás: a nem mentett munka elvész.\nAz ablak bezárása megszakítja az időzítőt.",
        },
    ),
    (
        "it",
        Txt {
            title: "Timer Spegnimento",
            hours: "ore",
            minutes: "minuti",
            start: "Avvia timer",
            cancel: "Annulla",
            shutdown_in: "Il PC si spegnerà tra",
            failed: "Spegnimento non riuscito",
            warning: "Spegnimento forzato: il lavoro non salvato andrà perso.\nChiudere questa finestra annulla il timer.",
        },
    ),
    (
        "nl",
        Txt {
            title: "Afsluittimer",
            hours: "uur",
            minutes: "minuten",
            start: "Timer starten",
            cancel: "Annuleren",
            shutdown_in: "PC sluit af over",
            failed: "Afsluiten mislukt",
            warning: "Geforceerd afsluiten: niet-opgeslagen werk gaat verloren.\nDit venster sluiten annuleert de timer.",
        },
    ),
    (
        "pl",
        Txt {
            title: "Wyłącznik czasowy",
            hours: "godziny",
            minutes: "minuty",
            start: "Uruchom",
            cancel: "Anuluj",
            shutdown_in: "Wyłączenie za",
            failed: "Wyłączanie nie powiodło się",
            warning: "Wymuszone wyłączenie: niezapisana praca zostanie utracona.\nZamknięcie tego okna anuluje odliczanie.",
        },
    ),
    (
        "pt",
        Txt {
            title: "Temporizador de encerramento",
            hours: "horas",
            minutes: "minutos",
            start: "Iniciar",
            cancel: "Cancelar",
            shutdown_in: "O PC encerra dentro de",
            failed: "Falha ao encerrar",
            warning: "Encerramento forçado: o trabalho não guardado será perdido.\nFechar esta janela cancela o temporizador.",
        },
    ),
    (
        "ru",
        Txt {
            title: "Таймер выключения",
            hours: "часы",
            minutes: "минуты",
            start: "Запустить",
            cancel: "Отмена",
            shutdown_in: "ПК выключится через",
            failed: "Не удалось выключить",
            warning: "Принудительное выключение: несохранённые данные будут потеряны.\nЗакрытие окна отменяет таймер.",
        },
    ),
    (
        "sv",
        Txt {
            title: "Avstängningstimer",
            hours: "timmar",
            minutes: "minuter",
            start: "Starta timer",
            cancel: "Avbryt",
            shutdown_in: "Datorn stängs av om",
            failed: "Avstängningen misslyckades",
            warning: "Tvingad avstängning: osparat arbete går förlorat.\nOm du stänger fönstret avbryts timern.",
        },
    ),
    (
        "tr",
        Txt {
            title: "Kapatma Zamanlayıcısı",
            hours: "saat",
            minutes: "dakika",
            start: "Başlat",
            cancel: "İptal",
            shutdown_in: "Kapanmaya kalan",
            failed: "Kapatma başarısız",
            warning: "Zorla kapatma: kaydedilmemiş çalışmalar kaybolur.\nBu pencereyi kapatmak zamanlayıcıyı iptal eder.",
        },
    ),
    (
        "uk",
        Txt {
            title: "Таймер вимкнення",
            hours: "години",
            minutes: "хвилини",
            start: "Запустити",
            cancel: "Скасувати",
            shutdown_in: "ПК вимкнеться через",
            failed: "Не вдалося вимкнути",
            warning: "Примусове вимкнення: незбережені дані буде втрачено.\nЗакриття вікна скасовує таймер.",
        },
    ),
];

/// Picks the strings for a Windows locale such as `it-IT` or `pt_BR`; unknown or missing -> English.
pub fn pick(locale: Option<&str>) -> &'static Txt {
    let code = locale.and_then(|l| l.split(['-', '_']).next()).unwrap_or("");
    LANGS.iter().find(|(c, _)| c.eq_ignore_ascii_case(code)).map_or(&LANGS[0].1, |(_, t)| t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_by_primary_subtag() {
        for (code, t) in LANGS {
            assert!(std::ptr::eq(pick(Some(&format!("{code}-XX"))), t), "{code}");
            assert_eq!(LANGS.iter().filter(|(c, _)| c == code).count(), 1, "duplicate {code}");
        }
        assert_eq!(pick(Some("IT_ch")).start, "Avvia timer");
        assert_eq!(pick(Some("pt-BR")).cancel, "Cancelar");
        assert_eq!(pick(Some("ja-JP")).start, "Start timer");
        assert_eq!(pick(Some("")).start, "Start timer");
        assert_eq!(pick(None).start, "Start timer");
    }
}
