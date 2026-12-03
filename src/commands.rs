#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    Stop,
    Ctime,
    Stats,
    WindowOpen,
    WindowHide,
    WindowClose,
    Screen,
    ToggleSound,
    MusicToggle,
    MusicNext,
    MusicPrev,
    MusicInfo,
    Remind,
    OpenBrowser,
    Dictation,
}

pub static CMDS: &[(Command, &[&str])] = &[
    (Command::Stop, &[
        "stop", "stop speaking", "shut up", "silence",
        "стоп", "замовкни", "тихо", "зупинись",
    ]),
    (Command::Ctime, &[
        "what time is it", "what is the time", "tell me the time",
        "котра година", "скільки часу", "який зараз час",
    ]),
    (Command::Stats, &[
        "statistics", "stats", "sysinfo", "system information",
        "статистика", "системна інформація",
    ]),
    (Command::WindowClose, &[
        "close window", "close",
        "закрий вікно", "закрий",
    ]),
    (Command::WindowHide, &[
        "hide window", "minimize window", "hide", "minimize",
        "сховай вікно", "згорни вікно", "сховай", "згорни",
    ]),
    (Command::WindowOpen, &[
        "open window", "show window", "open", "show",
        "відкрий вікно", "покажи вікно",
    ]),
    (Command::Screen, &[
        "screen analysis", "what's on the screen", "check the screen",
        "аналіз екрана", "що на екрані", "перевір екран",
    ]),
    (Command::ToggleSound, &[
        "turn off the system sound", "turn on the system sound", "toggle system sound", 
            "toggle sound", "turn the sound on", "turn the sound off",
            "вимкни звук", "увімкни звук", "перемкни звук",
    ]),
    (Command::MusicToggle, &[
        "turn off the music", "turn on the music", "toggle music",
        "вимкни музику", "увімкни музику", "пауза", "грай",
    ]),
    (Command::MusicNext, &[
        "next song", "next track",
        "наступна пісня", "наступний трек",
    ]),
    (Command::MusicPrev, &[
        "previous song", "previous track", "prev song", "prev track",
        "попередня пісня", "попередній трек",
    ]),
    (Command::MusicInfo, &[
        "what is the song", "what's playing", "song name", "track name",
        "що грає", "яка пісня", "назва пісні",
    ]),
    (Command::Dictation, &[
        "type", "write", "input",
        "напиши", "набери", "введи",
    ]),
    (Command::Remind, &[
        "remind me", "reminder", "set a timer", "set a reminder",
        "нагадай мені", "нагадай", "постав таймер", "постав нагадування",
    ]),
    (Command::OpenBrowser, &[
        "open browser", "show browser", "browser",
        "відкрий браузер", "браузер",
    ]),
];