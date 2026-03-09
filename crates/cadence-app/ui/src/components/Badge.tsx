import { MODELS, TASK_TYPES, C } from "@/lib/constants";
import type { ClaudeModel, TaskType, ExecMode } from "@/lib/types";

// ─── Base Badge ────────────────────────────────────────────────────────────────

interface BadgeProps {
  children: React.ReactNode;
  color?: string;
  bg?: string;
  border?: string;
}

export function Badge({ children, color = C.textDim, bg, border }: BadgeProps) {
  return (
    <span
      className="text-[9px] font-semibold tracking-[0.8px] uppercase px-1.5 py-0.5 rounded-[3px] whitespace-nowrap"
      style={{
        background: bg || `${color}15`,
        border: `1px solid ${border || `${color}30`}`,
        color,
      }}
    >
      {children}
    </span>
  );
}

// ─── Model Badge ───────────────────────────────────────────────────────────────

interface ModelBadgeProps {
  model: ClaudeModel | null;
}

export function ModelBadge({ model }: ModelBadgeProps) {
  const m = MODELS.find((x) => x.id === model);
  if (!m) return null;
  return <Badge color={m.color}>{m.label}</Badge>;
}

// ─── Task Type Badge ───────────────────────────────────────────────────────────

interface TaskTypeBadgeProps {
  type: TaskType;
}

export function TaskTypeBadge({ type }: TaskTypeBadgeProps) {
  const t = TASK_TYPES.find((x) => x.id === type);
  if (!t) return null;
  return (
    <Badge color={t.color}>
      {t.icon} {t.label}
    </Badge>
  );
}

// ─── Mode Badge ────────────────────────────────────────────────────────────────

interface ModeBadgeProps {
  mode: ExecMode;
}

export function ModeBadge({ mode }: ModeBadgeProps) {
  const icon = mode === "terminal" ? "\u25A3" : "\u25C8";
  const color = mode === "terminal" ? C.amber : C.textDim;
  return (
    <Badge color={color}>
      {icon} {mode}
    </Badge>
  );
}
