package io.github.xirzaterkin.bouncyballmerge;

import android.content.Context;
import android.media.AudioAttributes;
import android.media.AudioManager;
import android.media.MediaPlayer;
import android.media.SoundPool;

/** Plays the sound effects and the background music. The files are in android/res/raw/. */
class GameAudio {
    static final AudioAttributes ATTRIBUTES = new AudioAttributes.Builder()
            .setUsage(AudioAttributes.USAGE_GAME)
            .setContentType(AudioAttributes.CONTENT_TYPE_SONIFICATION)
            .build();

    /** merge1 is for making a 2, merge11 for 2048 and above. */
    private static final int MERGE_SOUNDS = 11;

    // When too many sounds play at once, those with a low priority are dropped first.
    private static final int BUMP_PRIORITY = 0;
    private static final int MERGE_PRIORITY = 1;
    private static final int FINALE_PRIORITY = 2;

    private final Context context;

    private final SoundPool sounds = new SoundPool.Builder()
            .setMaxStreams(12)
            .setAudioAttributes(ATTRIBUTES)
            .build();
    private final int[] merges = new int[MERGE_SOUNDS];
    private final int ballLight;
    private final int ballHeavy;
    private final int wallLight;
    private final int wallHeavy;
    private final int charge;
    private final int blast;
    /** The charge or blast sound that is playing, so that it can be stopped. */
    private int finaleStream;

    private MediaPlayer music;
    private float musicVolume;
    private boolean inFront;
    /** Kept here because MediaPlayer.isPlaying() can be wrong after the music has looped. */
    private boolean musicPlaying;

    GameAudio(Context context) {
        this.context = context;
        ballLight = load("ball_light");
        ballHeavy = load("ball_heavy");
        wallLight = load("wall_light");
        wallHeavy = load("wall_heavy");
        for (int i = 0; i < MERGE_SOUNDS; i++) {
            merges[i] = load("merge" + (i + 1));
        }
        charge = load("charge");
        blast = load("blast");
    }

    private int load(String name) {
        return sounds.load(context, resource(name), 1);
    }

    private int resource(String name) {
        return context.getResources().getIdentifier(name, "raw", context.getPackageName());
    }

    /** Pitch and volume in percent. */
    void playMerge(int sound, int pitch, int volume) {
        if (volume > 0) {
            play(merges[sound], volume / 100f, MERGE_PRIORITY, pitch / 100f);
        }
    }

    /** Pitch in percent, volume in thousandths. */
    void playBump(boolean wall, boolean heavy, int pitch, int volume) {
        int sound = wall ? (heavy ? wallHeavy : wallLight) : (heavy ? ballHeavy : ballLight);
        // A slightly different pitch every time, so that many hits do not sound the same.
        float change = 0.96f + 0.08f * (float) Math.random();
        play(sound, volume / 1000f, BUMP_PRIORITY, pitch / 100f * change);
    }

    /** Pitch and volume in percent. */
    void playFinale(boolean isBlast, int pitch, int volume) {
        if (volume > 0) {
            stopFinale();
            finaleStream = play(isBlast ? blast : charge, volume / 100f, FINALE_PRIORITY, pitch / 100f);
        }
    }

    void stopFinale() {
        sounds.stop(finaleStream);
    }

    private int play(int sound, float volume, int priority, float pitch) {
        return sounds.play(sound, volume, volume, priority, 0, pitch);
    }

    // ---- Music. Only use these on the UI thread. ----

    /** In percent; 0 stops the music. */
    void setMusicVolume(int percent) {
        musicVolume = percent / 100f;
        updateMusic();
    }

    /** The music pauses while the app is in the background. */
    void setInFront(boolean inFront) {
        this.inFront = inFront;
        updateMusic();
    }

    private void updateMusic() {
        if (musicVolume > 0 && inFront) {
            if (music == null) {
                music = MediaPlayer.create(
                        context, resource("music"), ATTRIBUTES, AudioManager.AUDIO_SESSION_ID_GENERATE);
                if (music == null) {
                    return; // this phone cannot play it; the game works without music
                }
                music.setLooping(true);
            }
            music.setVolume(musicVolume, musicVolume);
            music.start();
            musicPlaying = true;
        } else if (musicPlaying) {
            music.pause();
            musicPlaying = false;
        }
    }
}
