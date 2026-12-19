<p align="center">
  <a href="https://github.com/SurfacePHP/surface"><img src="docs/banner.svg" alt="SurfacePHP Text to Speech" width="100%"></a>
</p>

<p align="center"><strong>Read text aloud with the device’s installed voices.</strong></p>

<p align="center">
  <a href="https://packagist.org/packages/surfacephp/text-to-speech"><img alt="Packagist downloads" src="https://img.shields.io/packagist/dt/surfacephp/text-to-speech?style=flat-square&amp;logo=packagist"></a>
</p>

<p align="center">
  <a href="#installation">Installation</a> ·
  <a href="#usage">Usage</a> ·
  <a href="src/TextToSpeech.php">PHP API</a> ·
  <a href="https://github.com/SurfacePHP/surface/blob/main/docs/plugins.md">Plugin guide</a> ·
  <a href="LICENSE">MIT</a> ·
  <a href="#sponsors">Sponsors</a>
</p>

## Installation

```sh
composer require surfacephp/text-to-speech
```

Rebuild your Android app (API 33+).

The iOS development backend uses AVSpeechSynthesizer. Voice availability
depends on installed languages; rates are clamped to the system range.

## Usage

Queue an English announcement at the default speed:

```php
use Surface\TextToSpeech\TextToSpeech;

$speech = TextToSpeech::speak('Your order is ready.', language: 'en-US');
```

<details>
<summary>API notes and limitations</summary>

System speech synthesis. speak accepts a BCP 47 locale and speed and returns true when queued. A new utterance replaces the previous one. Audio stops when the activity stops. Requires an installed TTS engine.

- `TextToSpeech::speak(string $text, string $language = '', float $rate = 1.0)`
- `TextToSpeech::stop()`
- `TextToSpeech::isSpeaking()`

</details>

## Sponsors

**Fully funded by [Layeron](https://layeron.dev).** · [Open Collective](https://opencollective.com/surfacephp) · [Become a sponsor](https://github.com/SurfacePHP/surface#sponsors)


## Desktop support

Linux uses espeak-ng; macOS uses say; Windows uses System.Speech via Windows PowerShell. speak acknowledges launch. isSpeaking reports active playback or engine failure. stop interrupts the current utterance. Install the requested voice first.
