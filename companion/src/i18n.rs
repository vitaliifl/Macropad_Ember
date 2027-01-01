//! Two languages. The Ukrainian text is the key, the table below has the English one.
//! A `#` starts a remark that only tells two equal Ukrainian words apart.
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
static UK: AtomicBool = AtomicBool::new(true);

pub fn ukrainian() -> bool { UK.load(Relaxed) }
/// "uk", "en", or anything else for the language of the system
pub fn choose(lang: &str) {
    UK.store(match lang { "uk" => true, "en" => false, _ => system() }, Relaxed);
}
#[cfg(windows)]
fn system() -> bool {
    let id = unsafe { windows::Win32::Globalization::GetUserDefaultUILanguage() };
    id & 0x3FF == 0x22
}
#[cfg(target_os = "macos")]
fn system() -> bool { crate::win::ukrainian() }
#[cfg(not(any(windows, target_os = "macos")))]
fn system() -> bool { true }
pub fn tr(s: &'static str) -> &'static str {
    if ukrainian() { return s.split('#').next().unwrap_or(s); }
    EN.iter().find(|(u, _)| *u == s).map_or(s, |(_, e)| e)
}
pub const EN: &[(&str, &str)] = &[
    // Effects
    ("Один колір", "Solid color"), ("Дихання", "Breathing"), ("Плавна зміна кольору", "Color cycle"), ("Веселка зліва направо", "Rainbow, left to right"), ("Веселка згори вниз", "Rainbow, top to bottom"),
    ("Веселкова стрілка", "Rainbow chevron"), ("Кола з центру", "Circles from the center"), ("Дзиґа", "Pinwheel"), ("Спіраль", "Spiral"), ("Дихання кольором", "Color breathing"), ("Маятник", "Pendulum"), ("Хвиля кольору", "Color wave"),
    ("Спалах натиснутої", "Flash the pressed key"), ("Перефарбовує натиснуту", "Recolor the pressed key"), ("Спалах довкола", "Flash around the key"), ("Кола від натискання", "Splash from the key"), ("Багато кіл", "Many splashes"), ("Однотонні кола", "One-color splashes"),
    // Tabs and layers
    ("Клавіші", "Keys"), ("Програми", "Programs"), ("Екран", "Screen"), ("Світло", "Light"), ("Інше", "More"), ("Шари", "Layers"), ("Медіа", "Media"), ("Налаштування", "Settings"), ("Слайсер", "Slicer"), ("Браузер", "Browser"), ("Шар 6", "Layer 6"), ("Шар 7", "Layer 7"),
    ("Назва на екрані", "Name on the screen"), ("Діє, поки утримуєте крутилку.", "Active while you hold the knob."),
    // Key names
    ("Круг", "Circle"), ("Трикутник", "Triangle"), ("Квадрат", "Square"), ("Ромб", "Diamond"), ("Хрест", "Cross"), ("Зірка", "Star"), ("Місяць", "Moon"), ("Пісочний годинник", "Hourglass"), ("Блискавка", "Bolt"),
    ("Клавіша", "Key"), ("Крутити ліворуч", "Turn left"), ("Крутити праворуч", "Turn right"), ("Натиснути крутилку", "Press the knob"), ("Натиснути", "Press"),
    ("1 клік", "1 press"), ("2 кліки", "2 presses"), ("3 кліки", "3 presses"), ("кліки", "presses"),
    ("Клавіша з кількома діями чекає чверть секунди, чи не клацнете ще раз. Інші спрацьовують миттєво.", "A key with several actions waits a quarter of a second for another press. Other keys act at once."),
    ("Підпис", "Label"), ("До 7 літер. Порожньо: підпише сам макропад.", "Up to 7 letters. Empty: the pad picks a label itself."),
    ("Утримання завжди відкриває налаштування на макропаді, тому сюди можна лише просту клавішу, без сполучень.", "Holding always opens the settings on the pad, so only a plain key fits here, not a shortcut."),
    ("Миша", "Mouse"), ("Дія на ПК", "Action on the PC"), ("Макропад", "Macropad"), ("Очистити", "Clear"),
    ("Натисніть потрібне сполучення…", "Press the shortcut…"), ("Записати з клавіатури", "Record from the keyboard"), ("Win тут не ловиться, позначте його нижче.", "Win can't be recorded, tick it below."),
    // Actions
    ("Запустити програму", "Start a program"), ("Відкрити теку, файл чи сайт", "Open a folder, file or site"), ("Вставити текст", "Type text"), ("Усі 24 дії вже зайняті", "All 24 actions are taken"),
    ("Виберіть, що має зробити комп'ютер.", "Choose what the computer should do."), ("Програма", "Program"), ("Вибрати файл…", "Choose a file…"), ("Параметри, якщо треба", "Arguments, if needed"),
    ("Тека, файл або адреса", "Folder, file or address"), ("D:\\Проєкти або https://…", "D:\\Projects or https://…"), ("~/Проєкти або https://…", "~/Projects or https://…"), ("Тека…", "Folder…"), ("Файл…", "File…"), ("Текст, який надрукує макропад", "Text for the pad to type"),
    ("Працює за будь-якої розкладки. Паролі сюди не пишіть: файл налаштувань не зашифрований.", "Works with any keyboard layout. Don't put passwords here: the settings file is not encrypted."),
    ("Щоб друкувати, дозвольте Macropad Ember у параметрах Mac: «Приватність і безпека», «Доступність».", "To type, allow Macropad Ember in System Settings: \"Privacy & Security\", \"Accessibility\"."),
    ("Дії виконуються, лише поки програма працює біля годинника.", "Actions work only while the program runs near the clock."),
    // Programs
    ("Перемикати шар, коли відкриваю програму", "Switch the layer when I open a program"), ("Для всіх інших програм:", "For all other programs:"), ("Додати з відкритих", "Add an open one"), ("Відкрийте потрібну програму й спробуйте ще раз.", "Open the program you need and try again."),
    ("Додати за назвою", "Add by name"), ("шар", "layer"), ("своє світло", "own light"), ("Прибрати", "Remove"),
    // Light
    ("Ефект", "Effect"), ("Колір", "Color"), ("Насиченість", "Saturation"), ("Яскравість", "Brightness"), ("Швидкість", "Speed"), ("Звичайне світло", "Usual light"),
    ("Зміни видно на макропаді одразу. Щоб лишилися назавжди, збережіть.", "The pad shows changes at once. Save them to keep them."), ("Зберегти в макропаді", "Save to the pad"), ("Світло збережено", "Light saved"), ("Скасувати", "Cancel"),
    ("Своє світло для окремої програми: вкладка «Програми», позначка «своє світло».", "Own light for one program: tab \"Programs\", tick \"own light\"."),
    ("Насичені кольори яскравіші за білий: струм USB обмежений, і прошивка за цим стежить.", "Saturated colors are brighter than white: USB current is limited, and the firmware keeps to the limit."),
    ("Коли макропад ніхто не чіпає", "When nobody touches the pad"), ("Пригасити через", "Dim after"), ("Пригасити до", "Dim to"), ("Вимкнути через", "Turn off after"),
    ("Будь-який дотик одразу повертає повне світло.", "Any touch brings the full light back at once."),
    // Screen
    ("Що показувати", "What to show"), ("Гучність у відсотках", "Volume in percent"), ("Назва треку, що грає", "Name of the playing track"),
    ("Завжди оглядається", "Always looks around"), ("Дрімає, але не гасне", "Naps, never goes dark"), ("Дрімає й гасне", "Naps, then goes dark"), ("Завжди підписи клавіш", "Always key labels"),
    ("Почне оглядатися через", "Looks around after"), ("Засне через", "Falls asleep after"), ("Екран згасне через", "Screen goes dark after"),
    ("ніколи", "never"), ("с#", "s"), ("хв#", "min"), ("год#", "h"),
    ("Якщо екран не гасне, обличчя за 5 хвилин тьмянішає й повільно блукає, щоб екран не вигорав.", "If the screen never goes dark, the face dims and slowly wanders after 5 minutes, so the screen doesn't burn in."),
    ("Підписи, що світять постійно, з часом вигорають на такому екрані. Краще лишіть хоч якийсь сон.", "Labels that are always lit burn into this kind of screen over time. Better leave some kind of sleep on."),
    ("Для цього потрібна прошивка v6 або новіша: вкладка «Інше».", "This needs firmware v6 or newer: tab \"More\"."),
    // More
    ("Мова", "Language"), ("Як у системі", "Same as the system"), ("Макропад перемикається разом із програмою.", "The pad switches together with the program."),
    ("Встановлено в систему, файл із завантажень більше не потрібен.", "Installed. The downloaded file is not needed any more."), ("Встановити на цей комп'ютер", "Install on this computer"), ("Не встановлено", "Not installed"),
    ("Покладе програму у вашу теку, додасть у меню «Пуск» і запускатиме разом із Windows. Права адміністратора не потрібні.", "Puts the program into your user folder, adds it to the Start menu and starts it with Windows. No administrator rights needed."),
    ("Запускати разом із системою", "Start with the system"), ("Система не дозволила", "The system didn't allow it"), ("Скопіює програму в теку «Програми» й запускатиме разом із системою.", "Copies the program to Applications and starts it with the system."),
    ("Клавіші для#sys", "Keys for"), ("Автоматично", "Automatic"), ("Зараз: Windows.", "Now: Windows."), ("Зараз: macOS. Ctrl стає Cmd, сполучення звичні для Mac.", "Now: macOS. Ctrl becomes Cmd, with the usual Mac shortcuts."),
    ("Копія розкладки зберігається на комп'ютері, щоб повернути її після оновлення прошивки.", "A copy of your keys stays on the computer, to put them back after a firmware update."),
    ("Повернути мою розкладку", "Put my keys back"), ("Скинути до заводської", "Reset to factory keys"), ("Розкладку записано", "Keys written"), ("Не записано", "Not written"),
    // Updates
    ("Оновлення", "Updates"), ("Перевіряти оновлення раз на день", "Check for updates once a day"), ("Програма питає GitHub, чи є новіша версія, і нічого про вас не надсилає.", "The program asks GitHub for a newer version and sends nothing about you."),
    ("Перевірити зараз", "Check now"), ("Перевіряю…", "Checking…"), ("Усе найновіше", "Everything is up to date"), ("Програма#v", "Program"), ("Прошивка макропада", "Pad firmware"), ("Оновити програму до", "Update the program to"), ("Оновити макропад до", "Update the pad to"),
    ("Є новіша версія", "There is a newer version"), ("Показати", "Show"), ("Завантажую…", "Downloading…"), ("Прошити з файлу…", "Flash from a file…"), ("Сторінка проєкту", "Project page"), ("стара#fw", "old"),
    ("Макропад перезапускається для оновлення…", "The pad restarts for the update…"), ("Від'єднайте USB, затисніть першу клавішу (круг) і під'єднайте знову.", "Unplug USB, hold the first key (circle) and plug it in again."),
    ("Записую прошивку. Не від'єднуйте макропад.", "Writing the firmware. Don't unplug the pad."), ("Чекаю на макропад…", "Waiting for the pad…"), ("Повертаю ваші клавіші та світло…", "Putting your keys and light back…"),
    ("Макропад оновлено", "The pad is updated"), ("Не оновлено", "Not updated"),
    ("диск RPI-RP2 не з'явився", "the RPI-RP2 drive didn't appear"), ("макропад не повернувся після запису, від'єднайте й під'єднайте його", "the pad didn't come back after writing, unplug it and plug it in"),
    ("під'єднано кілька дисків RPI-RP2, лишіть один", "several RPI-RP2 drives are connected, leave one"), ("це не прошивка для Raspberry Pi Pico", "this is not a firmware for Raspberry Pi Pico"),
    ("немає зв'язку з GitHub", "can't reach GitHub"), ("підпис оновлення не збігається, його не встановлено", "the signature of the update is wrong, so it wasn't installed"), ("завантажений файл пошкоджено", "the downloaded file is damaged"),
    // Messages
    ("Не вдалося зберегти налаштування", "Couldn't save the settings"), ("Макропад знайдено, але", "Pad found, but"), ("у ньому стара прошивка: залийте новішу", "its firmware is old: flash a newer one"), ("програма застаріла: візьміть новішу", "this program is too old: get a newer one"),
    ("макропад не під'єднано", "the pad is not connected"), ("макропад не відповідає", "the pad doesn't answer"), ("стара прошивка: залийте новішу", "old firmware: flash a newer one"),
    ("Макропад на зв'язку", "Pad connected"), ("Макропад не знайдено", "Pad not found"),
    ("Макропад щойно прошито, і клавіші в ньому заводські. Повернути ваші?", "The pad was just flashed and has factory keys. Put yours back?"), ("Повернути", "Put back"), ("Лишити заводські", "Keep factory keys"),
    ("немає теки користувача", "no user folder"), ("немає теки", "no folder"), ("закрийте стару програму: значок біля годинника, «Вийти»", "close the old program: icon near the clock, \"Quit\""),
    ("Сам перемикає шари", "Switch layers by itself"), ("Вийти", "Quit"),
    // Keycodes: long names
    ("Пауза / грати", "Play / pause"), ("Попередній трек", "Previous track"), ("Наступний трек", "Next track"), ("Стоп", "Stop"), ("Вимкнути звук", "Mute"), ("Гучніше", "Volume up"), ("Тихіше", "Volume down"),
    ("Екран яскравіше", "Display brighter"), ("Екран темніше", "Display darker"), ("Калькулятор", "Calculator"), ("Провідник", "File Explorer"), ("Пошта", "Mail"), ("Домашня сторінка", "Home page"),
    ("Коліщатко вгору", "Wheel up"), ("Коліщатко вниз", "Wheel down"), ("Коліщатко вліво", "Wheel left"), ("Коліщатко вправо", "Wheel right"), ("Ліва кнопка", "Left button"), ("Права кнопка", "Right button"), ("Середня кнопка", "Middle button"), ("Кнопка «назад»", "Back button"), ("Кнопка «вперед»", "Forward button"),
    ("Шар «Медіа»", "Layer \"Media\""), ("Шар «Fusion 360»", "Layer \"Fusion 360\""), ("Шар «F13-F21»", "Layer \"F13-F21\""), ("Шар «Слайсер»", "Layer \"Slicer\""), ("Шар «Браузер»", "Layer \"Browser\""),
    ("Світло ввімк. / вимк.", "Light on / off"), ("Наступний ефект", "Next effect"), ("Попередній ефект", "Previous effect"), ("Світло яскравіше", "Light brighter"), ("Світло темніше", "Light darker"), ("Ефект швидше", "Effect faster"), ("Ефект повільніше", "Effect slower"),
    ("Крутилка: яскравість", "Knob: brightness"), ("Крутилка: режим", "Knob: effect"), ("Крутилка: колір", "Knob: color"), ("Крутилка: швидкість", "Knob: speed"), ("Крутилка: насиченість", "Knob: saturation"), ("Збільшити вибране", "Increase the selected"), ("Зменшити вибране", "Decrease the selected"),
    ("Пробіл", "Space"), ("Вліво", "Left"), ("Вправо", "Right"), ("Вгору", "Up"), ("Вниз", "Down"), ("Меню", "Menu"),
    ("нічого", "nothing"), ("дія не налаштована", "action not set"), ("Запустити", "Start"), ("Відкрити", "Open"), ("Текст", "Text"), ("(утримати: налаштування)", "(hold: settings)"), ("код", "code"),
    ("Показати робочий стіл", "Show the desktop"), ("Заблокувати екран", "Lock the screen"), ("Пошук Spotlight", "Spotlight search"), ("Пошук у Finder", "Finder search"), ("Знімок ділянки екрана", "Capture an area of the screen"), ("Повторити скасоване", "Redo"), ("Сторінка назад", "Page back"), ("Сторінка вперед", "Page forward"),
    // Keycodes: labels on the pad, same words as in the firmware
    ("Пауза", "Play"), ("Назад", "Prev"), ("Назад#back", "Back"), ("Далі", "Next"), ("Тиша", "Mute"), ("Гучн+", "Vol+"), ("Гучн-", "Vol-"), ("Екран+", "Disp+"), ("Екран-", "Disp-"), ("Кальк", "Calc"), ("Провідн", "Files"), ("Дім", "Home"),
    ("ЛКМ", "LMB"), ("ПКМ", "RMB"), ("СКМ", "MMB"), ("Миша<", "Mouse<"), ("Миша>", "Mouse>"), ("F-кл", "F-keys"), ("Режим+", "Effect+"), ("Режим-", "Effect-"), ("Яскр+", "Bri+"), ("Яскр-", "Bri-"), ("Швид+", "Speed+"), ("Швид-", "Speed-"),
    ("Яскр", "Bright"), ("Режим", "Effect"), ("Швидк", "Speed"), ("Насич", "Satur"),
    ("Коло", "Circle"), ("Лінія", "Line"), ("Прямок", "Rect"), ("Розмір", "Dim"), ("Обріз", "Trim"), ("Видавл", "Extrude"), ("Скругл", "Fillet"), ("Тягни", "Pull"),
    ("Імпорт", "Import"), ("Розклад", "Arrange"), ("Нарізка", "Slice"), ("Рух", "Move"), ("Поворот", "Rotate"), ("Масштаб", "Scale"), ("Вигляд", "View"), ("G-код", "G-code"),
    ("Копія", "Copy"), ("Вставка", "Paste"), ("Виріз", "Cut"), ("Відміна", "Undo"), ("Повтор", "Redo"), ("Зберег", "Save"), ("Все", "All"), ("Замок", "Lock"), ("Стіл", "Desktop"), ("Буфер", "Clipbrd"), ("Теки", "Files"), ("Знімок", "Snip"),
    ("Вперед", "Forward"), ("Онови", "Reload"), ("Нова", "New tab"), ("Закрий", "Close"), ("Поверни", "Reopen"), ("Вкл <", "Tab <"), ("Вкл >", "Tab >"), ("Адреса", "Address"), ("Пошук", "Find"), ("Пошук#mac", "Search"), ("Дія", "Action"),
];
