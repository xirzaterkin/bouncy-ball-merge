//! Russian.

use super::{Texts, Typeface};

pub const TEXTS: Texts = Texts {
    code: "ru",
    name: "Русский",
    typeface: Typeface::Rounded,

    score: "Счёт",
    best: "Рекорд",
    combo: "Комбо",

    paused: "Пауза",
    sound: "Звук",
    music: "Музыка",
    vibration: "Вибро",
    on: "вкл",
    off: "выкл",
    difficulties: ["Легко", "Обычно", "Сложно"],
    difficulty_hint: "Сложнее: шары быстрее, места сверху меньше",
    blast_hint: "Число, при котором будет большой взрыв",
    record_hint: "Результат идёт в зачёт: {difficulty}, взрыв {blast}",
    resume: "Продолжить",
    restart: "Начать заново",
    demo: "Посмотреть взрыв",
    skin: "Вид шаров",
    language: "Язык / Language",

    skins: ["Классика", "Планеты", "Фрукты", "Рожицы"],

    automatic: "Как в системе",
    back: "Назад",

    tap_to_return: "Нажмите, чтобы вернуться",

    game_over: "Игра окончена",
    piled_up: "Шары поднялись выше линии",
    pushed_out: "Шар вытолкнули за верхний край",
    new_best: "Новый рекорд!",
};
