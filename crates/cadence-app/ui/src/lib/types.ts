// ─── Domain Types ──────────────────────────────────────────────────────────────
// TypeScript interfaces that mirror the Rust models in cadence-models.

export type ClaudeModel = "sonnet" | "opus" | "haiku";
export type ExecMode = "headless" | "terminal";
export type TaskType = "skill" | "prompt" | "command" | "pipeline";
export type StepTaskType = "skill" | "prompt" | "command";
export type JobStatus = "running" | "success" | "failed" | "timed_out" | "skipped";
export type FailureStrategy = "stop" | "skip" | "retry";
export type TerminalApp = "Terminal" | "iTerm" | "Warp" | "Ghostty";

export interface LastRun {
  status: JobStatus;
  ts: number;
  duration: string;
  output: string;
}

export interface Job {
  id: string;
  name: string;
  description: string;
  enabled: boolean;
  cron: string;
  taskType: TaskType;
  taskRef: string;
  model: ClaudeModel | null;
  mode: ExecMode;
  project: string;
  lastRun: LastRun | null;
}

export interface PipelineStep {
  id: string;
  name: string;
  type: StepTaskType;
  ref: string;
  model: ClaudeModel | null;
  passOutput: boolean;
}

export interface Pipeline {
  id: string;
  name: string;
  description?: string;
  steps: PipelineStep[];
  onFailure: FailureStrategy;
}

export interface Project {
  id: string;
  name: string;
  path: string;
  icon?: string;
  jobCount: number;
}

export interface LibraryItem {
  id: string;
  name: string;
  type: TaskType;
  icon: string;
  scope: "global" | string;
  description?: string;
}

export interface TerminalLine {
  type: "system" | "success" | "warn" | "error" | "info" | "prompt";
  text: string;
  timestamp?: string;
}

export interface AppSettings {
  defaultModel: ClaudeModel;
  defaultMode: ExecMode;
  terminalApp: string;
  claudeBinaryPath: string;
  logRetentionDays: number;
}

export interface LaunchdStatus {
  totalAgents: number;
  activeAgents: number;
}

export type ViewId =
  | "dashboard"
  | "jobs"
  | "pipelines"
  | "history"
  | "library"
  | "terminal"
  | "settings";

export interface Tab {
  id: ViewId;
  label: string;
}

export interface ModelInfo {
  id: ClaudeModel;
  label: string;
  badge: string;
  color: string;
}

export interface ExecModeInfo {
  id: ExecMode;
  label: string;
  icon: string;
  desc: string;
}

export interface TaskTypeInfo {
  id: TaskType;
  label: string;
  icon: string;
  color: string;
}

export interface CronPreset {
  label: string;
  cron: string;
}

export interface HistoryEntry {
  jobId: string;
  jobName: string;
  projectId: string;
  status: string;
  startedAt: string;
  finishedAt: string | null;
  durationMs: number | null;
  exitCode: number | null;
  errorMessage: string | null;
  outputPreview: string | null;
  hasStdout: boolean;
  hasStderr: boolean;
  hasResult: boolean;
}

export interface RunDetail {
  jobId: string;
  jobName: string;
  status: string;
  startedAt: string;
  finishedAt: string | null;
  durationMs: number | null;
  exitCode: number | null;
  errorMessage: string | null;
  stdout: string | null;
  stderr: string | null;
  result: string | null;
}
