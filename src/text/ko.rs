//! Korean.

use super::{Texts, Typeface};

pub const TEXTS: Texts = Texts {
    code: "ko",
    name: "한국어",
    typeface: Typeface::Korean,

    score: "점수",
    best: "최고 점수",
    combo: "콤보",

    paused: "일시정지",
    sound: "소리",
    music: "음악",
    vibration: "진동",
    on: "켬",
    off: "끔",
    difficulties: ["쉬움", "보통", "어려움"],
    difficulty_hint: "어려울수록 공이 더 빨리 떨어지고 자주 나와요",
    blast_hint: "대폭발이 일어나는 숫자",
    record_hint: "이번 기록: {difficulty}, 대폭발 {blast}",
    resume: "계속하기",
    restart: "다시 시작",
    demo: "대폭발 미리 보기",
    skin: "스킨",
    language: "언어 / Language",

    skins: ["기본", "행성", "과일", "표정"],

    automatic: "자동",
    back: "뒤로",

    tap_to_return: "아무 곳이나 누르면 돌아가요",

    game_over: "게임 오버",
    piled_up: "쌓인 공이 선을 넘었어요",
    pushed_out: "위쪽 공이 화면 밖으로 밀려났어요",
    new_best: "신기록!",
};
