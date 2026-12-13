# surfacephp/text-to-speech

System speech synthesis. speak accepts a BCP 47 locale and speed and returns true when queued. A new utterance replaces the previous one. Audio stops when the activity stops. Requires an installed TTS engine.

Android 13+ · MIT. Install from a private Composer repository and rebuild the app.
Each call returns a `Surface\NativeRequest`; handle errors and cancellation.

```php
use Surface\TextToSpeech\TextToSpeech;
```

- `TextToSpeech::speak(string $text, string $language = '', float $rate = 1.0)`
- `TextToSpeech::stop()`
- `TextToSpeech::isSpeaking()`
