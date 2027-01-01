# Luau AI Trainer (Rust + GitHub Actions + Telegram + Google Colab)

Pipeline fine-tuning AI khusus **Luau**:
- **Rust (`src/main.rs`)**: Memvalidasi sintaks Luau memakai `full_moon` (`luau` feature), memfilter kode rusak/obfuscated, mengubah ke `data/processed/train.jsonl`, dan mengirim notifikasi Telegram.
- **GitHub Actions (`.github/workflows/build-dataset.yml`)**: Otomatis compile & jalankan pipeline Rust setiap ada script baru di `data/raw/`, commit dataset hasil olahan, lalu kirim link Google Colab ke Telegram.
- **Google Colab (`notebooks/train_luau_colab.ipynb`)**: Fine-tuning model (QLoRA Unsloth) di GPU T4 gratis dengan laporan progres real-time ke Telegram dan export ke LoRA + GGUF.

## Sumber Dataset

Pipeline otomatis mengambil kode Luau dari dua kategori sumber (semua open-source):

**Repo production strict Luau:** RbxUtil, roblox-lua-promise, Fusion, jecs, ProfileStore, Replica, lune.

**Script exploit siap-executor:**
- **Infinite Yield** (`EdgeIY/infiniteyield`) — admin command script
- **OpenDex** (`dogmastr/OpenDex`) — Dex Explorer fork + Remote Spy + AI/MCP
- **Roblox-Scripts** (`0x100C/Roblox-Scripts`) — database script exploit per-game
- **Exunys-ESP** (`Exunys/Exunys-ESP`) — ESP module universal
- **WindUI** (`Footagesus/WindUI`) — UI library script hub
- **Birdy Explorer** (`kuskebabi/Birdy-Roblox-Place-Explorer`) — place explorer

Daftar lengkap + opsi dataset Hugging Face: [`data/SOURCES.md`](data/SOURCES.md).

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
