package io.github.xirzaterkin.bouncyballmerge;

import android.content.Context;
import android.os.VibrationEffect;
import android.os.Vibrator;

/** Vibration patterns. Each one is a list of times and a list of strengths from 1 to 255. */
class GameVibration {
    private static final int NO_REPEAT = -1;

    private final Vibrator vibrator;

    GameVibration(Context context) {
        vibrator = (Vibrator) context.getSystemService(Context.VIBRATOR_SERVICE);
    }

    /** One strong push, then a weaker one of half the length. Power 0 does nothing. */
    void merge(int ms, int power) {
        if (power > 0) {
            vibrate(new long[] {ms, ms / 2}, new int[] {power, Math.max(1, power / 2)});
        }
    }

    /** The charge gets stronger and stronger; the blast starts at full strength and fades. */
    void finale(boolean blast, int ms) {
        int part = ms / 5;
        if (blast) {
            vibrate(new long[] {part * 2, part, part, part}, new int[] {255, 170, 100, 50});
        } else {
            vibrate(new long[] {part, part, part, part, part}, new int[] {30, 70, 120, 180, 240});
        }
    }

    void stop() {
        vibrator.cancel();
    }

    private void vibrate(long[] times, int[] strengths) {
        // Marked as game vibration: otherwise Android 13 and newer weaken it like touch feedback.
        vibrator.vibrate(
                VibrationEffect.createWaveform(times, strengths, NO_REPEAT), GameAudio.ATTRIBUTES);
    }
}
