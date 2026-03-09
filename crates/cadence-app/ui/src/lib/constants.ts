import type {
  ModelInfo,
  ExecModeInfo,
  TaskTypeInfo,
  CronPreset,
  Tab,
} from "./types";

// ─── Color Palette ─────────────────────────────────────────────────────────────

export const C = {
  bg: "#08080a",
  bgCard: "#0f1012",
  bgHover: "#141518",
  bgActive: "#1a1b1f",
  border: "#1e1f25",
  borderActive: "#2a2b33",
  borderAccent: "#c9a227",
  gold: "#c9a227",
  goldDim: "#8a7019",
  goldBg: "rgba(201,162,39,0.08)",
  text: "#d4d4d8",
  textDim: "#71717a",
  textMuted: "#3f3f46",
  green: "#34d399",
  greenBg: "rgba(52,211,153,0.08)",
  greenBorder: "#1a5c35",
  red: "#f87171",
  redBg: "rgba(248,113,113,0.08)",
  redBorder: "#5c1a1a",
  purple: "#818cf8",
  purpleBg: "rgba(129,140,248,0.08)",
  amber: "#f59e0b",
} as const;

export const STATUS_STYLES = {
  success: { bg: C.greenBg, border: C.greenBorder, text: C.green, dot: C.green },
  running: { bg: C.purpleBg, border: "#2a2a5c", text: C.purple, dot: C.purple },
  failed: { bg: C.redBg, border: C.redBorder, text: C.red, dot: C.red },
  pending: { bg: C.bgCard, border: C.border, text: C.textDim, dot: C.textDim },
  timed_out: { bg: C.redBg, border: C.redBorder, text: C.red, dot: C.red },
  skipped: { bg: C.bgCard, border: C.border, text: C.textDim, dot: C.textDim },
} as const;

// ─── Models ────────────────────────────────────────────────────────────────────

export const MODELS: ModelInfo[] = [
  { id: "sonnet", label: "Sonnet", badge: "Fast", color: "#c9a227" },
  { id: "opus", label: "Opus", badge: "Deep", color: "#818cf8" },
  { id: "haiku", label: "Haiku", badge: "Light", color: "#34d399" },
];

export const EXEC_MODES: ExecModeInfo[] = [
  { id: "headless", label: "Headless", icon: "\u25C8", desc: "Silent background execution" },
  { id: "terminal", label: "Terminal", icon: "\u25A3", desc: "Opens visible terminal window" },
];

export const TASK_TYPES: TaskTypeInfo[] = [
  { id: "skill", label: "Skill", icon: "\u2325", color: "#c9a227" },
  { id: "prompt", label: "Prompt", icon: "\u270E", color: "#818cf8" },
  { id: "command", label: "Command", icon: "\u2318", color: "#34d399" },
  { id: "pipeline", label: "Pipeline", icon: "\u27D0", color: "#f59e0b" },
];

export const CRON_PRESETS: CronPreset[] = [
  { label: "Every 15m", cron: "*/15 * * * *" },
  { label: "Hourly", cron: "0 * * * *" },
  { label: "Every 6h", cron: "0 */6 * * *" },
  { label: "Daily 9am", cron: "0 9 * * *" },
  { label: "Weekdays 8am", cron: "0 8 * * 1-5" },
  { label: "Monday 9am", cron: "0 9 * * 1" },
  { label: "1st of month", cron: "0 9 1 * *" },
];

export const TABS: Tab[] = [
  { id: "dashboard", label: "Dashboard" },
  { id: "jobs", label: "Jobs" },
  { id: "pipelines", label: "Pipelines" },
  { id: "history", label: "History" },
  { id: "library", label: "Library" },
  { id: "terminal", label: "Terminal" },
  { id: "settings", label: "Settings" },
];


export const TERMINAL_APPS = ["Terminal", "iTerm", "Warp", "Ghostty"];
