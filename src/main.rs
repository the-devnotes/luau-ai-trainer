use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::env;
use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::Path;
use walkdir::WalkDir;

const SYSTEM_PROMPT: &str = "You are an expert Luau programmer. Write, debug, fix bugs, and refactor clean, idiomatic, strictly typed Luau (--!strict) using task.wait, task.spawn, task.delay, os.clock(), and pcall for fallible external calls. Output only valid, corrected Luau code.";

#[derive(Serialize)]
struct Message {
    role: &'static str,
    content: String,
}

#[derive(Serialize)]
struct TrainingSample {
    messages: Vec<Message>,
}

#[derive(Serialize, Deserialize)]
struct BuildStats {
    total_scanned: usize,
    valid_luau: usize,
    training_samples: usize,
    skipped_invalid: usize,
    skipped_filtered: usize,
    skipped_duplicate: usize,
}

fn is_probably_obfuscated(code: &str) -> bool {
    let lines: Vec<&str> = code.lines().collect();
    if lines.is_empty() {
        return true;
    }
    let avg_len = code.len() / lines.len();
    avg_len > 400
}

fn is_ignored_path(path: &Path) -> bool {
    let s = path.to_string_lossy().to_lowercase();
    s.contains("/.git/")
        || s.contains("/node_modules/")
        || s.contains(".spec.")
        || s.contains("spec.lua")
        || s.contains(".test.")
        || s.contains("wally")
        || s.contains("packages/")
}

fn make_sample(user_prompt: String, assistant_code: &str) -> TrainingSample {
    TrainingSample {
        messages: vec![
            Message {
                role: "system",
                content: SYSTEM_PROMPT.to_string(),
            },
            Message {
                role: "user",
                content: user_prompt,
            },
            Message {
                role: "assistant",
                content: assistant_code.to_string(),
            },
        ],
    }
}

fn inject_legacy_patterns(code: &str) -> Option<String> {
    let mut mutated = code.to_string();
    let mut changed = false;

    for (modern, legacy) in [
        ("task.wait(", "wait("),
        ("task.spawn(", "spawn("),
        ("task.delay(", "delay("),
    ] {
        if mutated.contains(modern) {
            mutated = mutated.replace(modern, legacy);
            changed = true;
        }
    }

    if mutated.starts_with("--!strict") {
        mutated = mutated.trim_start_matches("--!strict").trim_start().to_string();
        changed = true;
    }

    if changed {
        Some(mutated)
    } else {
        None
    }
}

fn inject_syntax_bug(code: &str) -> Option<String> {
    if let Some(pos) = code.rfind("end") {
        let mut broken = String::with_capacity(code.len());
        broken.push_str(&code[..pos]);
        broken.push_str(&code[pos + 3..]);
        if full_moon::parse(&broken).is_err() {
            return Some(broken.trim_end().to_string());
        }
    }
    None
}

fn build_dataset() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().skip(2).collect();
    let source_dirs: Vec<String> = if args.is_empty() {
        vec!["data/raw".to_string()]
    } else {
        args
    };

    let out_dir = Path::new("data/processed");
    fs::create_dir_all(out_dir)?;

    let out_file = File::create(out_dir.join("train.jsonl"))?;
    let mut writer = BufWriter::new(out_file);
    let mut seen = HashSet::new();

    let mut stats = BuildStats {
        total_scanned: 0,
        valid_luau: 0,
        training_samples: 0,
        skipped_invalid: 0,
        skipped_filtered: 0,
        skipped_duplicate: 0,
    };

    for dir in &source_dirs {
        let root = Path::new(dir);
        if !root.exists() {
            continue;
        }
        for entry in WalkDir::new(root).into_iter().filter_map(Result::ok) {
            let path = entry.path();
            if !path.is_file() || is_ignored_path(path) {
                continue;
            }
            let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
            if ext != "luau" && ext != "lua" {
                continue;
            }

            stats.total_scanned += 1;
            let code = match fs::read_to_string(path) {
                Ok(c) => c.trim().to_string(),
                Err(_) => {
                    stats.skipped_filtered += 1;
                    continue;
                }
            };

            if code.len() < 80 || code.len() > 24_000 || is_probably_obfuscated(&code) {
                stats.skipped_filtered += 1;
                continue;
            }

            if !seen.insert(code.clone()) {
                stats.skipped_duplicate += 1;
                continue;
            }

            if full_moon::parse(&code).is_err() {
                stats.skipped_invalid += 1;
                continue;
            }

            let name = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("module")
                .replace(['_', '-'], " ");

            let gen_sample = make_sample(
                format!("Write a clean, idiomatic --!strict Luau script for: {name}"),
                &code,
            );
            writeln!(writer, "{}", serde_json::to_string(&gen_sample)?)?;
            stats.training_samples += 1;

            if let Some(legacy_code) = inject_legacy_patterns(&code) {
                let refactor_sample = make_sample(
                    format!("Refactor and fix deprecated patterns in this Luau script to clean --!strict Luau:\n\n{legacy_code}"),
                    &code,
                );
                writeln!(writer, "{}", serde_json::to_string(&refactor_sample)?)?;
                stats.training_samples += 1;
            }

            if let Some(broken_code) = inject_syntax_bug(&code) {
                let fix_sample = make_sample(
                    format!("Debug and fix the syntax error in this Luau code:\n\n{broken_code}"),
                    &code,
                );
                writeln!(writer, "{}", serde_json::to_string(&fix_sample)?)?;
                stats.training_samples += 1;
            }

            stats.valid_luau += 1;
        }
    }

    writer.flush()?;
    fs::write(
        out_dir.join("stats.json"),
        serde_json::to_string_pretty(&stats)?,
    )?;

    println!(
        "Dataset built: scanned={}, valid_files={}, training_samples={}, invalid={}, filtered={}, duplicates={}",
        stats.total_scanned,
        stats.valid_luau,
        stats.training_samples,
        stats.skipped_invalid,
        stats.skipped_filtered,
        stats.skipped_duplicate
    );
    Ok(())
}

fn notify_telegram() -> Result<(), Box<dyn std::error::Error>> {
    let token = match env::var("TELEGRAM_BOT_TOKEN") {
        Ok(v) if !v.trim().is_empty() => v.trim().to_string(),
        _ => {
            println!("TELEGRAM_BOT_TOKEN not set, skipping Telegram notification.");
            return Ok(());
        }
    };
    let chat_id = match env::var("TELEGRAM_CHAT_ID") {
        Ok(v) if !v.trim().is_empty() => v.trim().to_string(),
        _ => {
            println!("TELEGRAM_CHAT_ID not set, skipping Telegram notification.");
            return Ok(());
        }
    };

    let stats_raw = fs::read_to_string("data/processed/stats.json")?;
    let stats: BuildStats = serde_json::from_str(&stats_raw)?;
    let repo = env::var("GITHUB_REPOSITORY")
        .unwrap_or_else(|_| "the-devnotes/luau-ai-trainer".to_string());
    let colab_url = format!(
        "https://colab.research.google.com/github/{repo}/blob/main/notebooks/train_luau_colab.ipynb"
    );

    let text = format!(
        "Luau AI Dataset Siap!\n\n\
         Scanned: {}\n\
         Valid Luau Files: {}\n\
         Total Training Samples: {}\n\
         (write + debug/fix + refactor)\n\
         Invalid Syntax: {}\n\
         Filtered: {}\n\
         Duplicates: {}\n\n\
         Lanjut training di Google Colab:\n{}",
        stats.total_scanned,
        stats.valid_luau,
        stats.training_samples,
        stats.skipped_invalid,
        stats.skipped_filtered,
        stats.skipped_duplicate,
        colab_url
    );

    let api_url = format!("https://api.telegram.org/bot{token}/sendMessage");
    match ureq::post(&api_url).send_json(serde_json::json!({
        "chat_id": chat_id,
        "text": text,
        "disable_web_page_preview": false
    })) {
        Ok(_) => {
            println!("Telegram notification sent.");
            Ok(())
        }
        Err(ureq::Error::Status(code, resp)) => {
            let body = resp.into_string().unwrap_or_default();
            Err(format!("Telegram API HTTP {code}: {body}").into())
        }
        Err(err) => Err(Box::new(err)),
    }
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
