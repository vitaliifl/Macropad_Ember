//! Keycodes of the firmware and their names.
use crate::config::{Action, Config, SETUP_LAYER};
use crate::i18n::tr;

pub const CTRL: u16 = 0x0100;
pub const SHIFT: u16 = 0x0200;
pub const ALT: u16 = 0x0400;
pub const WIN: u16 = 0x0800;
pub const ACT: u16 = 0x7E07;
pub const HOLD_SETUP: u16 = 0x4000 | (SETUP_LAYER as u16) << 8;

pub const LAYER_NAMES: [&str; 8] = ["Медіа", "Fusion 360", "F13-F21", "Налаштування", "Слайсер", "Браузер", "Шар 6", "Шар 7"];

pub const MEDIA: &[(u16, &str, &str)] = &[
    (0xAE, "Пауза / грати", "Пауза"), (0xAC, "Попередній трек", "Назад"), (0xAB, "Наступний трек", "Далі"), (0xAD, "Стоп", "Стоп"),
    (0xA8, "Вимкнути звук", "Тиша"), (0xA9, "Гучніше", "Гучн+"), (0xAA, "Тихіше", "Гучн-"),
    (0xBD, "Екран яскравіше", "Екран+"), (0xBE, "Екран темніше", "Екран-"),
    (0xB2, "Калькулятор", "Кальк"), (0xB3, "Провідник", "Провідн"), (0xB1, "Пошта", "Пошта"), (0xB5, "Домашня сторінка", "Дім"),
];
pub const MOUSE: &[(u16, &str, &str)] = &[
    (0xD9, "Коліщатко вгору", "Вгору"), (0xDA, "Коліщатко вниз", "Вниз"), (0xDB, "Коліщатко вліво", "Вліво"), (0xDC, "Коліщатко вправо", "Вправо"),
    (0xD1, "Ліва кнопка", "ЛКМ"), (0xD2, "Права кнопка", "ПКМ"), (0xD3, "Середня кнопка", "СКМ"), (0xD4, "Кнопка «назад»", "Миша<"), (0xD5, "Кнопка «вперед»", "Миша>"),
];
pub const PAD: &[(u16, &str, &str)] = &[
    (0x5200, "Шар «Медіа»", "Медіа"), (0x5201, "Шар «Fusion 360»", "Fusion"), (0x5202, "Шар «F13-F21»", "F-кл"), (0x5204, "Шар «Слайсер»", "Слайсер"),
    (0x5205, "Шар «Браузер»", "Браузер"), (0x5206, "Шар 6", "Шар 6"), (0x5207, "Шар 7", "Шар 7"),
    (0x7842, "Світло ввімк. / вимк.", "Світло"), (0x7843, "Наступний ефект", "Режим+"), (0x7844, "Попередній ефект", "Режим-"),
    (0x7849, "Світло яскравіше", "Яскр+"), (0x784A, "Світло темніше", "Яскр-"), (0x784B, "Ефект швидше", "Швид+"), (0x784C, "Ефект повільніше", "Швид-"),
    (0x7E00, "Крутилка: яскравість", "Яскр"), (0x7E01, "Крутилка: режим", "Режим"), (0x7E02, "Крутилка: колір", "Колір"), (0x7E03, "Крутилка: швидкість", "Швидк"),
    (0x7E04, "Крутилка: насиченість", "Насич"), (0x7E05, "Збільшити вибране", "+"), (0x7E06, "Зменшити вибране", "-"),
];
/// Plain keys in the order of the picker
pub fn basic() -> Vec<(u16, String)> {
    let mut v: Vec<(u16, String)> = (0..26).map(|i| (4 + i, ((b'A' + i as u8) as char).to_string())).collect();
    v.extend((0..10).map(|i| (0x1E + i, ((i + 1) % 10).to_string())));
    v.extend((0..12).map(|i| (0x3A + i, format!("F{}", i + 1))));
    v.extend((0..12).map(|i| (0x68 + i, format!("F{}", i + 13))));
    for (k, n) in [
        (0x28, "Enter"), (0x29, "Esc"), (0x2A, "Backspace"), (0x2B, "Tab"), (0x2C, "Пробіл"), (0x4C, "Delete"), (0x49, "Insert"), (0x4A, "Home"), (0x4D, "End"),
        (0x4B, "PgUp"), (0x4E, "PgDn"), (0x50, "Вліво"), (0x4F, "Вправо"), (0x52, "Вгору"), (0x51, "Вниз"), (0x2D, "-"), (0x2E, "="), (0x2F, "["), (0x30, "]"), (0x31, "\\"),
        (0x33, ";"), (0x34, "'"), (0x35, "`"), (0x36, ","), (0x37, "."), (0x38, "/"), (0x46, "PrtSc"), (0x48, "Pause"), (0x65, "Меню"),
        (0x57, "Num +"), (0x56, "Num -"), (0x55, "Num *"), (0x54, "Num /"),
        (0xE0, "Ctrl"), (0xE1, "Shift"), (0xE2, "Alt"), (0xE3, "Win"),
    ] {
        v.push((k, tr(n).into()));
    }
    v
}
pub fn action_index(kc: u16) -> Option<usize> {
    (ACT..ACT + 24).contains(&kc).then(|| (kc - ACT) as usize)
}
/// Full description for the settings window
pub fn describe(kc: u16, cfg: &Config) -> String {
    if kc <= 1 {
        return tr("нічого").into();
    }
    if let Some((_, n, _)) = MEDIA.iter().chain(MOUSE).chain(PAD).find(|(k, ..)| *k == kc) {
        return tr(n).into();
    }
    if let Some(i) = action_index(kc) {
        return match &cfg.actions[i] {
            Action::None => tr("дія не налаштована").into(),
            Action::Run { path, .. } => format!("{} {}", tr("Запустити"), file_name(path)),
            Action::Open { target } => format!("{} {}", tr("Відкрити"), file_name(target)),
            Action::Text { text } => format!("{} «{}»", tr("Текст"), text.chars().take(18).collect::<String>()),
        };
    }
    if kc & 0xFF00 == HOLD_SETUP {
        return format!("{} {}", describe(kc & 0xFF, cfg), tr("(утримати: налаштування)"));
    }
    if kc < 0x2000 {
        let name = basic().into_iter().find(|(k, _)| *k == kc & 0xFF).map(|(_, n)| n);
        if let Some(n) = name {
            let mut s = String::new();
            for (bit, m) in [(CTRL, "Ctrl"), (SHIFT, "Shift"), (ALT, "Alt"), (WIN, "Win")] {
                if kc & bit != 0 {
                    s += m;
                    s += " + ";
                }
            }
            return s + &n;
        }
    }
    format!("{} 0x{kc:04X}", tr("код"))
}
/// What the pad itself writes under a key while no label is set. Same words as in the firmware.
pub fn auto_label(kc: u16, layer: usize) -> String {
    const CAD: &[(u16, &'static str)] = &[(6, "Коло"), (15, "Лінія"), (21, "Прямок"), (7, "Розмір"), (23, "Обріз"), (8, "Видавл"), (9, "Скругл"), (20, "Тягни")];
    const SLICER: &[(u16, &str)] = &[(CTRL | 12, "Імпорт"), (4, "Розклад"), (CTRL | 21, "Нарізка"), (16, "Рух"), (21, "Поворот"), (22, "Масштаб"), (0x2B, "Вигляд"), (CTRL | 10, "G-код")];
    const COMMON: &[(u16, &str)] = &[
        (CTRL | 6, "Копія"), (CTRL | 25, "Вставка"), (CTRL | 27, "Виріз"), (CTRL | 29, "Відміна"), (CTRL | 28, "Повтор"), (CTRL | 22, "Зберег"), (CTRL | 4, "Все"),
        (WIN | 15, "Замок"), (WIN | 7, "Стіл"), (WIN | 25, "Буфер"), (WIN | 8, "Теки"), (WIN | SHIFT | 22, "Знімок"), (ALT | 0x50, "Назад#back"), (ALT | 0x4F, "Вперед"), (0x3E, "Онови"), (CTRL | 23, "Нова"), (CTRL | 26, "Закрий"),
        (CTRL | SHIFT | 23, "Поверни"), (CTRL | SHIFT | 0x2B, "Вкл <"), (CTRL | 0x2B, "Вкл >"), (CTRL | 15, "Адреса"), (CTRL | 9, "Пошук"),
    ];
    let own = match layer { 1 => CAD, 4 => SLICER, _ => &[] };
    if let Some((_, n)) = own.iter().chain(COMMON).find(|(k, _)| *k == kc) {
        return tr(n).into();
    }
    if let Some((_, _, n)) = MEDIA.iter().chain(MOUSE).chain(PAD).find(|(k, ..)| *k == kc) {
        return tr(n).into();
    }
    if kc <= 1 { return "-".into(); }
    if action_index(kc).is_some() { return tr("Дія").into(); }
    if kc < 0x2000 {
        let m: String = [(CTRL, 'C'), (SHIFT, 'S'), (ALT, 'A'), (WIN, 'G')].iter().filter(|(b, _)| kc & b != 0).map(|(_, c)| *c).collect();
        let n = basic().into_iter().find(|(k, _)| *k == kc & 0xFF).map(|(_, n)| n).unwrap_or("*".into());
        return if m.is_empty() { n } else { format!("{m}+{n}") };
    }
    "*".into()
}
pub fn file_name(p: &str) -> &str {
    p.trim_end_matches(['\\', '/']).rsplit(['\\', '/']).next().unwrap_or(p)
}
