//! Chinese.

use super::{Texts, Typeface};

pub const TEXTS: Texts = Texts {
    code: "zh",
    name: "中文",
    typeface: Typeface::Chinese,

    score: "分数",
    best: "最高分",
    combo: "连击",

    paused: "暂停",
    sound: "声音",
    music: "音乐",
    vibration: "震动",
    on: "开",
    off: "关",
    difficulties: ["简单", "普通", "困难"],
    difficulty_hint: "难度越高，球落得越快、来得越勤",
    blast_hint: "合成到多少就大爆炸",
    record_hint: "本局成绩记在“{difficulty}，大爆炸 {blast}”",
    resume: "继续",
    restart: "重新开始",
    demo: "看爆炸效果",
    skin: "皮肤",
    language: "语言 / Language",

    skins: ["经典", "星球", "水果", "小表情"],

    automatic: "跟随系统",
    back: "返回",

    tap_to_return: "点任意处返回",

    game_over: "游戏结束",
    piled_up: "下面的球堆过线了",
    pushed_out: "上方的球挤出屏幕了",
    new_best: "新纪录",
};
