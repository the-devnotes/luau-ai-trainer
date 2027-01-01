# Luau AI Trainer (Rust + GitHub Actions + Telegram + Google Colab)

Pipeline fine-tuning AI khusus **Luau**:
- **Rust (`src/main.rs`)**: Memvalidasi sintaks Luau memakai `full_moon` (`luau` feature), memfilter kode rusak/obfuscated, mengubah ke `data/processed/train.jsonl`, dan mengirim notifikasi Telegram.
- **GitHub Actions (`.github/workflows/build-dataset.yml`)**: Otomatis compile & jalankan pipeline Rust setiap ada script baru di `data/raw/`, commit dataset hasil olahan, lalu kirim link Google Colab ke Telegram.
- **Google Colab (`notebooks/train_luau_colab.ipynb`)**: Fine-tuning `Qwen2.5-Coder-3B-Instruct` (QLoRA 4-bit Unsloth) di GPU T4 gratis dengan laporan progres real-time ke Telegram dan export ke LoRA + GGUF.

## Cara Setup

1. **GitHub Secrets** (`Settings -> Secrets and variables -> Actions`):
   - `TELEGRAM_BOT_TOKEN`: Token bot dari `@BotFather`
   - `TELEGRAM_CHAT_ID`: Chat ID kamu (bisa cek via `@userinfobot`)
2. **Tambah Dataset Luau**:
   - Upload file `.luau` / `.lua` bersih ke folder `data/raw/` lalu push ke `main`.
   - GitHub Actions akan memvalidasi otomatis dan mengirim link Colab ke Telegram.
3. **Training di Google Colab**:
   - Buka `notebooks/train_luau_colab.ipynb` di Colab (pilih runtime **T4 GPU**).
   - Isi **Colab Secrets**: `GITHUB_TOKEN`, `TELEGRAM_BOT_TOKEN`, `TELEGRAM_CHAT_ID`.
   - Jalankan **Run All**.
