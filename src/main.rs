use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::env;
use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::Path;
use walkdir::WalkDir;

const SYSTEM_PROMPT: &str = "You are an expert Luau programmer. Write, debug, fix and refactor clean, idiomatic Luau. Use the task library instead of deprecated globals and pcall for fallible external calls.";

#[derive(Serialize)]
struct Message {
    role: &'static str,
    content: String,
}

#[derive(Serialize)]
struct TrainingSample {
    messages: Vec<Message>,
}

#[derive(Serialize, Deserialize, Default)]
struct BuildStats {
    total_scanned: usize,
    valid_luau: usize,
    training_samples: usize,
    skipped_invalid: usize,
    skipped_filtered: usize,
    skipped_duplicate: usize,
}

fn is_probably_obfuscated(code: &str) -> bool {
    let lines = code.lines().count();
    lines == 0 || code.len() / lines > 200
}

fn is_ignored_path(path: &Path) -> bool {
    let s = path.to_string_lossy().to_lowercase();
    [
        "/.git/",
        "/node_modules/",
        ".spec.",
        "spec.lua",
        ".test.",
        "wally",
        "packages/",
    ]
    .iter()
    .any(|p| s.contains(p))
}

fn module_name(path: &Path) -> String {
    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("module");
    let name = if stem == "init" {
        path.parent()
            .and_then(|p| p.file_name())
            .and_then(|s| s.to_str())
            .unwrap_or("module")
    } else {
        stem
    };
    name.replace(['_', '-'], " ")
}

fn make_sample(user: String, assistant: &str) -> TrainingSample {
    let message = |role, content| Message { role, content };
    TrainingSample {
        messages: vec![
            message("system", SYSTEM_PROMPT.to_string()),
            message("user", user),
            message("assistant", assistant.to_string()),
        ],
    }
}

fn has_call(code: &str, call: &str) -> bool {
    code.match_indices(call).any(|(i, _)| {
        !code[..i]
            .chars()
            .next_back()
            .is_some_and(|c| c.is_alphanumeric() || "_.:".contains(c))
    })
}

fn inject_legacy_patterns(code: &str) -> Option<String> {
    let mut mutated = code.to_string();
    for (modern, legacy) in [
        ("task.wait(", "wait("),
        ("task.spawn(", "spawn("),
        ("task.delay(", "delay("),
    ] {
        mutated = mutated.replace(modern, legacy);
    }
    (mutated != code).then_some(mutated)
}

/// Removes the last line that is exactly `end`, so `end` inside words or strings is never touched.
fn inject_syntax_bug(code: &str) -> Option<String> {
    let mut lines: Vec<&str> = code.lines().collect();
    let pos = lines.iter().rposition(|l| l.trim() == "end")?;
    lines.remove(pos);
    let broken = lines.join("\n");
    full_moon::parse(&broken).is_err().then_some(broken)
}

fn build_dataset() -> Result<(), Box<dyn std::error::Error>> {
    let mut source_dirs: Vec<String> = env::args().skip(2).collect();
    if source_dirs.is_empty() {
        source_dirs.push("data/raw".to_string());
    }

    let out_dir = Path::new("data/processed");
    fs::create_dir_all(out_dir)?;
    let mut writer = BufWriter::new(File::create(out_dir.join("train.jsonl"))?);
    let mut seen = HashSet::new();
    let mut stats = BuildStats::default();

    for dir in &source_dirs {
        for entry in WalkDir::new(dir)
            .sort_by_file_name()
            .into_iter()
            .filter_map(Result::ok)
        {
            let path = entry.path();
            let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
            if !path.is_file() || is_ignored_path(path) || (ext != "luau" && ext != "lua") {
                continue;
            }

            stats.total_scanned += 1;
            let Ok(raw) = fs::read_to_string(path) else {
                stats.skipped_filtered += 1;
                continue;
            };
            let code = raw.replace("\r\n", "\n").trim().to_string();

            // 6000 bytes keeps prompt + broken code + answer within the training context.
            if code.len() < 80
                || code.len() > 6000
                || is_probably_obfuscated(&code)
                || ["wait(", "spawn(", "delay("]
                    .iter()
                    .any(|c| has_call(&code, c))
            {
                stats.skipped_filtered += 1;
                continue;
            }
            if !seen.insert(code.split_whitespace().collect::<String>()) {
                stats.skipped_duplicate += 1;
                continue;
            }
            if full_moon::parse(&code).is_err() {
                stats.skipped_invalid += 1;
                continue;
            }

            let name = module_name(path);
            let strict = if code.starts_with("--!strict") {
                "--!strict "
            } else {
                ""
            };
            let mut samples = vec![make_sample(
                format!("Write a {strict}Luau module named \"{name}\"."),
                &code,
            )];
            if let Some(legacy) = inject_legacy_patterns(&code) {
                samples.push(make_sample(
                    format!("Replace the deprecated scheduler calls in this Luau code:\n\n{legacy}"),
                    &code,
                ));
            }
            if let Some(broken) = inject_syntax_bug(&code) {
                samples.push(make_sample(
                    format!("Debug and fix the syntax error in this Luau code:\n\n{broken}"),
                    &code,
                ));
            }

            for sample in &samples {
                writeln!(writer, "{}", serde_json::to_string(sample)?)?;
            }
            stats.training_samples += samples.len();
            stats.valid_luau += 1;
        }
    }

    writer.flush()?;
    let json = serde_json::to_string_pretty(&stats)?;
    println!("Dataset built: {json}");
    fs::write(out_dir.join("stats.json"), json)?;
    Ok(())
}

fn env_value(name: &str) -> Option<String> {
    env::var(name)
        .ok()
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

fn notify_telegram() -> Result<(), Box<dyn std::error::Error>> {
    let (Some(token), Some(chat_id)) = (
        env_value("TELEGRAM_BOT_TOKEN"),
        env_value("TELEGRAM_CHAT_ID"),
    ) else {
        println!("Telegram secrets not set, skipping notification.");
        return Ok(());
    };

    let stats: BuildStats =
        serde_json::from_str(&fs::read_to_string("data/processed/stats.json")?)?;
    let repo = env_value("GITHUB_REPOSITORY")
        .unwrap_or_else(|| "the-devnotes/luau-ai-trainer".to_string());
    let text = format!(
        "Luau AI Dataset Siap!\n\nFile valid: {}\nSampel: {}\n\nLanjut di Colab:\nhttps://colab.research.google.com/github/{repo}/blob/main/notebooks/train_luau_colab.ipynb",
        stats.valid_luau, stats.training_samples
    );

    // The error is not printed in full because the request URL contains the bot token.
    ureq::post(&format!("https://api.telegram.org/bot{token}/sendMessage"))
        .send_json(serde_json::json!({ "chat_id": chat_id, "text": text }))
        .map_err(|e| match e {
            ureq::Error::Status(code, _) => format!("Telegram API HTTP {code}"),
            ureq::Error::Transport(_) => "Telegram network error".to_string(),
        })?;
    println!("Telegram notification sent.");
    Ok(())
}

fn main() {
    let cmd = env::args().nth(1).unwrap_or_else(|| "build".to_string());
    let res = match cmd.as_str() {
        "build" => build_dataset(),
        "notify" => notify_telegram(),
        other => {
            eprintln!("Unknown command: {other}. Use `build [dirs...]` or `notify`.");
            std::process::exit(1);
        }
    };

    if let Err(err) = res {
        eprintln!("Error: {err}");
        std::process::exit(1);
    }
}
