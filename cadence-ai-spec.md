# CADENCE AI — Spec Driven Development Specification

### Intelligent Task Scheduling & Automation for macOS

**Version 1.0 — March 2026**

---

## Table of Contents

1. [Overview](#1-overview)
2. [Design Philosophy](#2-design-philosophy)
3. [Architecture](#3-architecture)
4. [Workspace & Crate Structure](#4-workspace--crate-structure)
5. [Crate Specifications](#5-crate-specifications)
   - 5.1 [cadence-config](#51-cadence-config)
   - 5.2 [cadence-models](#52-cadence-models)
   - 5.3 [cadence-cron](#53-cadence-cron)
   - 5.4 [cadence-launchd](#54-cadence-launchd)
   - 5.5 [cadence-runner](#55-cadence-runner)
   - 5.6 [cadence-pipeline](#56-cadence-pipeline)
   - 5.7 [cadence-project](#57-cadence-project)
   - 5.8 [cadence-logger](#58-cadence-logger)
   - 5.9 [cadence-notify](#59-cadence-notify)
   - 5.10 [cadence-cli](#510-cadence-cli)
   - 5.11 [cadence-app (Tauri)](#511-cadence-app-tauri)
6. [Configuration Schema (YAML)](#6-configuration-schema-yaml)
7. [Filesystem Layout](#7-filesystem-layout)
8. [Launchd Integration](#8-launchd-integration)
9. [Runner Execution Engine](#9-runner-execution-engine)
10. [Pipeline Execution Engine](#10-pipeline-execution-engine)
11. [CLI Specification](#11-cli-specification)
12. [UI Specification (Tauri + React)](#12-ui-specification-tauri--react)
13. [Error Handling Strategy](#13-error-handling-strategy)
14. [Security Considerations](#14-security-considerations)
15. [Testing Strategy](#15-testing-strategy)
16. [Implementation Phases](#16-implementation-phases)
17. [Appendix](#17-appendix)

---

## 1. Overview

### 1.1 Purpose

Cadence AI is a macOS-native automation platform for scheduling Claude Code skills, prompts, shell commands, and multi-step pipelines on recurring schedules. It uses macOS `launchd` for OS-level persistence, a project-based YAML configuration system, and a Tauri desktop application for management.

### 1.2 Core Proposition

The key architectural insight: **launchd IS the scheduler**. Cadence AI does not implement its own cron daemon. Instead, each enabled job generates a macOS `LaunchAgent` plist that invokes a standalone Rust runner binary. Jobs persist and fire even when the GUI application is closed, the user is logged out (with appropriate configuration), or the app is uninstalled (as long as the runner binary and plists remain).

The GUI and CLI are management layers — they create, edit, enable, disable, and monitor jobs. They never participate in job execution.

### 1.3 Key Capabilities

- **Four task types**: Skills (Claude Code skill directories), Prompts (raw prompt strings or .md files), Commands (shell commands or scripts), Pipelines (ordered chains of the above)
- **Project-based organization**: Jobs, skills, prompts, and commands live inside user-chosen project directories, with a global library for shared assets
- **Model selection**: Per-job and per-pipeline-step model selection (Sonnet, Opus, Haiku) with project and global defaults
- **Execution modes**: Headless (silent background, log capture) or Terminal (opens visible terminal window for human interaction)
- **Pipeline chaining**: Sequential multi-step execution with stdout forwarding between steps, per-step model escalation, and configurable failure strategies
- **launchd persistence**: Jobs survive app closure, system restarts, and user logouts
- **CLI parity**: Every operation available in the GUI is also available via CLI

### 1.4 Target Platform

- macOS 13.0+ (Ventura and later)
- Apple Silicon (arm64) primary, Intel (x86_64) supported via universal binary
- Requires Claude Code CLI installed and authenticated

### 1.5 Non-Goals (v1.0)

- Linux or Windows support
- Cloud-based scheduling (no remote execution)
- Built-in Claude API key management (delegates to Claude Code CLI)
- Real-time collaborative editing of jobs
- GUI-based skill authoring (skills are filesystem directories)

---

## 2. Design Philosophy

### 2.1 Spec Driven Development

Every crate in the Cadence AI workspace is specified before implementation. Each specification defines:

- **Purpose**: What the crate does and why it exists as a separate module
- **Public API**: Every public function, struct, enum, and trait with exact signatures
- **Behavioral contracts**: What each function promises to do, including return values for all input classes
- **Edge cases**: Explicitly enumerated boundary conditions with expected behavior
- **Error conditions**: Every failure mode with the exact error variant produced
- **Test expectations**: Concrete test cases defined before implementation

### 2.2 Guiding Principles

1. **launchd is the scheduler.** The app is a control plane. The runner is the data plane. They must be independently operable.
2. **YAML is the source of truth.** Every piece of state (jobs, pipelines, projects) is a human-readable YAML file on disk. The app reads and writes YAML. There is no database.
3. **Projects are portable.** A `.cadence/` directory inside a project can be moved, copied, or version-controlled. Nothing outside the project directory is required to understand the project's automation.
4. **Fail loudly, recover gracefully.** Every error is logged with full context. Retries are automatic where safe. Notifications reach the user on failure.
5. **CLI parity.** The GUI and CLI share the same Rust backend. Any operation possible in one is possible in the other.

### 2.3 Dependency Policy

External crate dependencies are allowed (this is not a zero-dependency project). However, dependencies must be:

- Well-maintained (commit activity within 6 months)
- Auditable (`cargo audit` clean)
- Minimal in transitive dependencies
- Replaceable (no vendor lock-in to a specific crate's API surface)

### 2.4 Approved External Dependencies

| Crate | Purpose | Justification |
|-------|---------|---------------|
| `serde` + `serde_yaml` | YAML serialization | Industry standard, required for config |
| `serde_json` | JSON serialization | Pipeline output, Claude CLI communication |
| `clap` | CLI argument parsing | Industry standard for Rust CLIs |
| `tokio` | Async runtime | Required for concurrent job monitoring |
| `tauri` | Desktop app framework | Core UI shell |
| `plist` | Apple plist generation | Native macOS format, avoids hand-rolling XML |
| `chrono` | Date/time handling | Cron schedule calculation |
| `notify` | Filesystem watching | Live config reload |
| `tracing` + `tracing-subscriber` | Structured logging | Production logging infrastructure |
| `thiserror` | Error derivation | Ergonomic error types |
| `uuid` | Unique ID generation | Job and pipeline step IDs |
| `which` | Binary path discovery | Claude CLI auto-detection |
| `dirs` | Platform directory paths | `~/Library/LaunchAgents`, etc. |
| `regex` | Pattern matching | Cron expression validation |

---

## 3. Architecture

### 3.1 System Architecture

```
┌─────────────────────────────────────────────────────────────────────┐
│                         macOS launchd                               │
│                    (owns all scheduling)                            │
│                                                                     │
│    ┌──────────────────────────────────────────────────────────┐     │
│    │  ~/Library/LaunchAgents/                                 │     │
│    │    com.cadence.{project}.{job-id}.plist                  │     │
│    │    com.cadence.{project}.{job-id}.plist                  │     │
│    │    ...                                                   │     │
│    └────────────────────┬─────────────────────────────────────┘     │
│                         │ StartCalendarInterval fires               │
│                         ▼                                           │
│    ┌──────────────────────────────────────────────────────────┐     │
│    │              cadence-runner (Rust binary)                 │     │
│    │                                                          │     │
│    │  1. Reads project.yaml + {job-id}.job.yaml               │     │
│    │  2. Resolves task type (skill/prompt/command/pipeline)    │     │
│    │  3. Checks execution mode (headless vs terminal)         │     │
│    │  4. Invokes Claude CLI or shell command                  │     │
│    │  5. Captures output → logs/ and results/                 │     │
│    │  6. Handles retries on failure                           │     │
│    │  7. Sends notification if configured                     │     │
│    └──────────────────────────────────────────────────────────┘     │
└─────────────────────────────────────────────────────────────────────┘

┌─────────────────────────────────────────────────────────────────────┐
│                  Cadence AI Management Layer                        │
│            (never participates in job execution)                    │
│                                                                     │
│  ┌──────────────────────┐    ┌──────────────────────────────────┐  │
│  │   cadence-cli        │    │   cadence-app (Tauri)             │  │
│  │                      │    │                                    │  │
│  │  $ cadence job list  │    │  ┌────────────────────────────┐   │  │
│  │  $ cadence job run   │    │  │  React Frontend (WebView)  │   │  │
│  │  $ cadence pipeline  │    │  │  Dashboard, Jobs, Pipelines│   │  │
│  │    test              │    │  │  Library, Terminal, Settings│   │  │
│  │  $ cadence launchd   │    │  └─────────┬──────────────────┘   │  │
│  │    sync              │    │            │ Tauri Commands        │  │
│  └──────────┬───────────┘    │  ┌─────────▼──────────────────┐   │  │
│             │                │  │  Rust Backend               │   │  │
│             │                │  │  (shared crates)            │   │  │
│             │                │  └─────────────────────────────┘   │  │
│             │                └──────────────────────────────────┘  │
│             │                                                      │
│  ┌──────────▼──────────────────────────────────────────────────┐  │
│  │                    Shared Crate Library                      │  │
│  │                                                              │  │
│  │  cadence-config   cadence-models   cadence-cron              │  │
│  │  cadence-launchd  cadence-project  cadence-pipeline          │  │
│  │  cadence-logger   cadence-notify   cadence-runner            │  │
│  └──────────────────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────────────────┘

┌─────────────────────────────────────────────────────────────────────┐
│                        Filesystem (YAML)                            │
│                                                                     │
│  ~/.cadence/                      ~/projects/gitr/.cadence/         │
│    config.yaml                      project.yaml                    │
│    projects.yaml                    jobs/                           │
│    global/                          pipelines/                      │
│      skills/                        skills/                         │
│      prompts/                       prompts/                        │
│      commands/                      commands/                       │
│      templates/                     logs/                           │
│    plists/                          results/                        │
│    logs/                                                            │
└─────────────────────────────────────────────────────────────────────┘
```

### 3.2 Data Flow: Job Execution

```
launchd timer fires
       │
       ▼
cadence-runner --project /Users/jon/projects/gitr --job daily-spec-lint
       │
       ├── Read ~/.cadence/config.yaml (global defaults)
       ├── Read /Users/jon/projects/gitr/.cadence/project.yaml
       ├── Read /Users/jon/projects/gitr/.cadence/jobs/daily-spec-lint.job.yaml
       │
       ├── Resolve task type: "skill"
       ├── Resolve skill path: .cadence/skills/spec-lint/ (project)
       │   └── fallback: ~/.cadence/global/skills/spec-lint/ (global)
       │
       ├── Resolve model: job.model → project.default_model → global.default_model
       ├── Resolve mode: job.mode → project.default_mode → global.default_mode
       │
       ├── Mode check:
       │   ├── headless → execute in-process
       │   │   └── claude -p "..." --model sonnet --output-format json 2>&1
       │   └── terminal → spawn Terminal.app via osascript
       │       └── osascript -e 'tell application "Terminal" to do script "..."'
       │
       ├── Capture stdout → .cadence/logs/{job-id}/{timestamp}.stdout.log
       ├── Capture stderr → .cadence/logs/{job-id}/{timestamp}.stderr.log
       ├── Write result  → .cadence/results/{job-id}/{timestamp}.md
       │
       ├── On failure:
       │   ├── Check retry_count
       │   ├── Wait retry_delay_seconds
       │   └── Re-execute (up to retry_count times)
       │
       └── Send notification (if configured)
           ├── native → NSUserNotification / UNUserNotificationCenter
           └── terminal-notifier → terminal-notifier CLI
```

### 3.3 Data Flow: Pipeline Execution

```
cadence-runner --project /path --job morning-review
       │
       ├── Resolve task type: "pipeline"
       ├── Read pipeline: .cadence/pipelines/morning-review.pipeline.yaml
       │
       ├── Step 1: skill "code-review" (model: sonnet)
       │   ├── Execute: claude --skill ./skills/code-review --model sonnet --print
       │   ├── Capture stdout → step_1_output
       │   └── pass_output_to_next: true
       │
       ├── Step 2: command "find ./specs -newer .last-run" (no model)
       │   ├── Execute: bash -c "find ./specs -newer .last-run -name '*.md'"
       │   ├── stdin receives: step_1_output (if pass_output enabled on step 1)
       │   ├── Capture stdout → step_2_output
       │   └── pass_output_to_next: true
       │
       ├── Step 3: prompt "morning-briefing" (model: opus)
       │   ├── Template substitution:
       │   │   {step-1.output} → step_1_output
       │   │   {step-2.output} → step_2_output
       │   ├── Execute: claude -p "resolved prompt" --model opus --print
       │   ├── Capture stdout → step_3_output
       │   └── pass_output_to_next: false
       │
       ├── All steps succeeded → write combined result
       └── On step failure:
           ├── strategy: "stop"  → halt pipeline, report failure
           ├── strategy: "skip"  → log failure, continue to next step
           └── strategy: "retry" → retry failed step N times, then stop
```

### 3.4 Crate Dependency Graph

```
cadence-app (Tauri)
  ├── cadence-config
  ├── cadence-models
  ├── cadence-project
  ├── cadence-launchd
  ├── cadence-cron
  ├── cadence-pipeline
  ├── cadence-logger
  └── cadence-notify

cadence-cli
  ├── cadence-config
  ├── cadence-models
  ├── cadence-project
  ├── cadence-launchd
  ├── cadence-cron
  ├── cadence-runner (for "run now" commands)
  ├── cadence-pipeline
  ├── cadence-logger
  └── cadence-notify

cadence-runner (standalone binary — invoked by launchd)
  ├── cadence-config
  ├── cadence-models
  ├── cadence-project
  ├── cadence-pipeline
  ├── cadence-logger
  └── cadence-notify

cadence-pipeline
  ├── cadence-config
  ├── cadence-models
  └── cadence-logger

cadence-launchd
  ├── cadence-config
  ├── cadence-models
  └── cadence-cron

cadence-project
  ├── cadence-config
  └── cadence-models

cadence-cron
  └── (no internal deps)

cadence-config
  └── cadence-models

cadence-models
  └── (no internal deps — leaf crate)

cadence-logger
  └── cadence-models

cadence-notify
  └── cadence-models
```

---

## 4. Workspace & Crate Structure

### 4.1 Repository Layout

```
cadence/
├── Cargo.toml                          # Workspace root
├── Cargo.lock
├── README.md
├── LICENSE
├── .specify/                           # SDD specs (this document lives here)
│   ├── SPEC.md                         # This file
│   ├── decisions/                      # ADRs (Architecture Decision Records)
│   └── diagrams/
│
├── crates/
│   ├── cadence-models/                 # Leaf: shared types, enums, constants
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── task.rs                 # TaskType, TaskRef, TaskConfig
│   │       ├── job.rs                  # JobDefinition, JobStatus, JobResult
│   │       ├── pipeline.rs             # PipelineDefinition, PipelineStep
│   │       ├── project.rs              # ProjectMeta, ProjectRef
│   │       ├── schedule.rs             # CronExpr, SchedulePreset
│   │       ├── model.rs                # ClaudeModel enum
│   │       └── exec.rs                 # ExecMode, TerminalApp
│   │
│   ├── cadence-config/                 # Global + project config parsing
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── global.rs               # GlobalConfig
│   │       ├── project.rs              # ProjectConfig
│   │       ├── job.rs                  # JobConfig (YAML ↔ struct)
│   │       ├── pipeline.rs             # PipelineConfig (YAML ↔ struct)
│   │       ├── resolve.rs              # Config resolution (job → project → global)
│   │       └── validate.rs             # Schema validation
│   │
│   ├── cadence-cron/                   # Cron expression parsing + next-run calculation
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── parser.rs               # Parse "0 9 * * 1-5" → CronSchedule
│   │       ├── matcher.rs              # Does datetime match schedule?
│   │       ├── next.rs                 # Calculate next N run times
│   │       └── human.rs                # Human-readable schedule description
│   │
│   ├── cadence-launchd/                # Plist generation + launchctl lifecycle
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── plist.rs                # Generate plist XML from JobConfig
│   │       ├── calendar.rs             # Cron → StartCalendarInterval translation
│   │       ├── lifecycle.rs            # load, unload, start, remove
│   │       ├── status.rs               # Query launchd for agent status
│   │       └── sync.rs                 # Full sync: reconcile plists ↔ jobs
│   │
│   ├── cadence-runner/                 # Job execution engine (standalone binary)
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── main.rs                 # Binary entrypoint
│   │       ├── lib.rs                  # Library exports (for testing + CLI reuse)
│   │       ├── execute.rs              # Core execution dispatcher
│   │       ├── skill.rs                # Skill task executor
│   │       ├── prompt.rs               # Prompt task executor
│   │       ├── command.rs              # Command task executor
│   │       ├── terminal.rs             # Terminal mode (osascript spawning)
│   │       ├── claude.rs               # Claude CLI invocation wrapper
│   │       ├── output.rs               # Output capture + result writing
│   │       └── retry.rs                # Retry logic with backoff
│   │
│   ├── cadence-pipeline/               # Pipeline execution engine
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── executor.rs             # Sequential step executor
│   │       ├── chain.rs                # Output chaining between steps
│   │       ├── template.rs             # {step-N.output} variable substitution
│   │       └── strategy.rs             # Failure strategies (stop/skip/retry)
│   │
│   ├── cadence-project/                # Project discovery + management
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── registry.rs             # projects.yaml read/write
│   │       ├── discover.rs             # Find .cadence/ in directory
│   │       ├── init.rs                 # Initialize .cadence/ in a directory
│   │       ├── library.rs              # Skill/prompt/command enumeration
│   │       └── resolve.rs              # Resolve task ref → filesystem path
│   │
│   ├── cadence-logger/                 # Structured logging + log management
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── file.rs                 # Per-job file logging
│   │       ├── rotation.rs             # Log rotation + retention
│   │       ├── query.rs                # Log querying (by job, date, status)
│   │       └── format.rs               # Log formatting (structured JSON + human)
│   │
│   ├── cadence-notify/                 # Notification dispatch
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── native.rs               # NSUserNotificationCenter / UNUserNotification
│   │       ├── terminal_notifier.rs    # terminal-notifier CLI wrapper
│   │       └── dispatch.rs             # Route notification based on config
│   │
│   ├── cadence-cli/                    # CLI binary
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── main.rs
│   │       ├── commands/
│   │       │   ├── mod.rs
│   │       │   ├── job.rs              # job list/create/edit/enable/disable/run/delete
│   │       │   ├── pipeline.rs         # pipeline list/run/test
│   │       │   ├── project.rs          # project add/list/remove/init
│   │       │   ├── skill.rs            # skill list/add
│   │       │   ├── prompt.rs           # prompt list/add
│   │       │   ├── launchd.rs          # launchd sync/status/install/uninstall
│   │       │   └── logs.rs             # logs view/tail/search
│   │       └── output.rs              # CLI output formatting (table, json)
│   │
│   └── cadence-app/                    # Tauri desktop application
│       ├── Cargo.toml
│       ├── tauri.conf.json
│       ├── src/
│       │   ├── main.rs                 # Tauri entrypoint
│       │   ├── commands/               # Tauri command handlers
│       │   │   ├── mod.rs
│       │   │   ├── job.rs
│       │   │   ├── pipeline.rs
│       │   │   ├── project.rs
│       │   │   ├── library.rs
│       │   │   ├── launchd.rs
│       │   │   ├── logs.rs
│       │   │   └── settings.rs
│       │   ├── state.rs                # Tauri managed state
│       │   └── events.rs               # Tauri event emission (log streaming)
│       └── ui/                         # React frontend
│           ├── package.json
│           ├── vite.config.ts
│           ├── src/
│           │   ├── App.tsx
│           │   ├── main.tsx
│           │   ├── store/              # Zustand state management
│           │   ├── components/         # Reusable UI components
│           │   ├── views/              # Dashboard, Jobs, Pipelines, etc.
│           │   ├── hooks/              # Custom React hooks (Tauri IPC)
│           │   └── lib/                # Utilities, cron parsing, etc.
│           └── index.html
│
├── tests/
│   ├── integration/                    # Cross-crate integration tests
│   │   ├── job_lifecycle.rs
│   │   ├── pipeline_execution.rs
│   │   ├── launchd_sync.rs
│   │   └── project_management.rs
│   └── fixtures/                       # Test YAML configs
│       ├── global_config.yaml
│       ├── project_config.yaml
│       ├── jobs/
│       └── pipelines/
│
└── scripts/
    ├── install.sh                      # Install runner binary + symlink
    └── uninstall.sh                    # Remove all launchd agents + runner
```

### 4.2 Workspace Cargo.toml

```toml
[workspace]
resolver = "2"
members = [
    "crates/cadence-models",
    "crates/cadence-config",
    "crates/cadence-cron",
    "crates/cadence-launchd",
    "crates/cadence-runner",
    "crates/cadence-pipeline",
    "crates/cadence-project",
    "crates/cadence-logger",
    "crates/cadence-notify",
    "crates/cadence-cli",
    "crates/cadence-app",
]

[workspace.package]
version = "1.0.0"
edition = "2021"
authors = ["Jon Hitchcock"]
license = "MIT"
repository = "https://github.com/cNameHitch/cadence"

[workspace.dependencies]
serde = { version = "1", features = ["derive"] }
serde_yaml = "0.9"
serde_json = "1"
chrono = { version = "0.4", features = ["serde"] }
thiserror = "2"
uuid = { version = "1", features = ["v4", "serde"] }
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["json", "env-filter"] }
tokio = { version = "1", features = ["full"] }
clap = { version = "4", features = ["derive"] }
plist = "1"
which = "7"
dirs = "5"
notify = "7"
regex = "1"
```

---

## 5. Crate Specifications

---

### 5.1 cadence-models

**Purpose**: Leaf crate containing all shared type definitions. No business logic. No I/O. Every other crate depends on this. Changes here ripple everywhere, so the types must be stable and well-considered.

**Dependencies**: `serde`, `chrono`, `uuid`, `thiserror` (workspace)

#### 5.1.1 Types

```rust
// ── src/model.rs ──

/// Claude model selection for task execution.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ClaudeModel {
    Sonnet,
    Opus,
    Haiku,
}

impl ClaudeModel {
    /// Returns the CLI flag value passed to `claude --model`
    pub fn cli_value(&self) -> &'static str;

    /// Returns human-readable display name
    pub fn display_name(&self) -> &'static str;
}

impl Default for ClaudeModel {
    fn default() -> Self { ClaudeModel::Sonnet }
}
```

```rust
// ── src/exec.rs ──

/// Execution mode for a job.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ExecMode {
    /// Silent background execution. stdout/stderr captured to log files.
    Headless,
    /// Opens a visible terminal window. User can interact with Claude.
    Terminal,
}

impl Default for ExecMode {
    fn default() -> Self { ExecMode::Headless }
}

/// Supported terminal applications for Terminal execution mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TerminalApp {
    #[serde(rename = "Terminal")]
    Terminal,
    #[serde(rename = "iTerm")]
    ITerm,
    #[serde(rename = "Warp")]
    Warp,
    #[serde(rename = "Ghostty")]
    Ghostty,
}

impl Default for TerminalApp {
    fn default() -> Self { TerminalApp::Terminal }
}

impl TerminalApp {
    /// Returns the macOS application name for osascript
    pub fn app_name(&self) -> &'static str;

    /// Returns the osascript AppleScript template for opening a command
    /// in this terminal. The template contains `{COMMAND}` placeholder.
    pub fn osascript_template(&self) -> &'static str;
}
```

```rust
// ── src/task.rs ──

/// The four task types supported by Cadence.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TaskType {
    Skill,
    Prompt,
    Command,
    Pipeline,
}

/// A reference to a task. How the task is located depends on its type.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum TaskRef {
    /// A Claude Code skill directory.
    /// `ref` is the skill directory name, resolved from project then global.
    Skill {
        #[serde(rename = "ref")]
        skill_ref: String,
        /// Optional config passed as JSON to the skill
        #[serde(default)]
        config: Option<serde_yaml::Value>,
    },

    /// A prompt string or .md file.
    Prompt {
        /// If starts with "./" or "/" → file path. Otherwise → inline prompt string.
        #[serde(rename = "ref")]
        prompt_ref: String,
    },

    /// A shell command or script path.
    Command {
        /// The command string (passed to `bash -c`)
        #[serde(rename = "ref")]
        command_ref: String,
        /// Working directory override (default: project root)
        #[serde(default)]
        working_dir: Option<String>,
        /// Shell to use (default: /bin/bash)
        #[serde(default = "default_shell")]
        shell: String,
    },

    /// A pipeline reference.
    Pipeline {
        #[serde(rename = "ref")]
        pipeline_ref: String,
    },
}

fn default_shell() -> String { "/bin/bash".to_string() }
```

```rust
// ── src/job.rs ──

use chrono::{DateTime, Utc};

/// Complete job definition as stored in {job-id}.job.yaml
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobDefinition {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    pub enabled: bool,
    pub cron: String,
    pub task: TaskRef,

    /// Model override. None = inherit from project/global.
    #[serde(default)]
    pub model: Option<ClaudeModel>,

    /// Execution mode override. None = inherit from project/global.
    #[serde(default)]
    pub mode: Option<ExecMode>,

    #[serde(default = "default_timeout")]
    pub timeout_seconds: u64,
    #[serde(default)]
    pub retry_count: u32,
    #[serde(default = "default_retry_delay")]
    pub retry_delay_seconds: u64,

    #[serde(default)]
    pub notify_on: Vec<NotifyTrigger>,

    #[serde(default)]
    pub output: OutputConfig,
}

fn default_timeout() -> u64 { 120 }
fn default_retry_delay() -> u64 { 30 }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NotifyTrigger {
    Success,
    Failure,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutputConfig {
    #[serde(default = "default_true")]
    pub save_result: bool,
    #[serde(default)]
    pub result_format: ResultFormat,
}

fn default_true() -> bool { true }

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ResultFormat {
    #[default]
    Markdown,
    Json,
    Raw,
}

/// Runtime status of a job execution
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobResult {
    pub job_id: String,
    pub project_id: String,
    pub status: JobStatus,
    pub started_at: DateTime<Utc>,
    pub finished_at: Option<DateTime<Utc>>,
    pub duration_ms: Option<u64>,
    pub exit_code: Option<i32>,
    pub stdout_path: Option<String>,
    pub stderr_path: Option<String>,
    pub result_path: Option<String>,
    pub error_message: Option<String>,
    pub attempt: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum JobStatus {
    Running,
    Success,
    Failed,
    TimedOut,
    Skipped,
}
```

```rust
// ── src/pipeline.rs ──

/// Complete pipeline definition as stored in {pipeline-id}.pipeline.yaml
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineDefinition {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    pub steps: Vec<PipelineStep>,
    #[serde(default)]
    pub on_failure: FailureStrategy,
    #[serde(default)]
    pub output: OutputConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineStep {
    pub id: String,
    pub name: String,

    /// The task type for this step (skill/prompt/command — NOT pipeline)
    #[serde(rename = "type")]
    pub task_type: StepTaskType,

    /// Task reference (skill name, prompt text/path, or command string)
    #[serde(rename = "ref")]
    pub task_ref: String,

    /// Model override for this specific step
    #[serde(default)]
    pub model: Option<ClaudeModel>,

    /// Config (for skills)
    #[serde(default)]
    pub config: Option<serde_yaml::Value>,

    /// Whether to pass this step's stdout to the next step
    #[serde(default)]
    pub pass_output_to_next: bool,
}

/// Pipeline steps cannot be pipelines themselves (no recursion).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum StepTaskType {
    Skill,
    Prompt,
    Command,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FailureStrategy {
    #[default]
    Stop,
    Skip,
    Retry,
}
```

```rust
// ── src/project.rs ──

/// Lightweight project reference stored in projects.yaml
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectRef {
    pub id: String,
    pub name: String,
    pub path: String,
}

/// Notification method
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NotificationMethod {
    #[default]
    Native,
    TerminalNotifier,
    None,
}
```

```rust
// ── src/schedule.rs ──

/// A parsed cron expression with validated fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CronSchedule {
    pub minute: CronField,
    pub hour: CronField,
    pub day_of_month: CronField,
    pub month: CronField,
    pub day_of_week: CronField,
    pub raw: String,
}

/// Individual cron field values.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CronField {
    /// Wildcard: *
    Any,
    /// Specific value: 9
    Value(u32),
    /// Range: 1-5
    Range(u32, u32),
    /// Step: */6
    Step(u32),
    /// List: 1,3,5
    List(Vec<u32>),
}
```

#### 5.1.2 Test Expectations — cadence-models

```
TEST: ClaudeModel serialization roundtrip
  GIVEN: ClaudeModel::Sonnet
  WHEN: serialized to YAML then deserialized
  THEN: produces identical value
  REPEAT: for Opus, Haiku

TEST: ClaudeModel::cli_value correctness
  GIVEN: ClaudeModel::Sonnet
  THEN: cli_value() returns "sonnet"
  GIVEN: ClaudeModel::Opus
  THEN: cli_value() returns "opus"

TEST: TaskRef deserialization — skill variant
  GIVEN YAML:
    type: skill
    ref: code-review
    config:
      branch: main
  THEN: produces TaskRef::Skill { skill_ref: "code-review", config: Some(...) }

TEST: TaskRef deserialization — command variant
  GIVEN YAML:
    type: command
    ref: "cargo test"
  THEN: produces TaskRef::Command { command_ref: "cargo test", shell: "/bin/bash", working_dir: None }

TEST: JobDefinition defaults
  GIVEN: minimal YAML with only required fields
  THEN: timeout_seconds = 120, retry_count = 0, retry_delay = 30, output.save_result = true

TEST: PipelineStep cannot be pipeline type
  GIVEN YAML with step type: "pipeline"
  THEN: deserialization fails (StepTaskType has no Pipeline variant)

TEST: TerminalApp osascript templates
  GIVEN: TerminalApp::ITerm
  THEN: osascript_template() contains "tell application \"iTerm\""
  THEN: osascript_template() contains "{COMMAND}" placeholder
```

---

### 5.2 cadence-config

**Purpose**: Reads, writes, and validates YAML configuration files. Implements the three-level resolution hierarchy: job → project → global. This crate owns all filesystem interaction for configuration.

**Dependencies**: `cadence-models`, `serde`, `serde_yaml`, `thiserror`, `dirs`, `tracing`

#### 5.2.1 Types

```rust
// ── src/global.rs ──

/// ~/.cadence/config.yaml
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GlobalConfig {
    #[serde(default)]
    pub default_model: ClaudeModel,
    #[serde(default)]
    pub default_mode: ExecMode,
    #[serde(default)]
    pub terminal_app: TerminalApp,

    /// Path to Claude Code CLI binary.
    /// None = auto-detect from PATH.
    #[serde(default)]
    pub claude_binary: Option<String>,

    #[serde(default = "default_log_retention")]
    pub log_retention_days: u32,

    #[serde(default = "default_max_concurrent")]
    pub max_concurrent_jobs: u32,

    #[serde(default)]
    pub notification_method: NotificationMethod,

    #[serde(default)]
    pub launchd: LaunchdConfig,
}

fn default_log_retention() -> u32 { 30 }
fn default_max_concurrent() -> u32 { 3 }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LaunchdConfig {
    /// Directory for generated plist files.
    /// Default: ~/Library/LaunchAgents
    #[serde(default = "default_plist_dir")]
    pub plist_dir: String,

    /// Prefix for launchd labels.
    /// Default: "com.cadence"
    #[serde(default = "default_label_prefix")]
    pub label_prefix: String,
}

fn default_plist_dir() -> String { "~/Library/LaunchAgents".to_string() }
fn default_label_prefix() -> String { "com.cadence".to_string() }
```

```rust
// ── src/project.rs ──

/// {project}/.cadence/project.yaml
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectConfig {
    pub name: String,
    pub path: String,
    #[serde(default)]
    pub description: String,

    /// Project-level model override
    #[serde(default)]
    pub default_model: Option<ClaudeModel>,

    /// Project-level execution mode override
    #[serde(default)]
    pub default_mode: Option<ExecMode>,

    /// Environment variables injected into all jobs in this project
    #[serde(default)]
    pub env: HashMap<String, String>,
}
```

#### 5.2.2 Public API

```rust
// ── src/lib.rs ──

/// Load global config from ~/.cadence/config.yaml
/// Creates default config if file doesn't exist.
pub fn load_global_config() -> Result<GlobalConfig, ConfigError>;

/// Save global config to ~/.cadence/config.yaml
pub fn save_global_config(config: &GlobalConfig) -> Result<(), ConfigError>;

/// Load project config from {path}/.cadence/project.yaml
pub fn load_project_config(project_path: &Path) -> Result<ProjectConfig, ConfigError>;

/// Load a job definition from {project}/.cadence/jobs/{job_id}.job.yaml
pub fn load_job(project_path: &Path, job_id: &str) -> Result<JobDefinition, ConfigError>;

/// Save a job definition
pub fn save_job(project_path: &Path, job: &JobDefinition) -> Result<(), ConfigError>;

/// Delete a job definition file
pub fn delete_job(project_path: &Path, job_id: &str) -> Result<(), ConfigError>;

/// List all jobs in a project
pub fn list_jobs(project_path: &Path) -> Result<Vec<JobDefinition>, ConfigError>;

/// Load a pipeline definition
pub fn load_pipeline(project_path: &Path, pipeline_id: &str) -> Result<PipelineDefinition, ConfigError>;

/// Save a pipeline definition
pub fn save_pipeline(project_path: &Path, pipeline: &PipelineDefinition) -> Result<(), ConfigError>;

/// List all pipelines in a project
pub fn list_pipelines(project_path: &Path) -> Result<Vec<PipelineDefinition>, ConfigError>;

/// Load the project registry from ~/.cadence/projects.yaml
pub fn load_project_registry() -> Result<Vec<ProjectRef>, ConfigError>;

/// Save the project registry
pub fn save_project_registry(projects: &[ProjectRef]) -> Result<(), ConfigError>;
```

```rust
// ── src/resolve.rs ──

/// Resolved configuration for a job, with all inheritance applied.
pub struct ResolvedJobConfig {
    pub model: ClaudeModel,
    pub mode: ExecMode,
    pub terminal_app: TerminalApp,
    pub claude_binary: String,
    pub timeout_seconds: u64,
    pub retry_count: u32,
    pub retry_delay_seconds: u64,
    pub notification_method: NotificationMethod,
    pub notify_on: Vec<NotifyTrigger>,
    pub env: HashMap<String, String>,
    pub working_dir: PathBuf,
}

/// Resolve a job's effective configuration by applying the inheritance chain:
/// job overrides → project defaults → global defaults
pub fn resolve_job_config(
    global: &GlobalConfig,
    project: &ProjectConfig,
    job: &JobDefinition,
) -> Result<ResolvedJobConfig, ConfigError>;

/// Locate the Claude CLI binary.
/// 1. Check global config `claude_binary` (manual override)
/// 2. Search PATH for `claude`
/// 3. Check common locations: /usr/local/bin/claude, ~/.npm-global/bin/claude
/// Returns error if not found.
pub fn resolve_claude_binary(config: &GlobalConfig) -> Result<PathBuf, ConfigError>;
```

```rust
// ── src/validate.rs ──

/// Validate a job definition for completeness and correctness.
/// Returns a list of validation errors (empty = valid).
pub fn validate_job(job: &JobDefinition) -> Vec<ValidationError>;

/// Validate a pipeline definition.
pub fn validate_pipeline(pipeline: &PipelineDefinition) -> Vec<ValidationError>;

/// Validate a cron expression string.
pub fn validate_cron(cron: &str) -> Result<(), ValidationError>;

#[derive(Debug, Clone)]
pub struct ValidationError {
    pub field: String,
    pub message: String,
    pub severity: Severity,
}

#[derive(Debug, Clone, Copy)]
pub enum Severity {
    Error,
    Warning,
}
```

#### 5.2.3 Error Type

```rust
#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("Config file not found: {path}")]
    NotFound { path: String },

    #[error("Failed to read config: {source}")]
    ReadError { #[source] source: std::io::Error },

    #[error("Failed to write config: {source}")]
    WriteError { #[source] source: std::io::Error },

    #[error("Invalid YAML in {path}: {source}")]
    ParseError { path: String, #[source] source: serde_yaml::Error },

    #[error("Validation failed: {errors:?}")]
    ValidationFailed { errors: Vec<ValidationError> },

    #[error("Claude CLI not found. Install Claude Code or set claude_binary in config.")]
    ClaudeNotFound,

    #[error("Project not initialized: {path} (no .cadence/ directory)")]
    ProjectNotInitialized { path: String },
}
```

#### 5.2.4 Behavioral Contracts

```
CONTRACT: load_global_config
  IF ~/.cadence/config.yaml exists AND is valid YAML
    THEN returns parsed GlobalConfig
  IF ~/.cadence/config.yaml does NOT exist
    THEN creates ~/.cadence/ directory
    THEN writes default GlobalConfig to config.yaml
    THEN returns default GlobalConfig
  IF file exists but is invalid YAML
    THEN returns ConfigError::ParseError

CONTRACT: resolve_job_config inheritance
  FOR model field:
    IF job.model is Some → use job.model
    ELSE IF project.default_model is Some → use project.default_model
    ELSE → use global.default_model
  SAME PATTERN FOR: mode

CONTRACT: resolve_claude_binary
  IF global.claude_binary is Some AND file exists at that path
    THEN return that path
  ELSE IF `which claude` succeeds
    THEN return discovered path
  ELSE check: /usr/local/bin/claude, ~/.npm-global/bin/claude
    THEN return first existing path
  ELSE return ConfigError::ClaudeNotFound

CONTRACT: validate_cron
  ACCEPTS: standard 5-field cron expressions
  ACCEPTS: */N step syntax in any field
  ACCEPTS: N-M range syntax in any field
  ACCEPTS: comma-separated lists: 1,3,5
  REJECTS: 6+ fields (no seconds field)
  REJECTS: out-of-range values (minute > 59, hour > 23, etc.)
  REJECTS: empty string
  REJECTS: malformed expressions
```

#### 5.2.5 Edge Cases

```
EDGE: config.yaml contains unknown fields
  BEHAVIOR: serde ignores unknown fields (#[serde(deny_unknown_fields)] NOT used)
  RATIONALE: forward compatibility — newer configs should load in older versions

EDGE: project.yaml has absolute path that doesn't match actual location
  BEHAVIOR: project.path is informational; the actual path is derived from
  the directory containing .cadence/project.yaml

EDGE: job YAML references a pipeline that doesn't exist
  BEHAVIOR: validate_job returns Warning, not Error (pipeline may be created later)
  Runner returns error at execution time if pipeline still missing

EDGE: multiple jobs with same ID in a project
  BEHAVIOR: filesystem enforces uniqueness (same filename). list_jobs deduplicates.

EDGE: YAML file is empty
  BEHAVIOR: serde_yaml parses empty string as None/null → ConfigError::ParseError

EDGE: YAML file has only comments
  BEHAVIOR: serde_yaml treats as empty document → ConfigError::ParseError

EDGE: ~/.cadence directory exists but is a file
  BEHAVIOR: ConfigError::WriteError with descriptive message

EDGE: concurrent writes to same config file
  BEHAVIOR: last write wins (no locking in v1). Documented limitation.
```

#### 5.2.6 Test Expectations — cadence-config

```
TEST: Global config roundtrip
  GIVEN: default GlobalConfig
  WHEN: saved to temp dir then loaded
  THEN: all fields match

TEST: Global config creation on first load
  GIVEN: empty temp dir (no config.yaml)
  WHEN: load_global_config() with CADENCE_HOME overridden
  THEN: config.yaml is created
  THEN: returned config has all defaults

TEST: Job resolution — model inheritance
  GIVEN: global.default_model = Sonnet, project.default_model = None, job.model = Some(Opus)
  THEN: resolved model = Opus
  GIVEN: global.default_model = Sonnet, project.default_model = Some(Haiku), job.model = None
  THEN: resolved model = Haiku
  GIVEN: global.default_model = Sonnet, project.default_model = None, job.model = None
  THEN: resolved model = Sonnet

TEST: Claude binary discovery
  GIVEN: global config with claude_binary = Some("/custom/path/claude")
  AND: /custom/path/claude exists
  THEN: resolve_claude_binary returns /custom/path/claude
  GIVEN: global config with claude_binary = None
  AND: claude is on PATH at /usr/local/bin/claude
  THEN: resolve_claude_binary returns /usr/local/bin/claude

TEST: Cron validation
  VALID: "0 9 * * *", "*/15 * * * *", "0 8 * * 1-5", "0 9 1 * *", "30 */6 * * *"
  INVALID: "", "0 9 * *", "0 25 * * *", "60 9 * * *", "0 9 * * 8", "* * * * * *"

TEST: List jobs returns all .job.yaml files
  GIVEN: project with jobs/a.job.yaml and jobs/b.job.yaml
  THEN: list_jobs returns 2 jobs with correct IDs

TEST: Unknown YAML fields are ignored
  GIVEN: job YAML with extra field "future_feature: true"
  WHEN: loaded
  THEN: no error, field is silently ignored
```

---

### 5.3 cadence-cron

**Purpose**: Parse cron expressions, calculate next run times, and generate human-readable schedule descriptions. Pure logic — no I/O, no side effects.

**Dependencies**: `cadence-models` (for CronSchedule, CronField), `chrono`, `thiserror`

#### 5.3.1 Public API

```rust
// ── src/parser.rs ──

/// Parse a 5-field cron expression string into a CronSchedule.
pub fn parse(expr: &str) -> Result<CronSchedule, CronError>;

// ── src/matcher.rs ──

/// Check if a given datetime matches a cron schedule.
pub fn matches(schedule: &CronSchedule, dt: &DateTime<Utc>) -> bool;

// ── src/next.rs ──

/// Calculate the next N datetimes that match the schedule, starting from `after`.
/// Searches up to `max_iterations` minutes ahead (default: 527040 = 1 year).
pub fn next_runs(
    schedule: &CronSchedule,
    after: &DateTime<Utc>,
    count: usize,
) -> Vec<DateTime<Utc>>;

/// Calculate just the next single run time.
pub fn next_run(schedule: &CronSchedule, after: &DateTime<Utc>) -> Option<DateTime<Utc>>;

// ── src/human.rs ──

/// Generate a human-readable description of a cron schedule.
/// Examples: "Weekdays at 8:00", "Every 6 hours", "Monday at 9:00"
pub fn describe(schedule: &CronSchedule) -> String;

/// Generate a short label suitable for UI badges.
/// Examples: "Weekdays 8:00", "Every 6h", "Mon 9:00"
pub fn short_label(schedule: &CronSchedule) -> String;
```

#### 5.3.2 Error Type

```rust
#[derive(Debug, thiserror::Error)]
pub enum CronError {
    #[error("Expected 5 fields, got {count}: \"{expr}\"")]
    WrongFieldCount { expr: String, count: usize },

    #[error("Invalid value in {field} field: {value} (expected {min}-{max})")]
    OutOfRange { field: &'static str, value: u32, min: u32, max: u32 },

    #[error("Failed to parse {field} field: \"{raw}\"")]
    ParseField { field: &'static str, raw: String },

    #[error("Empty cron expression")]
    Empty,
}
```

#### 5.3.3 Behavioral Contracts

```
CONTRACT: parse
  INPUT: "0 9 * * 1-5"
  OUTPUT: CronSchedule {
    minute: Value(0),
    hour: Value(9),
    day_of_month: Any,
    month: Any,
    day_of_week: Range(1, 5),
    raw: "0 9 * * 1-5",
  }

  INPUT: "*/15 * * * *"
  OUTPUT: CronSchedule {
    minute: Step(15),
    hour: Any,
    day_of_month: Any,
    month: Any,
    day_of_week: Any,
  }

  INPUT: "0 9,12,18 * * *"
  OUTPUT: CronSchedule {
    minute: Value(0),
    hour: List([9, 12, 18]),
    ...
  }

CONTRACT: matches
  GIVEN: schedule "0 9 * * 1-5" and datetime Monday 9:00 UTC
  THEN: returns true
  GIVEN: schedule "0 9 * * 1-5" and datetime Saturday 9:00 UTC
  THEN: returns false
  GIVEN: schedule "*/15 * * * *" and datetime at :00, :15, :30, :45
  THEN: returns true for all four
  GIVEN: schedule "*/15 * * * *" and datetime at :07
  THEN: returns false

CONTRACT: next_runs
  GIVEN: schedule "0 9 * * *" and after = Monday 10:00 UTC, count = 3
  THEN: returns [Tuesday 9:00, Wednesday 9:00, Thursday 9:00]
  GIVEN: schedule "0 9 * * 1" and after = Tuesday 10:00 UTC, count = 2
  THEN: returns [next Monday 9:00, Monday after that 9:00]
  GIVEN: count = 0
  THEN: returns empty vec

CONTRACT: describe
  "0 9 * * *"     → "Daily at 9:00"
  "0 9 * * 1-5"   → "Weekdays at 9:00"
  "0 9 * * 1"     → "Monday at 9:00"
  "*/15 * * * *"  → "Every 15 minutes"
  "0 */6 * * *"   → "Every 6 hours"
  "0 9 1 * *"     → "1st of every month at 9:00"
  "30 14 * * 0,6" → "Weekends at 14:30"
```

#### 5.3.4 Edge Cases

```
EDGE: Step values that don't divide evenly
  INPUT: "*/7 * * * *" (every 7 minutes)
  BEHAVIOR: matches at :00, :07, :14, :21, :28, :35, :42, :49, :56
  NOTE: does NOT match :63 (wraps to next hour at :00)

EDGE: Day-of-week 0 vs 7 (both mean Sunday)
  BEHAVIOR: accept both, normalize to 0 internally

EDGE: Day-of-month 31 in a 30-day month
  BEHAVIOR: skip that month (February 31st never fires)

EDGE: Range with reversed bounds "5-1"
  BEHAVIOR: CronError::ParseField (ranges must be ascending)

EDGE: Empty list field "0 9 * * ,"
  BEHAVIOR: CronError::ParseField

EDGE: next_runs with schedule that can never match (e.g., Feb 30)
  BEHAVIOR: returns empty vec after max_iterations
```

#### 5.3.5 Test Expectations — cadence-cron

```
TEST: Parse all preset expressions
  FOR EACH preset in: "0 * * * *", "0 */6 * * *", "0 9 * * *",
                       "0 8 * * 1-5", "0 9 * * 1", "0 9 1 * *"
    THEN parse succeeds and describe produces non-empty string

TEST: Roundtrip: parse then describe then parse again
  Given any valid cron expression
  parse → describe → (verify description is human-readable)

TEST: next_run advances correctly across midnight
  GIVEN: "30 23 * * *" and after = 23:45
  THEN: next_run is tomorrow at 23:30

TEST: next_run advances correctly across month boundary
  GIVEN: "0 9 1 * *" and after = March 2 10:00
  THEN: next_run is April 1 09:00

TEST: matches is consistent with next_runs
  GIVEN: any schedule and next_runs returns [t1, t2, t3]
  THEN: matches(schedule, t1) = true
  THEN: matches(schedule, t1 - 1min) = false
```

---

### 5.4 cadence-launchd

**Purpose**: Generate macOS LaunchAgent plist files from job configurations and manage the launchd lifecycle (load, unload, start, status, sync). This is the bridge between Cadence YAML world and the macOS scheduling system.

**Dependencies**: `cadence-models`, `cadence-config`, `cadence-cron`, `plist`, `thiserror`, `tracing`

#### 5.4.1 Public API

```rust
// ── src/plist.rs ──

/// Generate a plist XML string for a job.
pub fn generate_plist(
    job: &JobDefinition,
    project_path: &Path,
    runner_binary: &Path,
    config: &LaunchdConfig,
) -> Result<String, LaunchdError>;

/// Write a plist file to the configured plist directory.
/// Returns the path to the written file.
pub fn write_plist(
    job: &JobDefinition,
    project_path: &Path,
    runner_binary: &Path,
    config: &LaunchdConfig,
) -> Result<PathBuf, LaunchdError>;

/// Generate the launchd label for a job.
/// Format: {prefix}.{project_id}.{job_id}
pub fn label_for_job(prefix: &str, project_id: &str, job_id: &str) -> String;
```

```rust
// ── src/calendar.rs ──

/// Convert a CronSchedule into one or more StartCalendarInterval dicts.
///
/// Complex cron expressions may require multiple calendar intervals:
/// "0 */6 * * *" → 4 intervals (hours 0, 6, 12, 18)
/// "0 8 * * 1-5" → 5 intervals (one per weekday)
///
/// Returns None if the schedule is too complex for StartCalendarInterval,
/// in which case StartInterval should be used with runner-side cron matching.
pub fn cron_to_calendar_intervals(
    schedule: &CronSchedule,
) -> Option<Vec<CalendarInterval>>;

/// A single StartCalendarInterval entry.
pub struct CalendarInterval {
    pub minute: Option<u32>,
    pub hour: Option<u32>,
    pub day: Option<u32>,
    pub month: Option<u32>,
    pub weekday: Option<u32>,
}
```

```rust
// ── src/lifecycle.rs ──

/// Load a plist into launchd (equivalent to `launchctl load`).
pub fn load_agent(plist_path: &Path) -> Result<(), LaunchdError>;

/// Unload a plist from launchd (equivalent to `launchctl unload`).
pub fn unload_agent(plist_path: &Path) -> Result<(), LaunchdError>;

/// Trigger immediate execution of a loaded agent (equivalent to `launchctl start`).
pub fn start_agent(label: &str) -> Result<(), LaunchdError>;

/// Remove a plist file and unload it from launchd.
pub fn remove_agent(plist_path: &Path) -> Result<(), LaunchdError>;
```

```rust
// ── src/status.rs ──

/// Query launchd for the status of all Cadence agents.
pub fn list_agents(label_prefix: &str) -> Result<Vec<AgentStatus>, LaunchdError>;

/// Query status of a specific agent.
pub fn agent_status(label: &str) -> Result<AgentStatus, LaunchdError>;

pub struct AgentStatus {
    pub label: String,
    pub pid: Option<u32>,
    pub last_exit_status: Option<i32>,
    pub loaded: bool,
}
```

```rust
// ── src/sync.rs ──

/// Full synchronization: reconcile all plist files with all enabled jobs
/// across all registered projects.
///
/// 1. Enumerate all enabled jobs across all projects
/// 2. Generate expected plists
/// 3. Compare with existing plists in plist_dir
/// 4. Create missing plists and load them
/// 5. Update changed plists (unload → write → load)
/// 6. Remove plists for disabled/deleted jobs (unload → delete)
///
/// Returns a summary of actions taken.
pub fn sync_all(
    global_config: &GlobalConfig,
    projects: &[ProjectRef],
    runner_binary: &Path,
) -> Result<SyncResult, LaunchdError>;

pub struct SyncResult {
    pub created: Vec<String>,    // job labels
    pub updated: Vec<String>,
    pub removed: Vec<String>,
    pub unchanged: Vec<String>,
    pub errors: Vec<(String, LaunchdError)>,
}
```

#### 5.4.2 Behavioral Contracts

```
CONTRACT: generate_plist
  PRODUCES valid Apple plist XML containing:
    - Label: com.cadence.{project_id}.{job_id}
    - ProgramArguments: [runner_binary, "--project", project_path, "--job", job_id]
    - StartCalendarInterval: translated from cron expression
    - StandardOutPath: {project}/.cadence/logs/{job_id}/launchd.stdout.log
    - StandardErrorPath: {project}/.cadence/logs/{job_id}/launchd.stderr.log
    - WorkingDirectory: project_path
    - EnvironmentVariables: from project config
    - RunAtLoad: false
    - Nice: 5 (lower priority than interactive processes)

CONTRACT: cron_to_calendar_intervals
  "0 9 * * *"     → [{ minute: 0, hour: 9 }]                    (1 interval)
  "0 9 * * 1-5"   → [{ m:0,h:9,w:1 }, ..., { m:0,h:9,w:5 }]   (5 intervals)
  "0 */6 * * *"   → [{ m:0,h:0 }, { m:0,h:6 }, ...]            (4 intervals)
  "*/15 * * * *"  → [{ m:0 }, { m:15 }, { m:30 }, { m:45 }]     (4 intervals)
  "0 9,18 * * *"  → [{ m:0,h:9 }, { m:0,h:18 }]                (2 intervals)
  Complex expression with >20 intervals → returns None (use StartInterval fallback)

CONTRACT: sync_all
  IDEMPOTENT: running sync_all twice with no changes produces SyncResult with
  all jobs in `unchanged` and empty created/updated/removed lists.

CONTRACT: load_agent / unload_agent
  CALLS: launchctl via std::process::Command
  ON SUCCESS: returns Ok(())
  ON FAILURE: returns LaunchdError with stderr content from launchctl
```

#### 5.4.3 Edge Cases

```
EDGE: Cron expression too complex for StartCalendarInterval
  EXAMPLE: "1-30/2 */3 1,15 * 1-5" (odd minutes, every 3 hours, 1st/15th, weekdays)
  BEHAVIOR: cron_to_calendar_intervals returns None
  FALLBACK: plist uses StartInterval = 60 (run every minute), runner checks cron match

EDGE: Plist already loaded when load_agent called
  BEHAVIOR: launchctl returns error → LaunchdError::AlreadyLoaded
  sync_all handles this by unloading first

EDGE: Runner binary doesn't exist at specified path
  BEHAVIOR: plist generation succeeds (path is just a string),
  but launchd will fail to execute → job error logged by launchd

EDGE: Plist directory doesn't exist
  BEHAVIOR: write_plist creates directory recursively

EDGE: User doesn't have write permission to ~/Library/LaunchAgents
  BEHAVIOR: LaunchdError::PermissionDenied

EDGE: launchctl not available (shouldn't happen on macOS)
  BEHAVIOR: LaunchdError::LaunchctlNotFound

EDGE: sync_all called with no projects registered
  BEHAVIOR: removes all existing cadence plists, returns SyncResult with empty created/updated

EDGE: Tilde (~) in plist paths
  BEHAVIOR: expand_tilde() converts ~ to actual home directory in all paths written to plists.
  launchd does NOT expand ~ in plist paths — all paths must be absolute.
```

#### 5.4.4 Test Expectations — cadence-launchd

```
TEST: Plist generation produces valid XML
  GIVEN: a JobDefinition with cron "0 9 * * 1-5"
  WHEN: generate_plist called
  THEN: output parses as valid plist
  THEN: Label matches expected format
  THEN: ProgramArguments contains runner path, --project, --job flags
  THEN: StartCalendarInterval has 5 entries (one per weekday)

TEST: Calendar interval translation — simple daily
  GIVEN: CronSchedule for "0 9 * * *"
  THEN: produces 1 interval with minute=0, hour=9

TEST: Calendar interval translation — step expansion
  GIVEN: CronSchedule for "0 */6 * * *"
  THEN: produces 4 intervals at hours 0, 6, 12, 18

TEST: Calendar interval translation — too complex
  GIVEN: CronSchedule that would produce >20 intervals
  THEN: returns None

TEST: All paths in plist are absolute (no ~)
  GIVEN: project_path = "~/projects/gitr"
  WHEN: generate_plist called
  THEN: no path in output contains "~"

TEST: sync_all idempotency
  GIVEN: a set of jobs and a first sync_all run
  WHEN: sync_all called again with no changes
  THEN: SyncResult.created is empty
  THEN: SyncResult.updated is empty
  THEN: SyncResult.removed is empty

TEST: sync_all removes orphaned plists
  GIVEN: a plist exists for job "old-job" that no longer has a .job.yaml
  WHEN: sync_all runs
  THEN: old-job appears in SyncResult.removed
```

---

### 5.5 cadence-runner

**Purpose**: Standalone binary invoked by launchd to execute a single job. This is the data plane — it reads config, executes the task, captures output, handles retries, and sends notifications. It must be reliable, fast to start, and produce useful logs even when things fail.

**Dependencies**: `cadence-config`, `cadence-models`, `cadence-project`, `cadence-pipeline`, `cadence-logger`, `cadence-notify`, `tokio`, `tracing`

**Binary name**: `cadence-runner`

#### 5.5.1 CLI Interface

```
cadence-runner --project <PATH> --job <JOB_ID> [--interactive]

FLAGS:
  --project <PATH>    Absolute path to project directory
  --job <JOB_ID>      Job ID (matches {job_id}.job.yaml)
  --interactive       Terminal mode: don't redirect stdout/stderr to files
  --dry-run           Resolve config and print what would execute, but don't run
  --verbose           Increase log verbosity
```

#### 5.5.2 Execution Flow

```rust
// ── src/execute.rs ──

/// Main execution entry point. Called from main.rs after argument parsing.
pub async fn execute_job(args: &RunnerArgs) -> Result<JobResult, RunnerError> {
    // 1. Load configs
    // 2. Resolve effective config (job → project → global)
    // 3. Resolve Claude binary path
    // 4. Dispatch by task type
    // 5. Handle timeout
    // 6. Capture output
    // 7. Retry on failure
    // 8. Write result
    // 9. Send notification
    // 10. Return result
}
```

```rust
// ── src/skill.rs ──

/// Execute a Claude Code skill.
///
/// Resolves skill directory path (project → global), then invokes:
///   claude --skill {path} --model {model} --print
///
/// If skill has config, writes temp JSON file and passes --config flag.
pub async fn execute_skill(
    skill_ref: &str,
    config: Option<&serde_yaml::Value>,
    resolved: &ResolvedJobConfig,
    project_path: &Path,
) -> Result<TaskOutput, RunnerError>;
```

```rust
// ── src/prompt.rs ──

/// Execute a prompt task.
///
/// If prompt_ref starts with "./" or "/" → read file contents as prompt.
/// Otherwise → use prompt_ref directly as the prompt string.
///
/// Invokes: claude -p "{prompt}" --model {model} --output-format {format}
pub async fn execute_prompt(
    prompt_ref: &str,
    resolved: &ResolvedJobConfig,
    project_path: &Path,
    stdin_input: Option<&str>,
) -> Result<TaskOutput, RunnerError>;
```

```rust
// ── src/command.rs ──

/// Execute a shell command.
///
/// Invokes: {shell} -c "{command}"
/// Working directory: command.working_dir or project root.
/// stdin: receives piped input if provided (pipeline chaining).
pub async fn execute_command(
    command_ref: &str,
    shell: &str,
    working_dir: &Path,
    env: &HashMap<String, String>,
    stdin_input: Option<&str>,
) -> Result<TaskOutput, RunnerError>;
```

```rust
// ── src/terminal.rs ──

/// Execute a job in a visible terminal window.
///
/// Uses osascript to tell the configured terminal app to open a new
/// window/tab and run the command string.
///
/// In terminal mode:
///   - Skills run WITHOUT --print (full interactive Claude session)
///   - stdout/stderr are NOT captured (user sees them live)
///   - The runner returns immediately after spawning the terminal command
///   - Result status is "launched" (not "success" or "failed")
pub async fn execute_in_terminal(
    command: &str,
    terminal_app: &TerminalApp,
) -> Result<TaskOutput, RunnerError>;
```

```rust
// ── src/claude.rs ──

/// Wrapper for invoking the Claude Code CLI.
pub struct ClaudeInvocation {
    pub binary: PathBuf,
    pub model: ClaudeModel,
    pub args: Vec<String>,
    pub working_dir: PathBuf,
    pub env: HashMap<String, String>,
    pub stdin: Option<String>,
    pub timeout: Duration,
}

impl ClaudeInvocation {
    /// Execute the invocation and return captured output.
    pub async fn run(&self) -> Result<TaskOutput, RunnerError>;
}

/// Output from a task execution.
pub struct TaskOutput {
    pub stdout: String,
    pub stderr: String,
    pub exit_code: i32,
    pub duration: Duration,
}
```

```rust
// ── src/retry.rs ──

/// Execute a task with retry logic.
///
/// On failure: wait retry_delay_seconds, then retry.
/// Repeats up to retry_count times.
/// Logs each attempt with attempt number.
/// Returns the result of the last attempt.
pub async fn with_retry<F, Fut>(
    retry_count: u32,
    retry_delay: Duration,
    job_id: &str,
    f: F,
) -> Result<TaskOutput, RunnerError>
where
    F: Fn(u32) -> Fut,
    Fut: Future<Output = Result<TaskOutput, RunnerError>>;
```

#### 5.5.3 Error Type

```rust
#[derive(Debug, thiserror::Error)]
pub enum RunnerError {
    #[error("Configuration error: {0}")]
    Config(#[from] ConfigError),

    #[error("Claude CLI execution failed: {message}\nstderr: {stderr}")]
    ClaudeExecFailed { message: String, stderr: String, exit_code: i32 },

    #[error("Command execution failed: {message}\nstderr: {stderr}")]
    CommandExecFailed { message: String, stderr: String, exit_code: i32 },

    #[error("Task timed out after {seconds}s")]
    Timeout { seconds: u64 },

    #[error("Skill not found: {skill_ref} (searched project and global)")]
    SkillNotFound { skill_ref: String },

    #[error("Prompt file not found: {path}")]
    PromptFileNotFound { path: String },

    #[error("Pipeline error: {0}")]
    Pipeline(#[from] PipelineError),

    #[error("Terminal spawn failed: {message}")]
    TerminalSpawnFailed { message: String },

    #[error("Failed to write output: {0}")]
    OutputWrite(#[from] std::io::Error),
}
```

#### 5.5.4 Behavioral Contracts

```
CONTRACT: execute_job main flow
  1. ALWAYS loads global config, project config, and job config
  2. ALWAYS resolves effective config via inheritance chain
  3. ALWAYS verifies Claude binary exists (for skill/prompt tasks)
  4. Dispatches to skill/prompt/command/pipeline executor
  5. On headless mode: captures stdout+stderr to timestamped log files
  6. On terminal mode: spawns terminal window, returns immediately
  7. On success: writes result file if output.save_result is true
  8. On failure: retries up to retry_count times with retry_delay
  9. After final attempt: sends notification if configured
  10. ALWAYS writes a JobResult YAML to .cadence/logs/{job_id}/last_result.yaml
  11. Exit code 0 on success, 1 on failure

CONTRACT: execute_skill
  1. Resolve skill directory: {project}/.cadence/skills/{ref}/ → ~/.cadence/global/skills/{ref}/
  2. Verify PROMPT.md exists in skill directory
  3. If config provided: write temp .json file, pass --config flag
  4. Invoke claude with: --skill {dir} --model {model} --print
  5. Capture stdout as result
  6. On exit code != 0: return RunnerError::ClaudeExecFailed

CONTRACT: execute_prompt
  1. If prompt_ref starts with "./" → resolve relative to project root
  2. If prompt_ref starts with "/" → use as absolute path
  3. Otherwise → use prompt_ref as inline prompt string
  4. If file path: read file contents, use as prompt
  5. Invoke claude with: -p "{prompt}" --model {model}
  6. If stdin_input provided: pipe to claude's stdin

CONTRACT: execute_command
  1. Invoke: {shell} -c "{command_ref}"
  2. Set working directory to working_dir or project root
  3. Inject env vars from resolved config
  4. If stdin_input provided: pipe to command's stdin
  5. Capture stdout + stderr separately
  6. Return exit code from the shell

CONTRACT: execute_in_terminal
  1. Build the full command string to execute
  2. Look up osascript template for configured terminal app
  3. Replace {COMMAND} placeholder with the command string
  4. Execute osascript
  5. Return immediately (do not wait for terminal command to finish)
  6. TaskOutput has stdout = "", exit_code = 0 (launched, not completed)
```

#### 5.5.5 Edge Cases

```
EDGE: Claude CLI requires authentication
  BEHAVIOR: Claude returns exit code 1 with auth error in stderr
  → RunnerError::ClaudeExecFailed with auth-related message
  → Notification sent: "Job failed: Claude CLI authentication required"

EDGE: Skill directory exists but has no PROMPT.md
  BEHAVIOR: RunnerError::SkillNotFound (skill dir without PROMPT.md is invalid)

EDGE: Prompt file is empty
  BEHAVIOR: Execute with empty prompt string — Claude will return an error
  → RunnerError::ClaudeExecFailed

EDGE: Command contains shell metacharacters
  BEHAVIOR: Passed directly to bash -c, so metacharacters are interpreted
  This is intentional — users write shell commands.

EDGE: Timeout fires during retry wait
  BEHAVIOR: Timeout applies to each individual attempt, not the total.
  A job with timeout=30s and retry_count=3 could take up to 120s total.

EDGE: Runner invoked with non-existent project path
  BEHAVIOR: ConfigError::ProjectNotInitialized → exit code 1

EDGE: Runner invoked with non-existent job ID
  BEHAVIOR: ConfigError::NotFound → exit code 1

EDGE: Terminal app not installed
  BEHAVIOR: osascript fails → RunnerError::TerminalSpawnFailed
  Logged with message suggesting user check terminal_app setting

EDGE: Runner invoked without launchd (manual execution)
  BEHAVIOR: works identically — runner doesn't know or care who invoked it

EDGE: Two launchd-triggered instances of same job overlap
  BEHAVIOR: both run independently. launchd can be configured with
  KeepAlive=false (default) to prevent overlap, but Cadence doesn't
  enforce this in v1. Logged as a warning if detected via PID file.

EDGE: stdout/stderr log directory doesn't exist
  BEHAVIOR: runner creates it recursively before writing
```

#### 5.5.6 Test Expectations — cadence-runner

```
TEST: execute_command captures stdout and stderr separately
  GIVEN: command "echo hello && echo error >&2"
  THEN: stdout = "hello\n", stderr = "error\n", exit_code = 0

TEST: execute_command respects working directory
  GIVEN: command "pwd" with working_dir = /tmp
  THEN: stdout contains "/tmp"

TEST: execute_command passes environment variables
  GIVEN: command "echo $MY_VAR" with env { MY_VAR: "hello" }
  THEN: stdout = "hello\n"

TEST: execute_command stdin piping
  GIVEN: command "cat" with stdin_input = "piped data"
  THEN: stdout = "piped data"

TEST: timeout enforcement
  GIVEN: command "sleep 60" with timeout = 1 second
  THEN: returns RunnerError::Timeout { seconds: 1 }
  THEN: process is killed

TEST: retry logic
  GIVEN: a task that fails twice then succeeds, retry_count = 3
  THEN: executes 3 times total
  THEN: returns success

TEST: retry exhaustion
  GIVEN: a task that always fails, retry_count = 2
  THEN: executes 3 times total (1 original + 2 retries)
  THEN: returns the error from the last attempt

TEST: prompt file resolution
  GIVEN: prompt_ref = "./prompts/summarize.md" and project at /home/user/project
  THEN: reads /home/user/project/prompts/summarize.md

TEST: prompt inline
  GIVEN: prompt_ref = "Summarize the following code"
  THEN: passes string directly to claude -p (no file read)

TEST: skill resolution order
  GIVEN: skill "code-review" exists in both project and global
  THEN: project skill is used (project takes precedence)

TEST: skill fallback to global
  GIVEN: skill "code-review" exists only in global
  THEN: global skill is used

TEST: dry-run mode
  GIVEN: --dry-run flag
  THEN: prints resolved config and command that would execute
  THEN: does NOT actually execute anything
  THEN: exits with code 0
```

---

### 5.6 cadence-pipeline

**Purpose**: Sequential multi-step execution engine with output chaining between steps. Handles template variable substitution, per-step model selection, and failure strategies.

**Dependencies**: `cadence-config`, `cadence-models`, `cadence-logger`, `thiserror`, `tracing`

#### 5.6.1 Public API

```rust
// ── src/executor.rs ──

/// Execute a pipeline sequentially.
///
/// Returns the combined result of all steps, including per-step outputs
/// and the overall pipeline status.
pub async fn execute_pipeline(
    pipeline: &PipelineDefinition,
    resolved: &ResolvedJobConfig,
    project_path: &Path,
    task_executor: &dyn TaskExecutor,
) -> Result<PipelineResult, PipelineError>;

/// Trait for executing individual tasks (skill/prompt/command).
/// Implemented by the runner to inject its execution capabilities.
pub trait TaskExecutor: Send + Sync {
    async fn execute_skill(
        &self, skill_ref: &str, config: Option<&serde_yaml::Value>,
        model: &ClaudeModel, project_path: &Path, stdin: Option<&str>,
    ) -> Result<TaskOutput, RunnerError>;

    async fn execute_prompt(
        &self, prompt_ref: &str, model: &ClaudeModel,
        project_path: &Path, stdin: Option<&str>,
    ) -> Result<TaskOutput, RunnerError>;

    async fn execute_command(
        &self, command_ref: &str, shell: &str, working_dir: &Path,
        env: &HashMap<String, String>, stdin: Option<&str>,
    ) -> Result<TaskOutput, RunnerError>;
}

/// Result of a complete pipeline execution.
pub struct PipelineResult {
    pub pipeline_id: String,
    pub status: PipelineStatus,
    pub steps: Vec<StepResult>,
    pub total_duration: Duration,
}

pub struct StepResult {
    pub step_id: String,
    pub step_name: String,
    pub status: JobStatus,
    pub output: Option<TaskOutput>,
    pub error: Option<String>,
    pub duration: Duration,
}

pub enum PipelineStatus {
    AllSucceeded,
    PartialFailure { failed_step: String },
    Failed { failed_step: String },
}
```

```rust
// ── src/chain.rs ──

/// Manages output chaining between pipeline steps.
///
/// When step N has pass_output_to_next = true, its stdout is stored
/// and made available to step N+1 via stdin piping (for commands)
/// or template substitution (for prompts).
pub struct OutputChain {
    outputs: HashMap<String, String>,  // step_id → stdout
}

impl OutputChain {
    pub fn new() -> Self;
    pub fn store(&mut self, step_id: &str, output: &str);
    pub fn get(&self, step_id: &str) -> Option<&str>;
    pub fn all(&self) -> &HashMap<String, String>;
}
```

```rust
// ── src/template.rs ──

/// Substitute {step-id.output} variables in a prompt template
/// with actual captured output from previous steps.
///
/// Template syntax:
///   {step-1.output}  → replaced with stdout from step with id "step-1"
///   {s1.output}      → replaced with stdout from step with id "s1"
///
/// Unresolved variables are left as-is (not an error) with a warning logged.
pub fn substitute(template: &str, chain: &OutputChain) -> String;
```

```rust
// ── src/strategy.rs ──

/// Apply failure strategy when a pipeline step fails.
pub enum StrategyAction {
    /// Halt the pipeline immediately
    StopPipeline,
    /// Skip the failed step, continue with next
    SkipStep,
    /// Retry the failed step
    RetryStep { max_attempts: u32 },
}

pub fn resolve_strategy(strategy: &FailureStrategy) -> StrategyAction;
```

#### 5.6.2 Behavioral Contracts

```
CONTRACT: execute_pipeline
  1. Iterate steps in definition order (steps[0], steps[1], ...)
  2. For each step:
     a. Determine model: step.model → job.model → project → global
     b. If previous step had pass_output_to_next = true:
        - For commands: pipe previous stdout as stdin
        - For prompts: run template substitution on prompt_ref
        - For skills: write previous output to temp file, add to config
     c. Execute the step via TaskExecutor
     d. Store output in OutputChain
  3. On step failure:
     - Stop: halt immediately, return PartialFailure
     - Skip: log warning, continue to next step (stdin chain is broken)
     - Retry: retry step up to pipeline-level retry count, then stop if still failing
  4. On all steps success: return AllSucceeded
  5. Combined result includes all step outputs for result file generation

CONTRACT: substitute
  INPUT: "Results:\n{s1.output}\n\nSpecs:\n{s2.output}"
  WITH chain containing: s1 → "3 PRs reviewed", s2 → "5 specs found"
  OUTPUT: "Results:\n3 PRs reviewed\n\nSpecs:\n5 specs found"

  INPUT: "Text with {unknown.output}"
  WITH chain NOT containing "unknown"
  OUTPUT: "Text with {unknown.output}" (unchanged, warning logged)

CONTRACT: output chaining semantics
  - Commands: previous output piped via stdin (echo "prev" | bash -c "cmd")
  - Prompts: {step-id.output} variables substituted in prompt text
  - Skills: previous output written to temp file, path added to config as "_stdin_file"
```

#### 5.6.3 Edge Cases

```
EDGE: Pipeline with 0 steps
  BEHAVIOR: returns AllSucceeded immediately (vacuous truth)

EDGE: Pipeline with 1 step
  BEHAVIOR: executes single step, no chaining needed

EDGE: Step output is very large (>10MB)
  BEHAVIOR: stored in memory in v1 (documented limitation)
  Future: stream to temp file for large outputs

EDGE: Template variable in non-prompt step
  BEHAVIOR: ignored — only prompts get template substitution

EDGE: Circular reference in template (shouldn't happen since sequential)
  BEHAVIOR: impossible by design — steps only reference previous steps' outputs

EDGE: Skip strategy breaks output chain
  GIVEN: steps [A, B, C] where B fails and strategy = skip
  THEN: C does not receive B's output (chain is broken)
  THEN: if C's prompt references {B.output}, it's left as-is with warning

EDGE: Step timeout independent of pipeline
  BEHAVIOR: each step inherits the job's timeout, not cumulative
  Pipeline with 3 steps and 60s timeout → each step gets 60s

EDGE: All steps fail with Skip strategy
  BEHAVIOR: returns PartialFailure with last failed step
```

#### 5.6.4 Test Expectations — cadence-pipeline

```
TEST: Simple 3-step pipeline all succeed
  GIVEN: pipeline with steps [cmd "echo a", cmd "echo b", cmd "echo c"]
  THEN: all three execute in order
  THEN: PipelineStatus::AllSucceeded

TEST: Output chaining between steps
  GIVEN: step 1 = cmd "echo hello" (pass_output = true)
  GIVEN: step 2 = cmd "cat" (receives stdin)
  THEN: step 2 stdout = "hello\n"

TEST: Template substitution in prompt step
  GIVEN: step 1 (id: "s1") = cmd "echo data" (pass_output = true)
  GIVEN: step 2 = prompt "Process: {s1.output}"
  THEN: prompt passed to Claude = "Process: data\n"

TEST: Stop strategy halts on failure
  GIVEN: steps [succeed, fail, succeed] with strategy = stop
  THEN: step 3 never executes
  THEN: PipelineStatus::Failed { failed_step: step 2 id }

TEST: Skip strategy continues past failure
  GIVEN: steps [succeed, fail, succeed] with strategy = skip
  THEN: step 3 executes
  THEN: PipelineStatus::PartialFailure

TEST: Per-step model selection
  GIVEN: step 1 model = haiku, step 2 model = opus
  THEN: TaskExecutor receives correct model for each step

TEST: Empty pipeline
  GIVEN: pipeline with steps = []
  THEN: PipelineStatus::AllSucceeded, 0 step results
```

---

### 5.7 cadence-project

**Purpose**: Project discovery, initialization, and task reference resolution. Manages the project registry and provides methods to enumerate skills, prompts, and commands within a project and globally.

**Dependencies**: `cadence-config`, `cadence-models`, `thiserror`, `tracing`

#### 5.7.1 Public API

```rust
// ── src/registry.rs ──

/// Add a project to the global registry.
/// Verifies the path contains a .cadence/ directory (or creates one via init).
pub fn register_project(path: &Path) -> Result<ProjectRef, ProjectError>;

/// Remove a project from the registry (does NOT delete .cadence/ directory).
pub fn unregister_project(project_id: &str) -> Result<(), ProjectError>;

/// List all registered projects.
pub fn list_projects() -> Result<Vec<ProjectRef>, ProjectError>;

// ── src/init.rs ──

/// Initialize a .cadence/ directory in the given path.
/// Creates: project.yaml, jobs/, pipelines/, skills/, prompts/, commands/,
/// logs/, results/ directories.
/// Does NOT overwrite existing files.
pub fn init_project(path: &Path, name: &str) -> Result<(), ProjectError>;

// ── src/discover.rs ──

/// Check if a directory contains a .cadence/ project.
pub fn is_cadence_project(path: &Path) -> bool;

// ── src/library.rs ──

/// Enumerate all skills in a project (local + global).
pub fn list_skills(project_path: &Path) -> Result<Vec<LibraryItem>, ProjectError>;

/// Enumerate all prompts in a project (local + global).
pub fn list_prompts(project_path: &Path) -> Result<Vec<LibraryItem>, ProjectError>;

/// Enumerate all commands in a project (local + global).
pub fn list_commands(project_path: &Path) -> Result<Vec<LibraryItem>, ProjectError>;

/// Enumerate all templates from global library.
pub fn list_templates() -> Result<Vec<LibraryItem>, ProjectError>;

pub struct LibraryItem {
    pub id: String,
    pub name: String,
    pub item_type: TaskType,
    pub scope: LibraryScope,
    pub path: PathBuf,
    pub description: Option<String>,
}

pub enum LibraryScope {
    Project,
    Global,
}

// ── src/resolve.rs ──

/// Resolve a skill reference to its filesystem path.
/// Search order: {project}/.cadence/skills/{ref} → ~/.cadence/global/skills/{ref}
pub fn resolve_skill(project_path: &Path, skill_ref: &str) -> Result<PathBuf, ProjectError>;

/// Resolve a prompt reference to its content.
/// If ref starts with "./" or "/" → read file
/// Otherwise → return as inline string
pub fn resolve_prompt(project_path: &Path, prompt_ref: &str) -> Result<String, ProjectError>;
```

#### 5.7.2 Test Expectations — cadence-project

```
TEST: init_project creates correct directory structure
  GIVEN: empty temp directory
  WHEN: init_project called with name "test"
  THEN: .cadence/ directory exists
  THEN: .cadence/project.yaml exists and contains name = "test"
  THEN: subdirectories exist: jobs, pipelines, skills, prompts, commands, logs, results

TEST: init_project is idempotent
  GIVEN: directory already initialized
  WHEN: init_project called again
  THEN: no error, existing files are not overwritten

TEST: resolve_skill prefers project over global
  GIVEN: skill "review" exists at both project/skills/review and global/skills/review
  THEN: returns project path

TEST: resolve_skill falls back to global
  GIVEN: skill "review" exists only in global
  THEN: returns global path

TEST: resolve_skill not found
  GIVEN: skill "nonexistent" doesn't exist anywhere
  THEN: ProjectError::SkillNotFound

TEST: list_skills combines project and global, deduplicates by ID
  GIVEN: project has skill "a", global has skills "a" and "b"
  THEN: returns [a (project), b (global)] — project "a" shadows global "a"
```

---

### 5.8 cadence-logger

**Purpose**: Structured logging for job executions. Handles per-job log files, log rotation, retention enforcement, and log querying.

**Dependencies**: `cadence-models`, `tracing`, `tracing-subscriber`, `chrono`, `thiserror`

#### 5.8.1 Public API

```rust
/// Initialize the logging system for the runner.
/// Sets up file + stderr output with structured JSON formatting.
pub fn init_runner_logging(
    log_dir: &Path,
    job_id: &str,
    verbose: bool,
) -> Result<(), LogError>;

/// Write a job execution result to the log directory.
pub fn write_job_result(
    log_dir: &Path,
    job_id: &str,
    result: &JobResult,
) -> Result<(), LogError>;

/// Query execution history for a job.
pub fn query_job_history(
    log_dir: &Path,
    job_id: &str,
    limit: usize,
) -> Result<Vec<JobResult>, LogError>;

/// Query execution history across all jobs in a project.
pub fn query_project_history(
    log_dir: &Path,
    limit: usize,
    since: Option<DateTime<Utc>>,
    status_filter: Option<JobStatus>,
) -> Result<Vec<JobResult>, LogError>;

/// Enforce log retention policy.
/// Deletes log files older than retention_days.
pub fn enforce_retention(
    log_dir: &Path,
    retention_days: u32,
) -> Result<u64, LogError>; // returns bytes freed

/// Tail a job's log file (last N lines).
pub fn tail_log(
    log_dir: &Path,
    job_id: &str,
    lines: usize,
) -> Result<Vec<String>, LogError>;
```

#### 5.8.2 Log File Format

```
{project}/.cadence/logs/{job_id}/
├── 2026-03-08T09-00-00Z.stdout.log    # stdout from execution
├── 2026-03-08T09-00-00Z.stderr.log    # stderr from execution
├── 2026-03-08T09-00-00Z.result.yaml   # JobResult struct
└── last_result.yaml                     # Symlink/copy of most recent result
```

---

### 5.9 cadence-notify

**Purpose**: Send notifications when jobs complete or fail. Supports macOS native notifications and terminal-notifier.

**Dependencies**: `cadence-models`, `thiserror`, `tracing`

#### 5.9.1 Public API

```rust
/// Send a notification for a job result.
pub fn notify(
    method: &NotificationMethod,
    job_name: &str,
    status: &JobStatus,
    message: &str,
) -> Result<(), NotifyError>;
```

#### 5.9.2 Behavioral Contracts

```
CONTRACT: notify with Native method
  USES: osascript -e 'display notification "message" with title "Cadence AI" subtitle "job_name"'
  ON success status: notification with checkmark
  ON failure status: notification with warning

CONTRACT: notify with TerminalNotifier method
  USES: terminal-notifier -title "Cadence AI" -subtitle "job_name" -message "message"
  IF terminal-notifier not installed: log warning, degrade gracefully (no crash)

CONTRACT: notify with None method
  BEHAVIOR: no-op, returns Ok(())
```

---

### 5.10 cadence-cli

**Purpose**: Command-line interface for managing Cadence AI. Provides full parity with GUI operations.

**Dependencies**: All shared crates, `clap`, `tokio`

**Binary name**: `cadence`

#### 5.10.1 Command Structure

```
cadence <COMMAND>

COMMANDS:
  project     Manage projects
    add <PATH>              Register a directory as a Cadence project
    list                    List all registered projects
    remove <ID>             Unregister a project
    init <PATH> --name <N>  Initialize .cadence/ in a directory

  job         Manage scheduled jobs
    list [--project <P>]    List jobs (optionally filtered by project)
    create --interactive    Interactive job creation wizard
    create --file <YAML>    Create job from YAML file
    edit <JOB_ID>           Open job YAML in $EDITOR
    enable <JOB_ID>         Enable a job
    disable <JOB_ID>        Disable a job
    run <JOB_ID>            Execute a job immediately
    delete <JOB_ID>         Delete a job and its plist
    show <JOB_ID>           Show job details and next run time

  pipeline    Manage pipelines
    list [--project <P>]    List pipelines
    run <PIPELINE_ID>       Execute a pipeline immediately
    test <PIPELINE_ID>      Dry-run a pipeline (print steps, don't execute)
    show <PIPELINE_ID>      Show pipeline details

  skill       Manage skills
    list [--global]         List skills
    add <PATH> [--global]   Copy a skill directory to project or global

  prompt      Manage prompts
    list [--global]         List prompts
    add <PATH> [--global]   Add a prompt file

  launchd     Manage macOS launchd agents
    sync                    Regenerate all plists, reconcile with launchd
    status                  Show all loaded Cadence agents
    install                 Load all plists into launchd
    uninstall               Unload and remove all Cadence agents

  logs        View execution logs
    show <JOB_ID>           Show recent execution history
    tail <JOB_ID> [-n N]    Tail a job's log
    search <QUERY>          Search across all logs
    clean [--days N]        Enforce log retention

  config      View/edit global configuration
    show                    Print current global config
    edit                    Open config.yaml in $EDITOR
    set <KEY> <VALUE>       Set a config value
```

---

### 5.11 cadence-app (Tauri)

**Purpose**: Desktop GUI application built with Tauri (Rust backend) and React (frontend). Provides visual management of all Cadence features. Communicates with shared crates via Tauri commands.

**Dependencies**: All shared crates, `tauri`, `tokio`, `notify` (file watcher)

#### 5.11.1 Tauri Commands

Every GUI operation maps to a Tauri command that calls shared crate functions:

```rust
// ── src/commands/project.rs ──
#[tauri::command]
async fn list_projects() -> Result<Vec<ProjectRef>, String>;
#[tauri::command]
async fn add_project(path: String) -> Result<ProjectRef, String>;
#[tauri::command]
async fn remove_project(id: String) -> Result<(), String>;
#[tauri::command]
async fn init_project(path: String, name: String) -> Result<(), String>;

// ── src/commands/job.rs ──
#[tauri::command]
async fn list_jobs(project_id: String) -> Result<Vec<JobDefinition>, String>;
#[tauri::command]
async fn create_job(project_id: String, job: JobDefinition) -> Result<(), String>;
#[tauri::command]
async fn update_job(project_id: String, job: JobDefinition) -> Result<(), String>;
#[tauri::command]
async fn delete_job(project_id: String, job_id: String) -> Result<(), String>;
#[tauri::command]
async fn toggle_job(project_id: String, job_id: String, enabled: bool) -> Result<(), String>;
#[tauri::command]
async fn run_job_now(project_id: String, job_id: String) -> Result<(), String>;

// ── src/commands/pipeline.rs ──
#[tauri::command]
async fn list_pipelines(project_id: String) -> Result<Vec<PipelineDefinition>, String>;
#[tauri::command]
async fn create_pipeline(project_id: String, pipeline: PipelineDefinition) -> Result<(), String>;
#[tauri::command]
async fn run_pipeline(project_id: String, pipeline_id: String) -> Result<(), String>;

// ── src/commands/library.rs ──
#[tauri::command]
async fn list_skills(project_id: String) -> Result<Vec<LibraryItem>, String>;
#[tauri::command]
async fn list_prompts(project_id: String) -> Result<Vec<LibraryItem>, String>;
#[tauri::command]
async fn list_templates() -> Result<Vec<LibraryItem>, String>;

// ── src/commands/launchd.rs ──
#[tauri::command]
async fn sync_launchd() -> Result<SyncResult, String>;
#[tauri::command]
async fn launchd_status() -> Result<Vec<AgentStatus>, String>;

// ── src/commands/logs.rs ──
#[tauri::command]
async fn query_logs(project_id: String, job_id: Option<String>, limit: usize) -> Result<Vec<JobResult>, String>;

// ── src/commands/settings.rs ──
#[tauri::command]
async fn get_global_config() -> Result<GlobalConfig, String>;
#[tauri::command]
async fn save_global_config(config: GlobalConfig) -> Result<(), String>;
#[tauri::command]
async fn resolve_claude_binary() -> Result<String, String>;
```

#### 5.11.2 Tauri Events (Real-time Updates)

```rust
// The app watches the filesystem for changes and emits events to the frontend.
// This enables live updates when jobs execute (launchd runner writes logs).

/// Emitted when a job result file is created/modified.
"job-result-updated" → { job_id: String, project_id: String, result: JobResult }

/// Emitted when a log file is appended to.
"log-line" → { job_id: String, line: String }

/// Emitted when a config file changes.
"config-changed" → { path: String }
```

#### 5.11.3 React Frontend Views

| View | Route | Description |
|------|-------|-------------|
| Dashboard | `/` | Active jobs, stats, next runs, recent history |
| Jobs | `/jobs` | Job CRUD, grid/list view with badges |
| Job Detail | `/jobs/:id` | Full job config editor |
| Pipelines | `/pipelines` | Pipeline list + visual builder |
| Pipeline Detail | `/pipelines/:id` | Step editor with drag-to-reorder |
| Library | `/library` | Browse skills, prompts, commands, templates |
| Terminal | `/terminal` | Live log stream |
| Logs | `/logs` | Historical log browser with filters |
| Settings | `/settings` | Global config editor |

---

## 6. Configuration Schema (YAML)

### 6.1 Global Config: `~/.cadence/config.yaml`

```yaml
# Cadence AI global configuration
default_model: sonnet          # sonnet | opus | haiku
default_mode: headless         # headless | terminal
terminal_app: Terminal         # Terminal | iTerm | Warp | Ghostty
claude_binary: null            # null = auto-detect, or absolute path
log_retention_days: 30
max_concurrent_jobs: 3
notification_method: native    # native | terminal-notifier | none

launchd:
  plist_dir: ~/Library/LaunchAgents
  label_prefix: com.cadence
```

### 6.2 Project Registry: `~/.cadence/projects.yaml`

```yaml
projects:
  - id: gitr
    name: gitr
    path: /Users/jon/projects/gitr
  - id: netwatch
    name: NetWatch
    path: /Users/jon/projects/netwatch
  - id: captura
    name: Captura
    path: /Users/jon/projects/captura
```

### 6.3 Project Config: `{project}/.cadence/project.yaml`

```yaml
name: gitr
path: /Users/jon/projects/gitr
description: Git reimplementation in Rust
default_model: sonnet
default_mode: headless

env:
  RUST_LOG: info
  PROJECT_ROOT: /Users/jon/projects/gitr
```

### 6.4 Job Definition: `{project}/.cadence/jobs/{job-id}.job.yaml`

```yaml
id: daily-spec-lint
name: Daily Spec Lint
description: Validate SDD specs for completeness and consistency
enabled: true
cron: "0 9 * * 1-5"
model: sonnet
mode: headless
timeout_seconds: 120
retry_count: 1
retry_delay_seconds: 30

task:
  type: skill
  ref: spec-lint
  config:
    spec_dir: ./specs
    format: markdown

notify_on:
  - failure

output:
  save_result: true
  result_format: markdown
```

```yaml
# Command job example
id: nightly-backup
name: Nightly DB Backup
description: Backup ClipStash SQLite database
enabled: true
cron: "0 3 * * *"
mode: headless
timeout_seconds: 30

task:
  type: command
  ref: "cp ~/.clipstash/db.sqlite3 ~/backups/clipstash-$(date +%Y%m%d).sqlite3"
  working_dir: /Users/jon
  shell: /bin/bash

notify_on:
  - failure
  - success
```

```yaml
# Pipeline job example
id: morning-review
name: Morning Review Pipeline
description: Full morning briefing — PRs, specs, summary
enabled: true
cron: "0 7 * * 1-5"
model: opus
mode: terminal

task:
  type: pipeline
  ref: morning-review

notify_on:
  - failure
```

### 6.5 Pipeline Definition: `{project}/.cadence/pipelines/{pipeline-id}.pipeline.yaml`

```yaml
id: morning-review
name: Morning Review Pipeline
description: Checks PRs, lints specs, runs tests, summarizes findings

steps:
  - id: s1
    name: Check Open PRs
    type: skill
    ref: code-review
    model: sonnet
    config:
      branch: main
    pass_output_to_next: true

  - id: s2
    name: Find Modified Specs
    type: command
    ref: "find ./specs -newer .last-run -name '*.md' | head -20"
    pass_output_to_next: true

  - id: s3
    name: Summarize Findings
    type: prompt
    ref: |
      Given the following PR review and modified specs, write a
      concise morning briefing:

      ## PR Review Output
      {s1.output}

      ## Modified Specs
      {s2.output}

      Keep it under 500 words. Highlight blockers.
    model: opus
    pass_output_to_next: false

on_failure: stop

output:
  save_result: true
  result_format: markdown
```

---

## 7. Filesystem Layout

### 7.1 Global Directory

```
~/.cadence/
├── config.yaml                          # Global settings
├── projects.yaml                        # Project registry
├── global/                              # Shared assets
│   ├── skills/
│   │   ├── code-review/
│   │   │   ├── PROMPT.md
│   │   │   └── config.json
│   │   └── log-summarize/
│   │       └── PROMPT.md
│   ├── prompts/
│   │   └── summarize-changes.md
│   ├── commands/
│   │   └── cargo-audit.yaml
│   └── templates/
│       ├── daily-digest.template.yaml
│       └── weekly-audit.template.yaml
├── plists/                              # Mirror dir (optional, for backup)
├── bin/
│   └── cadence-runner                   # Runner binary (or symlink)
└── logs/
    └── daemon.log                       # Global daemon/sync log
```

### 7.2 Per-Project Directory

```
/Users/jon/projects/gitr/.cadence/
├── project.yaml
├── skills/
│   └── spec-lint/
│       ├── PROMPT.md
│       └── schema.json
├── prompts/
│   └── pr-summary.md
├── commands/
│   └── test-suite.yaml
├── pipelines/
│   └── morning-review.pipeline.yaml
├── jobs/
│   ├── daily-spec-lint.job.yaml
│   └── morning-review.job.yaml
├── logs/
│   ├── daily-spec-lint/
│   │   ├── 2026-03-08T09-00-00Z.stdout.log
│   │   ├── 2026-03-08T09-00-00Z.stderr.log
│   │   ├── 2026-03-08T09-00-00Z.result.yaml
│   │   └── last_result.yaml
│   └── morning-review/
│       └── ...
└── results/
    ├── daily-spec-lint/
    │   └── 2026-03-08T09-00-00Z.md
    └── morning-review/
        └── 2026-03-08T09-00-00Z.md
```

---

## 8. Launchd Integration

### 8.1 Plist Generation

Each enabled job produces a plist at `~/Library/LaunchAgents/com.cadence.{project}.{job}.plist`:

```xml
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN"
  "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>com.cadence.gitr.daily-spec-lint</string>

    <key>ProgramArguments</key>
    <array>
        <string>/Users/jon/.cadence/bin/cadence-runner</string>
        <string>--project</string>
        <string>/Users/jon/projects/gitr</string>
        <string>--job</string>
        <string>daily-spec-lint</string>
    </array>

    <key>StartCalendarInterval</key>
    <array>
        <dict><key>Minute</key><integer>0</integer><key>Hour</key><integer>9</integer><key>Weekday</key><integer>1</integer></dict>
        <dict><key>Minute</key><integer>0</integer><key>Hour</key><integer>9</integer><key>Weekday</key><integer>2</integer></dict>
        <dict><key>Minute</key><integer>0</integer><key>Hour</key><integer>9</integer><key>Weekday</key><integer>3</integer></dict>
        <dict><key>Minute</key><integer>0</integer><key>Hour</key><integer>9</integer><key>Weekday</key><integer>4</integer></dict>
        <dict><key>Minute</key><integer>0</integer><key>Hour</key><integer>9</integer><key>Weekday</key><integer>5</integer></dict>
    </array>

    <key>StandardOutPath</key>
    <string>/Users/jon/projects/gitr/.cadence/logs/daily-spec-lint/launchd.stdout.log</string>
    <key>StandardErrorPath</key>
    <string>/Users/jon/projects/gitr/.cadence/logs/daily-spec-lint/launchd.stderr.log</string>

    <key>WorkingDirectory</key>
    <string>/Users/jon/projects/gitr</string>

    <key>EnvironmentVariables</key>
    <dict>
        <key>RUST_LOG</key><string>info</string>
        <key>PROJECT_ROOT</key><string>/Users/jon/projects/gitr</string>
        <key>HOME</key><string>/Users/jon</string>
        <key>PATH</key><string>/usr/local/bin:/usr/bin:/bin:/opt/homebrew/bin</string>
    </dict>

    <key>RunAtLoad</key>
    <false/>

    <key>Nice</key>
    <integer>5</integer>

    <key>TimeOut</key>
    <integer>120</integer>

    <key>AbandonProcessGroup</key>
    <false/>
</dict>
</plist>
```

### 8.2 Critical launchd Behaviors

```
BEHAVIOR: PATH environment
  launchd agents run with a MINIMAL PATH (/usr/bin:/bin:/usr/sbin:/sbin).
  The plist MUST explicitly set PATH to include /usr/local/bin (Claude CLI),
  /opt/homebrew/bin (Homebrew on Apple Silicon), and any other required paths.
  Without this, `claude` command will not be found.

BEHAVIOR: HOME environment
  launchd does NOT always set HOME correctly for LaunchAgents.
  The plist MUST explicitly set HOME to the user's home directory.

BEHAVIOR: Tilde expansion
  launchd does NOT expand ~ in plist paths.
  All paths MUST be absolute. cadence-launchd must expand all tildes
  before writing plists.

BEHAVIOR: RunAtLoad = false
  Jobs should NOT run when the plist is loaded. They should only fire
  on their StartCalendarInterval schedule. "Run Now" is triggered via
  `launchctl start`.

BEHAVIOR: TimeOut
  launchd will SIGTERM the runner after TimeOut seconds, then SIGKILL
  after an additional grace period. The runner should handle SIGTERM
  gracefully (write partial logs, clean up temp files).

BEHAVIOR: Agent persistence
  LaunchAgents in ~/Library/LaunchAgents persist across:
  - App quit ✓
  - App uninstall ✓ (plists remain)
  - System restart ✓ (launchd reloads at login)
  - User logout ✗ (LaunchAgents are per-user-session by default)
  To survive logout: use LaunchDaemons (requires root) — not in v1 scope.
```

### 8.3 Lifecycle Operations

```
ACTION: Enable job
  1. Write plist file
  2. launchctl load -w {plist_path}
  3. Verify: launchctl list | grep {label}

ACTION: Disable job
  1. launchctl unload -w {plist_path}
  2. Remove plist file (or keep for re-enable)

ACTION: Update schedule
  1. launchctl unload {plist_path}
  2. Regenerate plist with new schedule
  3. launchctl load -w {plist_path}

ACTION: Run Now
  1. Verify agent is loaded
  2. launchctl start {label}

ACTION: Delete job
  1. launchctl unload {plist_path}
  2. Delete plist file
  3. Delete job YAML file
  4. (Optionally) delete logs

ACTION: Full sync (cadence launchd sync)
  1. Read all projects and all jobs
  2. Read all existing plists in plist_dir
  3. For each enabled job: create/update plist if needed, load
  4. For each plist without a matching enabled job: unload, delete
  5. Report summary
```

---

## 9. Runner Execution Engine

(Covered in detail in section 5.5. This section provides the high-level operational summary.)

### 9.1 Binary Distribution

The runner binary is installed at `~/.cadence/bin/cadence-runner`. It can be:
- Compiled from source: `cargo build --release -p cadence-runner`
- Installed via: `cargo install --path crates/cadence-runner`
- Symlinked: `ln -s /path/to/target/release/cadence-runner ~/.cadence/bin/`

### 9.2 Signal Handling

```
SIGTERM (from launchd timeout or manual kill):
  1. Set termination flag
  2. Wait up to 5 seconds for current operation to complete
  3. Write partial result: status = "timed_out"
  4. Clean up temp files
  5. Exit with code 124 (standard timeout exit code)

SIGINT (Ctrl+C during manual execution):
  Same as SIGTERM

SIGHUP:
  Ignored (no config reload needed — runner is ephemeral)
```

---

## 10. Pipeline Execution Engine

(Covered in detail in section 5.6. This section provides the operational summary.)

### 10.1 Output Chaining Semantics

| From Step Type | To Step Type | Chaining Mechanism |
|----------------|-------------|-------------------|
| Any | Command | Previous stdout piped to stdin |
| Any | Prompt | `{step-id.output}` template substitution |
| Any | Skill | Previous output written to temp file, path in config as `_stdin_file` |

### 10.2 Model Escalation Pattern

Pipelines support a common pattern: use cheaper models for data gathering, expensive models for synthesis.

```yaml
steps:
  - name: Gather data
    type: command
    ref: "git log --oneline -20"
    model: null              # No model needed for commands

  - name: Categorize changes
    type: prompt
    ref: "Categorize these commits: {s1.output}"
    model: haiku             # Cheap — bulk classification

  - name: Write summary
    type: prompt
    ref: "Write an executive summary: {s2.output}"
    model: opus              # Expensive — quality writing
```

---

## 11. CLI Specification

(Command structure defined in section 5.10. This section covers UX details.)

### 11.1 Output Formats

```bash
# Default: human-readable table
$ cadence job list
PROJECT    JOB               STATUS    SCHEDULE        NEXT RUN     MODEL
gitr       daily-spec-lint   ● active  Weekdays 9:00   in 8h 12m    sonnet
gitr       pr-review         ● active  Weekdays 8:00   in 7h 12m    sonnet
gitr       dep-audit         ✗ failed  Monday 9:00     in 4d 7h     haiku
netwatch   threat-scan       ● active  Every 6h        in 2h 45m    sonnet

# JSON output for scripting
$ cadence job list --json
[{"id":"daily-spec-lint","project":"gitr","enabled":true,...}]
```

### 11.2 Interactive Job Creation

```bash
$ cadence job create --interactive
Project: gitr
Job name: Weekly Benchmark
Task type: (use arrows)
  ❯ Skill
    Prompt
    Command
    Pipeline
Skill: (use arrows)
  ❯ spec-lint (project)
    code-review (global)
    log-summarize (global)
Schedule: (use arrows)
    Every 15m
    Hourly
    Daily 9am
  ❯ Custom
Custom cron: 0 9 * * 1
Model: (use arrows)
  ❯ Sonnet (fast)
    Opus (deep)
    Haiku (light)
Mode: (use arrows)
  ❯ Headless (background)
    Terminal (interactive window)

✓ Created job: weekly-benchmark
✓ Plist written: com.cadence.gitr.weekly-benchmark.plist
✓ Agent loaded into launchd
Next run: Monday at 9:00 (in 4d 7h)
```

---

## 12. UI Specification (Tauri + React)

### 12.1 Technology Stack

| Layer | Technology |
|-------|-----------|
| Shell | Tauri 2.x (Rust backend, WebView frontend) |
| Frontend | React 18 + TypeScript |
| Build | Vite |
| Styling | Tailwind CSS |
| State | Zustand |
| IPC | Tauri command invocation (@tauri-apps/api) |
| Icons | Lucide React |

### 12.2 Layout Architecture

```
┌─ Window ──────────────────────────────────────────────────────────┐
│ ┌─ Title Bar (draggable) ───────────────────────────────────────┐ │
│ │  ● ● ●   Cadence AI — {project} — {path}          3 active   │ │
│ └───────────────────────────────────────────────────────────────┘ │
│ ┌─ Sidebar ─┐ ┌─ Tab Bar ──────────────────────────── [+ New] ─┐ │
│ │           │ │  DASHBOARD  JOBS  PIPELINES  LIBRARY  TERMINAL  │ │
│ │  Projects │ ├─────────────────────────────────────────────────┤ │
│ │           │ │                                                 │ │
│ │  ⟁ gitr   │ │              Content Area                       │ │
│ │  ◉ NetW   │ │              (scrollable)                       │ │
│ │  ◧ Capt   │ │                                                 │ │
│ │  ◫ Clip   │ │                                                 │ │
│ │           │ │                                                 │ │
│ │  ─────── │ │                                                 │ │
│ │  + Open   │ │                                                 │ │
│ │  ⊛ Global │ │                                                 │ │
│ └───────────┘ └─────────────────────────────────────────────────┘ │
└───────────────────────────────────────────────────────────────────┘
```

### 12.3 View Specifications

**Dashboard**: Stats row (active jobs, next run, 24h runs, pipelines) + job list with inline expand for schedule/model/mode editing + recent execution history.

**Jobs**: Grid or list view of all project jobs. Each card shows: name, task type badge, model badge, mode badge, schedule, last run status. Actions: toggle, run now, edit, delete.

**Pipelines**: Visual pipeline builder. Steps displayed as connected cards with directional arrows. Each step card shows: step number, name, task type, model, output chaining indicator. Drag-to-reorder steps. Add/remove steps. Test run button.

**Library**: Three sections: Project assets (skills, prompts, commands), Global assets, Templates. Each item shows: name, type badge, scope badge, "Use in Job" button.

**Terminal**: Live log stream. Monospace font. Color-coded by log level (success=green, error=red, info=purple, warning=amber, system=gray). Auto-scrolls. Receives Tauri events for real-time updates.

**Settings**: Global config editor with visual controls for model, mode, terminal app, Claude binary path (with auto-detect button), launchd status, log retention, notification method.

---

## 13. Error Handling Strategy

### 13.1 Error Propagation

```
Runner errors   → logged to stderr + log file → notification → exit code
Config errors   → displayed to user in UI/CLI with remediation hint
Launchd errors  → logged + displayed with launchctl stderr output
Pipeline errors → per-step error tracking → aggregated in pipeline result
```

### 13.2 Error Categories

| Category | Severity | User Notification | Retry |
|----------|----------|-------------------|-------|
| Config parse error | Fatal | Yes (fix config) | No |
| Claude CLI not found | Fatal | Yes (install/configure) | No |
| Claude auth expired | Fatal | Yes (re-authenticate) | No |
| Task timeout | Error | Yes (if configured) | Yes |
| Task non-zero exit | Error | Yes (if configured) | Yes |
| Plist write failed | Error | Yes (permissions) | No |
| launchctl failed | Error | Yes (show stderr) | No |
| Notification failed | Warning | No (log only) | No |
| Log write failed | Warning | No (stderr fallback) | No |

### 13.3 Graceful Degradation

```
IF notification delivery fails:
  → Log warning, continue (never fail a job because notification broke)

IF log directory is unwritable:
  → Fall back to stderr (launchd captures stderr to its own log)

IF result file write fails:
  → Log error, job still reports success/failure correctly

IF Claude CLI exits with signal (SIGKILL from OOM, etc.):
  → Report as failure with message "Process killed by signal {N}"
```

---

## 14. Security Considerations

### 14.1 API Key Handling

```
RULE: Cadence NEVER stores API keys.
  - Claude Code CLI manages its own authentication
  - The runner invokes `claude` which uses its own token/session
  - No API key appears in YAML files, plists, logs, or environment variables
  - If Claude CLI requires re-authentication, the job fails with a clear error message

RULE: Environment variables in project.yaml are project-scoped, NOT secrets.
  - Use for PATH augmentation, RUST_LOG, PROJECT_ROOT, etc.
  - Never store credentials in env config (document this clearly)
```

### 14.2 File Permissions

```
~/.cadence/                     → 700 (user only)
~/.cadence/config.yaml          → 600 (user read/write)
~/.cadence/bin/cadence-runner   → 755 (executable)
{project}/.cadence/             → follow project permissions
~/Library/LaunchAgents/*.plist  → 644 (launchd requirement)
```

### 14.3 Command Injection

```
RISK: Job command_ref is passed to bash -c, so shell injection is possible.
MITIGATION: Commands are user-defined (this is the intended behavior).
  Users are writing their own shell commands, not accepting untrusted input.
  This is equivalent to a user's crontab.

RISK: Pipeline template substitution could inject into prompts.
MITIGATION: Template variables ({step-N.output}) inject into Claude prompts,
  not into shell commands. Claude prompts are not executable contexts.
  If a step output contains {another.output}, it is NOT recursively expanded.
```

---

## 15. Testing Strategy

### 15.1 Unit Tests (per-crate)

Every crate has `#[cfg(test)] mod tests` in each source file. Test expectations are defined in section 5 above.

### 15.2 Integration Tests

Located in `tests/integration/`:

```
TEST: Full job lifecycle
  1. Init project in temp dir
  2. Create a command job (echo "hello")
  3. Generate plist (verify content)
  4. Execute via runner directly (not via launchd)
  5. Verify log files created
  6. Verify result file created
  7. Query log history
  8. Delete job
  9. Verify plist removed

TEST: Pipeline execution end-to-end
  1. Create pipeline with 3 command steps (echo piping)
  2. Execute pipeline
  3. Verify output chaining worked
  4. Verify combined result file

TEST: Config resolution hierarchy
  1. Set global default_model = haiku
  2. Set project default_model = sonnet
  3. Create job with model = opus
  4. Resolve → expect opus
  5. Remove job model override
  6. Resolve → expect sonnet
  7. Remove project default_model
  8. Resolve → expect haiku

TEST: launchd sync idempotency
  1. Create 3 jobs
  2. Run sync_all → expect 3 created
  3. Run sync_all again → expect 3 unchanged
  4. Disable 1 job
  5. Run sync_all → expect 1 removed, 2 unchanged
```

### 15.3 Manual Test Matrix

```
MANUAL: launchd integration (requires macOS)
  - Verify plists load correctly: launchctl list | grep com.cadence
  - Verify job fires on schedule (set cron to 1 minute from now, wait)
  - Verify job persists after app quit (close Cadence, wait for schedule)
  - Verify "Run Now" triggers immediate execution
  - Verify uninstall removes all agents

MANUAL: Terminal mode
  - Verify Terminal.app opens with correct command
  - Verify iTerm2 opens with correct command (if installed)
  - Verify interactive Claude session works (no --print flag)

MANUAL: Claude CLI integration
  - Verify skill execution produces real Claude output
  - Verify model selection works (compare sonnet vs haiku output quality)
  - Verify prompt execution with stdin piping
```

---

## 16. Implementation Phases

### Phase 1: Foundation (Weeks 1-3)

```
Crates: cadence-models, cadence-config, cadence-cron
Deliverables:
  ✓ All shared types defined and tested
  ✓ YAML config loading/saving for global, project, and job configs
  ✓ Config resolution hierarchy (job → project → global)
  ✓ Cron parsing, matching, next-run calculation
  ✓ Human-readable cron descriptions
  ✓ Config validation
Exit criteria:
  All unit tests pass. Can load/save/validate YAML configs.
  Can parse any valid cron expression and calculate next runs.
```

### Phase 2: Runner (Weeks 3-5)

```
Crates: cadence-runner, cadence-project, cadence-logger, cadence-notify
Deliverables:
  ✓ Runner binary executes command tasks with output capture
  ✓ Runner binary executes prompt tasks via Claude CLI
  ✓ Runner binary executes skill tasks via Claude CLI
  ✓ Terminal mode spawns Terminal.app/iTerm via osascript
  ✓ Retry logic with configurable count and delay
  ✓ Timeout enforcement with SIGTERM handling
  ✓ Per-job log files (stdout, stderr, result YAML)
  ✓ Notifications (native + terminal-notifier)
  ✓ Project initialization and skill/prompt resolution
  ✓ Claude CLI auto-detection with PATH search
Exit criteria:
  Can manually invoke runner with --project and --job flags.
  All four task types execute correctly.
  Both execution modes work.
  Logs and results are written correctly.
```

### Phase 3: Launchd + CLI (Weeks 5-7)

```
Crates: cadence-launchd, cadence-cli
Deliverables:
  ✓ Plist generation from job configs
  ✓ Cron-to-StartCalendarInterval translation
  ✓ launchctl load/unload/start lifecycle management
  ✓ Full sync reconciliation
  ✓ CLI with all commands: project, job, skill, prompt, launchd, logs
  ✓ Interactive job creation wizard
  ✓ JSON output mode for scripting
Exit criteria:
  Can create a job via CLI, have it automatically generate a plist,
  load into launchd, and fire on schedule.
  cadence launchd sync produces correct results.
  cadence job run triggers immediate execution.
```

### Phase 4: Pipelines (Weeks 7-9)

```
Crates: cadence-pipeline (+ runner integration)
Deliverables:
  ✓ Sequential pipeline executor
  ✓ Output chaining (stdin pipe for commands, template substitution for prompts)
  ✓ Per-step model selection
  ✓ Failure strategies (stop, skip, retry)
  ✓ Pipeline CLI commands (run, test --dry-run)
  ✓ Combined result file generation
Exit criteria:
  Can execute a 3-step pipeline with output chaining.
  Template substitution works correctly.
  Failure strategies behave as specified.
```

### Phase 5: Tauri App (Weeks 9-13)

```
Crates: cadence-app
Deliverables:
  ✓ Tauri shell with React frontend
  ✓ Project sidebar with directory picker
  ✓ Dashboard view (stats, job list, history)
  ✓ Job CRUD with model/mode/schedule controls
  ✓ Pipeline visual builder
  ✓ Library browser (skills, prompts, commands, templates)
  ✓ Live terminal log stream via Tauri events
  ✓ Settings view
  ✓ Filesystem watcher for live updates when runner writes results
  ✓ New Job modal with full configuration
Exit criteria:
  All CLI operations available in GUI.
  Live log streaming works.
  Can create, edit, enable/disable, run, and delete jobs from GUI.
  Pipeline builder allows visual step ordering.
```

### Phase 6: Polish (Weeks 13-15)

```
Deliverables:
  ✓ Log viewer with filtering and search
  ✓ Log retention enforcement (automatic cleanup)
  ✓ Menu bar presence (optional, shows next run countdown)
  ✓ Import/export of job and pipeline YAML files
  ✓ install.sh and uninstall.sh scripts
  ✓ README.md with setup instructions
  ✓ Error messages reviewed for clarity
  ✓ Performance testing (startup time, memory usage)
  ✓ Universal binary (arm64 + x86_64)
Exit criteria:
  App is usable as daily driver for automation.
  Clean install experience.
  All error paths produce helpful messages.
```

---

## 17. Appendix

### A. Cron Expression Quick Reference

```
┌───────────── minute (0 - 59)
│ ┌───────────── hour (0 - 23)
│ │ ┌───────────── day of month (1 - 31)
│ │ │ ┌───────────── month (1 - 12)
│ │ │ │ ┌───────────── day of week (0 - 6, Sunday = 0)
│ │ │ │ │
* * * * *

Special characters:
  *       any value
  */N     every N units
  N-M     range (inclusive)
  N,M,O   list of values
```

### B. launchctl Quick Reference

```bash
# Load an agent
launchctl load -w ~/Library/LaunchAgents/com.cadence.gitr.daily-spec-lint.plist

# Unload an agent
launchctl unload -w ~/Library/LaunchAgents/com.cadence.gitr.daily-spec-lint.plist

# Trigger immediate run
launchctl start com.cadence.gitr.daily-spec-lint

# List all loaded agents
launchctl list | grep com.cadence

# Check specific agent status
launchctl list com.cadence.gitr.daily-spec-lint
```

### C. Claude Code CLI Reference

```bash
# Run a prompt
claude -p "Summarize this code" --model sonnet --output-format json

# Run a skill
claude --skill ./skills/code-review --model sonnet --print

# Run with stdin
echo "data" | claude -p "Analyze this" --model haiku

# Non-interactive (headless) mode
claude -p "..." --print --output-format json
```

### D. osascript Templates for Terminal Apps

```applescript
-- Terminal.app
tell application "Terminal"
    activate
    do script "{COMMAND}"
end tell

-- iTerm2
tell application "iTerm"
    create window with default profile
    tell current session of current window
        write text "{COMMAND}"
    end tell
end tell

-- Warp
tell application "Warp"
    activate
    -- Warp doesn't support osascript well; fall back to `open` command
end tell

-- Ghostty
tell application "Ghostty"
    activate
end tell
do shell script "echo '{COMMAND}' | pbcopy"
-- Ghostty: use clipboard paste as workaround
```

### E. Related Tools & Inspiration

- **launchd**: macOS native scheduling daemon (replaces cron on macOS)
- **crontab**: Traditional Unix scheduler (still works on macOS but launchd is preferred)
- **Claude Code**: Anthropic's CLI for AI-assisted development
- **Taskfile**: Task runner with YAML configuration
- **Just**: Command runner (justfile)
- **n8n / Zapier**: Visual workflow automation (cloud-based, not local)

---

*End of Specification*
