//! The only place where Rust calls Java. Each function calls the method with the same
//! name in MainActivity.java; names and number of arguments must match on both sides.
//! On a computer these functions do nothing.

/// Calls a void Java method that takes only `int`s. `$signature` is Java's short form:
/// one `I` for each argument, then `V` for void.
macro_rules! call_java {
    ($name:literal, $signature:literal $(, $arg:expr)*) => {{
        #[cfg(target_os = "android")]
        // Safe as long as the name and signature match the Java method.
        unsafe {
            use macroquad::miniquad::native::android::{attach_jni_env, ndk_utils, ACTIVITY};
            let env = attach_jni_env();
            ndk_utils::call_void_method!(env, ACTIVITY, $name, $signature $(, $arg)*);
        }
        #[cfg(not(target_os = "android"))]
        let _ = ($($arg,)*);
    }};
}

/// Sound and vibration of a merge. `sound` picks one of the merge sounds, `pitch` and
/// `volume` are percentages. A volume or power of 0 turns that part off.
pub fn merge(sound: i32, pitch: i32, volume: i32, shake_ms: i32, shake_power: i32) {
    call_java!("merge", "(IIIII)V", sound, pitch, volume, shake_ms, shake_power);
}

/// Sound of a hit. `pitch` is a percentage, `volume` is in thousandths.
pub fn bump(wall: bool, heavy: bool, pitch: i32, volume: i32) {
    call_java!("bump", "(IIII)V", wall as i32, heavy as i32, pitch, volume);
}

/// Sound and vibration of the big blast: `blast` is false when it charges up, true when it goes off.
pub fn finale(blast: bool, pitch: i32, volume: i32, shake_ms: i32, vibrate: bool) {
    call_java!("finale", "(IIIII)V", blast as i32, pitch, volume, shake_ms, vibrate as i32);
}

/// Stops the sound and vibration of the big blast.
pub fn hush() {
    call_java!("hush", "()V");
}

/// Background music volume in percent. 0 stops the music.
pub fn music(volume: i32) {
    call_java!("music", "(I)V", volume);
}
