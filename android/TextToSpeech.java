package dev.surfacephp.plugins.text_to_speech;

import android.app.Activity;
import dev.surfacephp.app.SurfacePlugin;
import java.util.function.Consumer;
import org.json.JSONException;
import org.json.JSONObject;
import android.speech.tts.TextToSpeech.OnInitListener;
import android.os.Handler;
import java.util.Locale;

public final class TextToSpeech implements SurfacePlugin {
    private static void reply(Consumer<JSONObject> done, Object value, String error) {
        try {
            JSONObject response = new JSONObject().put("ok", error == null);
            if (error != null) response.put("error", error);
            else response.put("value", value == null ? JSONObject.NULL : value);
            done.accept(response);
        } catch (JSONException invalid) {
            throw new IllegalStateException(invalid);
        }
    }

    @Override
    public void call(Activity a, String op, JSONObject p, Consumer<JSONObject> done) {
        try {
            if ("stop".equals(op)) {
                onHostStopped();
                reply(done, true, null);
            } else if ("isSpeaking".equals(op)) {
                reply(done, engine != null && engine.isSpeaking(), null);
            } else if ("speak".equals(op)) {
                String text = p.getString("text"), lang = p.optString("language");
                float rate = (float) p.getDouble("rate");
                if (text.trim().isEmpty() || text.length() > android.speech.tts.TextToSpeech.getMaxSpeechInputLength()
                        || !(rate >= 0.1f && rate <= 4f)) throw new IllegalArgumentException("Invalid text or rate");
                onHostStopped();
                int current = generation;
                Handler ui = new Handler(a.getMainLooper());
                OnInitListener init = status -> ui.post(() -> {
                    if (current != generation || pending == null) return;
                    pending = null;
                    try {
                        if (status != 0) throw new IllegalStateException("TTS engine unavailable");
                        if (!lang.isEmpty() && engine.setLanguage(Locale.forLanguageTag(lang)) < 0)
                            throw new IllegalArgumentException("Language unavailable");
                        if (engine.setSpeechRate(rate) != 0 || engine.speak(text, 0, null, "surface") != 0)
                            throw new IllegalStateException("Speech failed");
                        reply(done, true, null);
                    } catch (RuntimeException e) {
                        onHostStopped();
                        reply(done, null, e.toString());
                    }
                });
                engine = new android.speech.tts.TextToSpeech(a.getApplicationContext(), init);
                pending = done;
                ui.postDelayed(() -> {
                    if (generation == current && pending != null) onHostStopped();
                }, 15000);
            } else throw new IllegalArgumentException("Unknown operation");
        } catch (Exception error) {
            reply(done, null, error.toString());
        }
    }
    private android.speech.tts.TextToSpeech engine;
    private int generation;
    private Consumer<JSONObject> pending;

    @Override
    public void onHostStopped() {
        generation++;
        if (pending != null) reply(pending, null, "Speech initialization interrupted");
        pending = null;
        if (engine != null) {
            engine.stop();
            engine.shutdown();
            engine = null;
        }
    }
}
