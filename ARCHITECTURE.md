# gitcommit-rs Architecture (Current State)

This document describes the repository's **current** runtime data flow and module boundaries as implemented today.

## High-level execution flow

`src/main.rs` starts the app and delegates orchestration to `Runner::run`:

1. Load config path (`./config.default.toml`).
2. Call `Runner::run(&cfg_path)`.
3. Runner coordinates parser, interpreter, relay, and git controller layers.
4. Runner currently returns a mocked `Report`.

---

## End-to-end data flow

### 1) Entry point
- **File:** `/home/runner/work/gitcommit-rs/gitcommit-rs/src/main.rs`
- `main()` constructs a config path and calls:
  - `Runner::run(&Path)`

### 2) Configuration parsing
- **Files:** 
  - `/home/runner/work/gitcommit-rs/gitcommit-rs/src/runner.rs`
  - `/home/runner/work/gitcommit-rs/gitcommit-rs/src/parser/mod.rs`
  - `/home/runner/work/gitcommit-rs/gitcommit-rs/src/domain.rs`
- `Runner::run` invokes `parse_config(with_config)`.
- `parse_config`:
  - reads TOML file content from disk (`read_to_string`)
  - deserializes into `domain::Cfg` (`toml::from_str`)
- Output: strongly typed `Cfg` structure (`commit`, `provider`, `output` sections).

### 3) Rule generation from config
- **Files:**
  - `/home/runner/work/gitcommit-rs/gitcommit-rs/src/runner.rs`
  - `/home/runner/work/gitcommit-rs/gitcommit-rs/src/interpreter/mod.rs`
  - `/home/runner/work/gitcommit-rs/gitcommit-rs/src/domain.rs`
- `Runner::run` calls `build_rules(&cfg)`.
- `build_rules` converts config choices into textual commit constraints.
- Output: `domain::Rules(String)`.

### 4) Mock selection flow (Relay layer)
- **Files:**
  - `/home/runner/work/gitcommit-rs/gitcommit-rs/src/runner.rs`
  - `/home/runner/work/gitcommit-rs/gitcommit-rs/src/relay/mod.rs`
  - `/home/runner/work/gitcommit-rs/gitcommit-rs/src/git_controller/mod.rs`
  - `/home/runner/work/gitcommit-rs/gitcommit-rs/src/domain.rs`
- `Runner::run` calls `Relay::simulate_selection()`.
- Relay simulates TUI behavior:
  1. `exec_porcelain()` reads `git status --porcelain`.
  2. Parsed into `Vec<FileEntry<RestState>>`.
  3. First two files are staged via `exec_add(...)`.
  4. First staged file is unstaged via `exec_restore(...)`.
- This mutates repository staging state intentionally (real git commands).

### 5) Diff extraction
- **Files:**
  - `/home/runner/work/gitcommit-rs/gitcommit-rs/src/runner.rs`
  - `/home/runner/work/gitcommit-rs/gitcommit-rs/src/git_controller/mod.rs`
  - `/home/runner/work/gitcommit-rs/gitcommit-rs/src/domain.rs`
- `Runner::run` calls `exec_diff()`.
- `exec_diff` runs `git diff --staged`.
- Output: `domain::StagedDiff(String)`.

### 6) Prompt construction
- **Files:**
  - `/home/runner/work/gitcommit-rs/gitcommit-rs/src/runner.rs`
  - `/home/runner/work/gitcommit-rs/gitcommit-rs/src/interpreter/mod.rs`
  - `/home/runner/work/gitcommit-rs/gitcommit-rs/src/domain.rs`
- `Runner::run` calls `interprete_ctx(diff.0, &rules.0)`.
- Interpreter merges:
  - generated rules
  - staged diff text
  - fixed instruction to output only commit message
- Output: `domain::Prompt(String)`.

### 7) Output/reporting (current placeholder)
- **File:** `/home/runner/work/gitcommit-rs/gitcommit-rs/src/runner.rs`
- Prompt is printed to stdout.
- Oracle/LLM call is not implemented in current source.
- Runner returns mocked `domain::Report`:
  - `message = "Commit Message"`
  - `ai_model = "GPT 5.5"`
  - `tokens_used = 32`

---

## Module responsibilities

- **`domain`**
  - Shared contracts and typed data models across layers.
  - Includes config schema (`Cfg`), git state model (`FileEntry<State>`), and payload wrappers (`Rules`, `Prompt`, `StagedDiff`, `Report`).

- **`parser`**
  - Reads and deserializes config TOML into `Cfg`.
  - Emits parser-specific errors (`ParserError`).

- **`git_controller`**
  - Encapsulates git CLI interactions (`status`, `add`, `restore --staged`, `diff`).
  - Parses porcelain status lines into typed file entries.
  - Provides transition logic for typed state changes.

- **`relay`**
  - Temporary/mock interaction layer representing future TUI selection behavior.
  - Uses `git_controller` to stage/unstage files.

- **`interpreter`**
  - Builds textual rules from config.
  - Combines rules + diff into final AI prompt text.

- **`runner`**
  - Orchestrates the full flow across modules.
  - Central coordinator from config load to prompt generation and final report.

- **`reporter`**
  - Present as module path but currently empty.

---

## Current architectural notes

1. The runtime flow is linear and orchestrated exclusively by `Runner::run`.
2. Git operations happen through command execution (`std::process::Command`) rather than libgit bindings.
3. Relay currently performs real staging side effects and is not a pure simulation.
4. The "Oracle Layer" is referenced conceptually in comments, but not implemented in code yet.
5. `src/lib.rs` re-exports `oracle`, but there is no corresponding module file in the current tree.
