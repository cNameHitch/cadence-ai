import { useState, useEffect, useCallback } from "react";
import { C, STATUS_STYLES } from "@/lib/constants";
import { useAppStore } from "@/store";
import { SectionLabel } from "@/components/SectionLabel";
import { StatusDot } from "@/components/StatusDot";
import type { HistoryEntry, RunDetail } from "@/lib/types";

async function tauriInvoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  const { invoke } = await import("@tauri-apps/api/core");
  return invoke<T>(cmd, args);
}

function formatDuration(ms: number | null): string {
  if (ms == null) return "\u2014";
  if (ms < 1000) return `${ms}ms`;
  const s = Math.round(ms / 1000);
  if (s < 60) return `${s}s`;
  return `${Math.floor(s / 60)}m ${s % 60}s`;
}

function formatTime(iso: string): string {
  const d = new Date(iso);
  return d.toLocaleString(undefined, {
    month: "short",
    day: "numeric",
    hour: "2-digit",
    minute: "2-digit",
    second: "2-digit",
  });
}

export function HistoryView() {
  const { activeProject, getProject } = useAppStore();
  const project = getProject();
  const [entries, setEntries] = useState<HistoryEntry[]>([]);
  const [loading, setLoading] = useState(true);
  const [selectedRun, setSelectedRun] = useState<HistoryEntry | null>(null);

  const loadHistory = useCallback(async () => {
    if (!activeProject) return;
    try {
      setLoading(true);
      const data = await tauriInvoke<HistoryEntry[]>("get_history", {
        projectId: activeProject,
        limit: 100,
      });
      setEntries(data);
    } catch (e) {
      console.error("Failed to load history:", e);
    } finally {
      setLoading(false);
    }
  }, [activeProject]);

  useEffect(() => {
    loadHistory();
  }, [loadHistory]);

  return (
    <div className="p-[18px]">
      <div className="flex items-center justify-between mb-1">
        <SectionLabel className="!mb-0">Execution History -- {project?.name}</SectionLabel>
        <button
          onClick={loadHistory}
          className="text-[10px] font-mono px-2 py-1 rounded cursor-pointer"
          style={{
            background: C.bgCard,
            border: `1px solid ${C.border}`,
            color: C.textDim,
          }}
        >
          Refresh
        </button>
      </div>

      {loading ? (
        <div className="text-center py-12 text-[12px]" style={{ color: C.textMuted }}>
          Loading history...
        </div>
      ) : entries.length === 0 ? (
        <div
          className="text-center py-12 text-[12px] rounded-md"
          style={{ color: C.textMuted, background: C.bgCard, border: `1px solid ${C.border}` }}
        >
          No execution history yet. Run a job to see results here.
        </div>
      ) : (
        <div className="flex flex-col gap-[3px]">
          {entries.map((entry, i) => {
            const st = STATUS_STYLES[entry.status as keyof typeof STATUS_STYLES] || STATUS_STYLES.pending;
            return (
              <div
                key={`${entry.jobId}-${entry.startedAt}-${i}`}
                onClick={() => setSelectedRun(entry)}
                className="flex items-center gap-2.5 py-[7px] px-3 rounded-[5px] cursor-pointer transition-all duration-100"
                style={{
                  background: st.bg,
                  border: `1px solid ${st.border}`,
                }}
                onMouseEnter={(e) => {
                  e.currentTarget.style.opacity = "0.85";
                }}
                onMouseLeave={(e) => {
                  e.currentTarget.style.opacity = "1";
                }}
              >
                <StatusDot status={entry.status as any} />
                <span
                  className="min-w-[130px] font-semibold text-xs"
                  style={{ color: st.text }}
                >
                  {entry.jobName}
                </span>
                <span className="text-[10px] font-mono px-1.5 py-0.5 rounded"
                  style={{ background: C.bgCard, color: C.textDim, border: `1px solid ${C.border}` }}>
                  {entry.status}
                </span>
                {entry.exitCode != null && (
                  <span className="text-[10px] font-mono" style={{ color: C.textMuted }}>
                    exit:{entry.exitCode}
                  </span>
                )}
                <span className="flex-1 text-[11px] text-text-dim truncate">
                  {entry.outputPreview || entry.errorMessage || ""}
                </span>
                <span className="text-[10px] text-text-muted shrink-0">
                  {formatDuration(entry.durationMs)}
                </span>
                <span className="text-[10px] text-text-muted shrink-0">
                  {formatTime(entry.startedAt)}
                </span>
              </div>
            );
          })}
        </div>
      )}

      {selectedRun && (
        <RunDetailModal
          entry={selectedRun}
          projectId={activeProject}
          onClose={() => setSelectedRun(null)}
        />
      )}
    </div>
  );
}

// ─── Run Detail Modal ─────────────────────────────────────────────────────────

function RunDetailModal({
  entry,
  projectId,
  onClose,
}: {
  entry: HistoryEntry;
  projectId: string;
  onClose: () => void;
}) {
  const [detail, setDetail] = useState<RunDetail | null>(null);
  const [loading, setLoading] = useState(true);
  const [activeTab, setActiveTab] = useState<"result" | "stdout" | "stderr">("result");

  useEffect(() => {
    (async () => {
      try {
        setLoading(true);
        const data = await tauriInvoke<RunDetail>("get_run_detail", {
          projectId,
          jobId: entry.jobId,
          startedAt: entry.startedAt,
        });
        setDetail(data);
        // Auto-select first available tab
        if (data.result) setActiveTab("result");
        else if (data.stdout) setActiveTab("stdout");
        else if (data.stderr) setActiveTab("stderr");
      } catch (e) {
        console.error("Failed to load run detail:", e);
      } finally {
        setLoading(false);
      }
    })();
  }, [entry, projectId]);

  const st = STATUS_STYLES[entry.status as keyof typeof STATUS_STYLES] || STATUS_STYLES.pending;

  const tabs = [
    { id: "result" as const, label: "Result", available: !!detail?.result },
    { id: "stdout" as const, label: "Stdout", available: !!detail?.stdout },
    { id: "stderr" as const, label: "Stderr", available: !!detail?.stderr },
  ];

  const activeContent =
    activeTab === "result" ? detail?.result :
    activeTab === "stdout" ? detail?.stdout :
    detail?.stderr;

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center"
      style={{ background: "rgba(0,0,0,0.6)" }}
      onClick={onClose}
    >
      <div
        className="rounded-lg w-[700px] max-h-[80vh] flex flex-col"
        style={{ background: C.bg, border: `1px solid ${C.border}` }}
        onClick={(e) => e.stopPropagation()}
      >
        {/* Header */}
        <div
          className="flex items-center gap-3 px-5 py-3.5 shrink-0"
          style={{ borderBottom: `1px solid ${C.border}` }}
        >
          <StatusDot status={entry.status as any} />
          <div className="flex-1 min-w-0">
            <div className="font-semibold text-sm" style={{ color: C.text }}>
              {entry.jobName}
            </div>
            <div className="text-[11px]" style={{ color: C.textMuted }}>
              {formatTime(entry.startedAt)}
            </div>
          </div>
          <div className="flex items-center gap-2">
            <span
              className="text-[10px] font-mono px-2 py-0.5 rounded"
              style={{ background: st.bg, color: st.text, border: `1px solid ${st.border}` }}
            >
              {entry.status}
            </span>
            <span className="text-[10px] font-mono" style={{ color: C.textDim }}>
              {formatDuration(entry.durationMs)}
            </span>
            {entry.exitCode != null && (
              <span className="text-[10px] font-mono" style={{ color: C.textMuted }}>
                exit:{entry.exitCode}
              </span>
            )}
          </div>
          <button
            onClick={onClose}
            className="text-lg cursor-pointer px-1"
            style={{ background: "none", border: "none", color: C.textMuted }}
          >
            {"\u2715"}
          </button>
        </div>

        {/* Error message banner */}
        {entry.errorMessage && (
          <div
            className="px-5 py-2 text-[11px] font-mono"
            style={{
              background: C.redBg,
              borderBottom: `1px solid ${C.redBorder}`,
              color: C.red,
            }}
          >
            {entry.errorMessage}
          </div>
        )}

        {loading ? (
          <div className="flex-1 flex items-center justify-center py-16">
            <span className="text-[12px]" style={{ color: C.textMuted }}>Loading...</span>
          </div>
        ) : (
          <>
            {/* Tabs */}
            <div
              className="flex shrink-0 px-5 gap-1 pt-2"
              style={{ borderBottom: `1px solid ${C.border}` }}
            >
              {tabs.map((tab) => (
                <button
                  key={tab.id}
                  disabled={!tab.available}
                  onClick={() => tab.available && setActiveTab(tab.id)}
                  className="text-[11px] font-mono px-3 py-1.5 rounded-t cursor-pointer"
                  style={{
                    background: activeTab === tab.id ? C.bgCard : "transparent",
                    border: "none",
                    borderBottom: activeTab === tab.id ? `2px solid ${C.gold}` : "2px solid transparent",
                    color: !tab.available ? C.textMuted : activeTab === tab.id ? C.text : C.textDim,
                    opacity: tab.available ? 1 : 0.4,
                    cursor: tab.available ? "pointer" : "default",
                  }}
                >
                  {tab.label}
                </button>
              ))}
            </div>

            {/* Content */}
            <div className="flex-1 overflow-auto p-5">
              {activeContent ? (
                <pre
                  className="text-[11px] font-mono leading-relaxed whitespace-pre-wrap break-words"
                  style={{ color: C.textDim }}
                >
                  {activeContent}
                </pre>
              ) : (
                <div className="text-center py-8 text-[12px]" style={{ color: C.textMuted }}>
                  No output available for this run.
                </div>
              )}
            </div>
          </>
        )}
      </div>
    </div>
  );
}
