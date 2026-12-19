mod abi;

use serde_json::{json, Value};
use std::{
    sync::{
        mpsc::{self, Receiver, TryRecvError},
        Mutex,
    },
    time::Instant,
};
type Reply = Result<Value, String>;
struct Job {
    id: String,
    start: Instant,
    rx: Receiver<Reply>,
}
static JOB: Mutex<Option<Job>> = Mutex::new(None);
fn dispatch(op: &str, p: &Value) -> Reply {
    let mut slot = JOB.lock().map_err(|_| "worker unavailable")?;
    if op == "poll" {
        let job = slot
            .as_ref()
            .filter(|j| p["request"] == j.id)
            .ok_or("unknown request")?;
        let result = match job.rx.try_recv() {
            Ok(v) => v.map(|v| json!({"done":true,"value":v})),
            Err(TryRecvError::Empty) if job.start.elapsed().as_secs() < 600 => {
                return Ok(json!({"done":false}))
            }
            _ => Err("worker interrupted or timed out".into()),
        };
        *slot = None;
        return result;
    }
    if slot
        .as_ref()
        .is_some_and(|j| j.start.elapsed().as_secs() < 600)
    {
        return Err("busy".into());
    }
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    let id = NEXT
        .fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        .to_string();
    let (tx, rx) = mpsc::channel();
    let op = op.to_owned();
    let p = p.clone();
    std::thread::Builder::new()
        .spawn(move || {
            let _ = tx.send(perform(&op, &p).map_err(|e| e.to_string()));
        })
        .map_err(|_| "cannot spawn worker")?;
    *slot = Some(Job {
        id: id.clone(),
        rx,
        start: Instant::now(),
    });
    Ok(json!({"request":id}))
}
type Outcome<T = Value> = Result<T, Box<dyn std::error::Error>>;

use std::io::Write;
use std::process::{Child, Command, Stdio};
static CURRENT: Mutex<Option<Child>> = Mutex::new(None);
fn perform(op: &str, p: &Value) -> Outcome {
    let mut slot = CURRENT.lock().map_err(|_| "speech unavailable")?;
    if let Some(child) = slot.as_mut() {
        if let Some(status) = child.try_wait()? {
            *slot = None;
            if op == "isSpeaking" && !status.success() {
                return Err("speech engine failed".into());
            }
        }
    }
    if op == "isSpeaking" {
        return Ok(json!(slot.is_some()));
    }
    if op != "speak" && op != "stop" {
        return Err("invalid operation".into());
    }
    if let Some(mut child) = slot.take() {
        let _ = child.kill();
        let _ = child.wait();
    }
    if op == "stop" {
        return Ok(json!(true));
    }
    let text = p["text"]
        .as_str()
        .filter(|s| !s.trim().is_empty() && s.len() <= 16384 && !s.contains('\0'))
        .ok_or("invalid text")?;
    let lang = p["language"]
        .as_str()
        .filter(|s| s.len() < 48 && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'))
        .ok_or("invalid language")?;
    let rate = p["rate"]
        .as_f64()
        .filter(|n| (0.1..=4.).contains(n))
        .ok_or("invalid rate")?;
    let speed = (rate * 175.).round().to_string();
    #[cfg(target_os = "linux")]
    let mut cmd = {
        let mut c = Command::new("espeak-ng");
        c.args(["--stdin", "-s", &speed]);
        if !lang.is_empty() {
            c.args(["-v", lang]);
        }
        c
    };
    #[cfg(target_os = "macos")]
    let mut cmd = {
        let mut c = Command::new("/usr/bin/say");
        c.args(["-r", &speed, "-f", "-"]);
        if !lang.is_empty() {
            let voices = Command::new("/usr/bin/say").args(["-v", "?"]).output()?;
            let voices = String::from_utf8(voices.stdout)?;
            let voice = voices
                .lines()
                .find_map(|line| {
                    let s = line.split('#').next()?.trim();
                    let (name, locale) = s.rsplit_once(char::is_whitespace)?;
                    locale
                        .replace('_', "-")
                        .to_lowercase()
                        .starts_with(&lang.to_lowercase())
                        .then(|| name.trim())
                })
                .ok_or("voice unavailable")?;
            c.args(["-v", voice]);
        }
        c
    };
    #[cfg(windows)]
    let mut cmd = {
        let _ = speed;
        let mut c = Command::new("powershell.exe");
        c.env("SURFACE_TTS_LANG", lang).env(
            "SURFACE_TTS_RATE",
            (rate.log2() * 5.).round().clamp(-10., 10.).to_string(),
        );
        c.args(["-NoProfile","-NonInteractive","-Command",r#"$ErrorActionPreference='Stop';Add-Type -AssemblyName System.Speech;$s=New-Object System.Speech.Synthesis.SpeechSynthesizer;$s.Rate=[int]$env:SURFACE_TTS_RATE;if($env:SURFACE_TTS_LANG){$v=$s.GetInstalledVoices()|Where-Object {$_.Enabled -and $_.VoiceInfo.Culture.Name.StartsWith($env:SURFACE_TTS_LANG,[StringComparison]::OrdinalIgnoreCase)}|Select-Object -First 1;if(!$v){exit 2};$s.SelectVoice($v.VoiceInfo.Name)};[Console]::InputEncoding=[Text.Encoding]::UTF8;$s.Speak([Console]::In.ReadToEnd())"#]);
        c
    };
    let mut child = cmd.stdin(Stdio::piped()).stdout(Stdio::null()).spawn()?;
    let mut stdin = child.stdin.take().ok_or("no speech input")?;
    let data = text.to_owned();
    std::thread::spawn(move || {
        let _ = stdin.write_all(data.as_bytes());
    });
    *slot = Some(child);
    Ok(json!(true))
}
#[test]
fn idle() {
    assert_eq!(perform("isSpeaking", &json!({})).unwrap(), false);
    assert!(perform("speak", &json!({"text":""})).is_err());
}
