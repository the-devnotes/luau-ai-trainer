# Dataset Sources

Verified sources wired into the pipeline. Repos below are cloned by
`.github/workflows/build-dataset.yml` into `.sources/`, validated by
`src/main.rs` (full_moon parser), and turned into `data/processed/train.jsonl`.

## Executor-ready exploit scripts (GitHub, all MIT)

| Repo | What |
|---|---|
| [EdgeIY/infiniteyield](https://github.com/EdgeIY/infiniteyield) | Admin command script, 450+ commands, since 2018 |
| [dogmastr/OpenDex](https://github.com/dogmastr/OpenDex) | Dex Explorer fork: Remote Spy, Script Viewer, AI/MCP support |
| [0x100C/Roblox-Scripts](https://github.com/0x100C/Roblox-Scripts) | Script DB: Infinite Yield, chat bypassers, per-game exploits |
| [Exunys/Exunys-ESP](https://github.com/Exunys/Exunys-ESP) | Universal ESP module |
| [Footagesus/WindUI](https://github.com/Footagesus/WindUI) | UI library for Roblox script hubs |
| [kuskebabi/Birdy-Roblox-Place-Explorer](https://github.com/kuskebabi/Birdy-Roblox-Place-Explorer) | DEX-style place explorer |

## Production strict Luau repos (GitHub)

| Repo | What |
|---|---|
| [Sleitnick/RbxUtil](https://github.com/Sleitnick/RbxUtil) | Roblox utility modules |
| [evaera/roblox-lua-promise](https://github.com/evaera/roblox-lua-promise) | Promise library |
| [dphfox/Fusion](https://github.com/dphfox/Fusion) | UI component framework (strict Luau) |
| [Ukendio/jecs](https://github.com/Ukendio/jecs) | ECS library with examples |
| [MadStudioRoblox/ProfileStore](https://github.com/MadStudioRoblox/ProfileStore) | DataStore wrapper |
| [MadStudioRoblox/Replica](https://github.com/MadStudioRoblox/Replica) | Client-server replication library |
| [lune-org/lune](https://github.com/lune-org/lune) | Lune runtime (test scripts) |

## Hugging Face datasets (for larger-scale fine-tuning)

| Dataset | Rows | Format | Notes |
|---|---|---|---|
| [Roblox/luau_corpus](https://huggingface.co/datasets/Roblox/luau_corpus) | 27.6k | JSONL prompt/completion | Official Roblox Corporation, MIT, from Luau Data Sharing program |
| [jayras/roblox-luau-dataset](https://huggingface.co/datasets/jayras/roblox-luau-dataset) | 565k | JSONL instruction | Dedup + malicious-code filtered |
| [khtsly/roblox-luau-corpus](https://huggingface.co/datasets/khtsly/roblox-luau-corpus) | 260k | corpus | Large corpus |
| [casnityy/roblox-luau-sharegpt](https://huggingface.co/datasets/casnityy/roblox-luau-sharegpt) | 114k | ShareGPT | Conversational format |

## Adding a source

Drop clean `.luau`/`.lua` files into `data/raw/` (or add a clone line to the
workflow), push to `main` — the Actions pipeline validates with full_moon,
filters obfuscated code, and rebuilds `data/processed/train.jsonl` automatically.
