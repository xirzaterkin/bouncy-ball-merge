//! Japanese.

use super::{Texts, Typeface};

pub const TEXTS: Texts = Texts {
    code: "ja",
    name: "日本語",
    typeface: Typeface::Rounded,

    score: "スコア",
    best: "ハイスコア",
    combo: "コンボ",

    paused: "一時停止",
    sound: "効果音",
    music: "音楽",
    vibration: "振動",
    on: "オン",
    off: "オフ",
    difficulties: ["かんたん", "ふつう", "むずかしい"],
    difficulty_hint: "難しいほど球が速く、上の余裕が減ります",
    blast_hint: "大爆発を起こす数字",
    record_hint: "今回の記録先：{difficulty}・大爆発 {blast}",
    resume: "つづける",
    restart: "最初から",
    demo: "大爆発を見る",
    skin: "スキン",
    language: "言語 / Language",

    skins: ["クラシック", "惑星", "フルーツ", "表情"],

    automatic: "自動",
    back: "もどる",

    tap_to_return: "タップしてもどる",

    game_over: "ゲームオーバー",
    piled_up: "ボールが線を越えました",
    pushed_out: "上のボールが押し出されました",
    new_best: "新記録！",
};
