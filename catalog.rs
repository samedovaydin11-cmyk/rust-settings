//! Каталог экранов настроек Android. Без зависимостей, чтобы его можно было
//! проверять тестами на обычном компьютере.

/// Как именно открывать экран.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    /// `am start -a <action>`
    Action(&'static str),
    /// Показать окно выбора клавиатуры (InputMethodManager).
    InputMethodPicker,
}

#[derive(Debug, Clone, Copy)]
pub struct Entry {
    pub title: &'static str,
    pub hint: &'static str,
    pub target: Target,
}

#[derive(Debug, Clone, Copy)]
pub struct Category {
    pub title: &'static str,
    pub entries: &'static [Entry],
}

const fn a(title: &'static str, hint: &'static str, action: &'static str) -> Entry {
    Entry { title, hint, target: Target::Action(action) }
}

pub const CATEGORIES: &[Category] = &[
    Category {
        title: "Главное",
        entries: &[
            a("Настройки Android", "Главный экран системных настроек", "android.settings.SETTINGS"),
            a("О телефоне", "Модель, версия Android, номер сборки", "android.settings.DEVICE_INFO_SETTINGS"),
            a("Для разработчиков", "Появляется после 7 нажатий на номер сборки", "android.settings.APPLICATION_DEVELOPMENT_SETTINGS"),
        ],
    },
    Category {
        title: "Сеть и SIM",
        entries: &[
            a("Сеть и подключения", "Общие настройки беспроводных сетей", "android.settings.WIRELESS_SETTINGS"),
            a("Мобильная сеть и SIM", "Операторы, выбор сети", "android.settings.NETWORK_OPERATOR_SETTINGS"),
            a("Мобильные данные и роуминг", "Передача данных, роуминг", "android.settings.DATA_ROAMING_SETTINGS"),
            a("Расход трафика", "Использование данных", "android.settings.DATA_USAGE_SETTINGS"),
            a("Wi-Fi", "Сети и пароли", "android.settings.WIFI_SETTINGS"),
            a("Bluetooth", "Подключённые устройства", "android.settings.BLUETOOTH_SETTINGS"),
            a("Режим полёта", "Отключение всех радиомодулей", "android.settings.AIRPLANE_MODE_SETTINGS"),
            a("NFC", "Бесконтактные платежи", "android.settings.NFC_SETTINGS"),
            a("VPN", "Профили VPN", "android.settings.VPN_SETTINGS"),
            a("Трансляция экрана", "Cast", "android.settings.CAST_SETTINGS"),
        ],
    },
    Category {
        title: "Ввод и язык",
        entries: &[
            a("Клавиатура и способы ввода", "Включение и отключение клавиатур, T9", "android.settings.INPUT_METHOD_SETTINGS"),
            Entry {
                title: "Выбор клавиатуры",
                hint: "Окно выбора клавиатуры по умолчанию",
                target: Target::InputMethodPicker,
            },
            a("Языки", "Язык системы", "android.settings.LOCALE_SETTINGS"),
            a("Личный словарь", "Слова для подсказок", "android.settings.USER_DICTIONARY_SETTINGS"),
            a("Физическая клавиатура", "Подключённые клавиатуры", "android.settings.HARD_KEYBOARD_SETTINGS"),
            a("Голосовой ввод", "Службы распознавания речи", "android.settings.VOICE_INPUT_SETTINGS"),
            a("Дата и время", "Часовой пояс, формат", "android.settings.DATE_SETTINGS"),
        ],
    },
    Category {
        title: "Экран и звук",
        entries: &[
            a("Экран", "Яркость, тайм-аут, размер шрифта", "android.settings.DISPLAY_SETTINGS"),
            a("Звук", "Громкость, мелодии, вибрация", "android.settings.SOUND_SETTINGS"),
            a("Ночной режим", "Тёплые тона экрана", "android.settings.NIGHT_DISPLAY_SETTINGS"),
            a("Заставка", "Экранная заставка", "android.settings.DREAM_SETTINGS"),
            a("Субтитры", "Параметры субтитров", "android.settings.CAPTIONING_SETTINGS"),
            a("Домашний экран по умолчанию", "Выбор лаунчера", "android.settings.HOME_SETTINGS"),
        ],
    },
    Category {
        title: "Приложения",
        entries: &[
            a("Приложения", "Список приложений", "android.settings.APPLICATION_SETTINGS"),
            a("Все приложения", "Полный список, включая системные", "android.settings.MANAGE_ALL_APPLICATIONS_SETTINGS"),
            a("Приложения по умолчанию", "Браузер, звонки, SMS, лаунчер", "android.settings.MANAGE_DEFAULT_APPS_SETTINGS"),
            a("Уведомления приложений", "Какие приложения присылают уведомления", "android.settings.ALL_APPS_NOTIFICATION_SETTINGS"),
            a("Доступ к уведомлениям", "Приложения, читающие уведомления", "android.settings.NOTIFICATION_LISTENER_SETTINGS"),
            a("Доступ ко всем файлам", "Разрешение «Все файлы»", "android.settings.MANAGE_ALL_FILES_ACCESS_PERMISSION"),
            a("Оптимизация батареи", "Исключения из экономии заряда", "android.settings.IGNORE_BATTERY_OPTIMIZATION_SETTINGS"),
            a("Просмотр веб-страниц", "Системный WebView", "android.settings.WEBVIEW_SETTINGS"),
        ],
    },
    Category {
        title: "Безопасность и аккаунты",
        entries: &[
            a("Безопасность", "Блокировка экрана, шифрование", "android.settings.SECURITY_SETTINGS"),
            a("Конфиденциальность", "Разрешения и данные", "android.settings.PRIVACY_SETTINGS"),
            a("Геолокация", "Доступ к местоположению", "android.settings.LOCATION_SOURCE_SETTINGS"),
            a("Специальные возможности", "Помощь при ограничениях", "android.settings.ACCESSIBILITY_SETTINGS"),
            a("Биометрия", "Добавить отпечаток или лицо", "android.settings.BIOMETRIC_ENROLL"),
            a("Аккаунты и синхронизация", "Синхронизация данных", "android.settings.SYNC_SETTINGS"),
            a("Добавить аккаунт", "Google и другие аккаунты", "android.settings.ADD_ACCOUNT_SETTINGS"),
        ],
    },
    Category {
        title: "Память и питание",
        entries: &[
            a("Память устройства", "Хранилище и очистка", "android.settings.INTERNAL_STORAGE_SETTINGS"),
            a("Карта памяти", "SD-карта и USB", "android.settings.MEMORY_CARD_SETTINGS"),
            a("Экономия заряда", "Режим энергосбережения", "android.settings.BATTERY_SAVER_SETTINGS"),
            a("Печать", "Службы печати", "android.settings.ACTION_PRINT_SETTINGS"),
        ],
    },
];

/// Всего записей (для счётчика).
pub fn total() -> usize {
    CATEGORIES.iter().map(|c| c.entries.len()).sum()
}

/// Фильтр по тексту запроса (без учёта регистра).
pub fn matches(entry: &Entry, query: &str) -> bool {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return true;
    }
    let hay = format!("{} {}", entry.title, entry.hint).to_lowercase();
    if hay.contains(&q) {
        return true;
    }
    match entry.target {
        Target::Action(act) => act.to_lowercase().contains(&q),
        Target::InputMethodPicker => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn catalog_not_empty() {
        assert!(total() >= 40);
    }

    #[test]
    fn actions_are_unique_and_well_formed() {
        let mut seen = HashSet::new();
        for c in CATEGORIES {
            for e in c.entries {
                if let Target::Action(act) = e.target {
                    assert!(act.starts_with("android.settings."), "{act}");
                    assert!(!act.contains(' '), "{act}");
                    assert!(seen.insert(act), "дубликат: {act}");
                }
                assert!(!e.title.is_empty() && !e.hint.is_empty());
            }
        }
    }

    #[test]
    fn titles_have_no_mixed_scripts() {
        // ловим опечатки: латинская буква внутри русского слова
        for c in CATEGORIES {
            for e in c.entries {
                for word in e.title.split_whitespace() {
                    let cyr = word.chars().any(|ch| ('а'..='я').contains(&ch.to_lowercase().next().unwrap()) || ch == 'ё' || ch == 'Ё');
                    let lat = word.chars().any(|ch| ch.is_ascii_alphabetic());
                    assert!(!(cyr && lat), "смешанные алфавиты в слове «{word}» ({})", e.title);
                }
            }
        }
    }

    #[test]
    fn search_works() {
        let kb = CATEGORIES.iter().flat_map(|c| c.entries).filter(|e| matches(e, "клавиатур")).count();
        assert!(kb >= 2);
        let sim = CATEGORIES.iter().flat_map(|c| c.entries).filter(|e| matches(e, "sim")).count();
        assert!(sim >= 1);
        let all = CATEGORIES.iter().flat_map(|c| c.entries).filter(|e| matches(e, "  ")).count();
        assert_eq!(all, total());
    }

    #[test]
    fn picker_present() {
        assert!(CATEGORIES.iter().flat_map(|c| c.entries).any(|e| e.target == Target::InputMethodPicker));
    }
}
