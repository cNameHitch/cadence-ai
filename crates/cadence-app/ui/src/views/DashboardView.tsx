import { C, STATUS_STYLES, CRON_PRESETS, MODELS, EXEC_MODES } from "@/lib/constants";
import { parseCronHuman, getNextRun, relTime, timeAgo } from "@/lib/cron";
import { useAppStore } from "@/store";
import { Badge, ModelBadge, TaskTypeBadge, ModeBadge } from "@/components/Badge";
import { Toggle } from "@/components/Toggle";
import { Button } from "@/components/Button";
import { SectionLabel } from "@/components/SectionLabel";
import { StatusDot } from "@/components/StatusDot";
import type { Job, JobStatus } from "@/lib/types";

export function DashboardView() {
  const {
    selectedJob,
    setSelectedJob,
    toggleJob,
    runJobNow,
    deleteJob,
    updateJob,
    getProjectJobs,
    getActiveJobs,
    getProject,
    pipelines,
  } = useAppStore();

  const projectJobs = getProjectJobs();
  const activeJobs = getActiveJobs();
  const project = getProject();

  return (
    <div className="p-[18px]">
      {/* Stats Row */}
      <div className="flex gap-2.5 mb-5">
        {[
          {
            label: "Active",
            value: activeJobs.length.toString(),
            sub: `/ ${projectJobs.length} total`,
            color: C.gold,
          },
          {
            label: "Next Run",
            value: activeJobs[0] ? relTime(getNextRun(activeJobs[0].cron)) : "\u2014",
            sub: activeJobs[0]?.name || "",
            color: C.green,
          },
          {
            label: "Last 24h",
            value: `${projectJobs.filter((j) => j.lastRun && Date.now() - j.lastRun.ts < 86400000).length} runs`,
            sub: `${projectJobs.filter((j) => j.lastRun?.status === "failed").length} failed`,
            color: C.purple,
          },
          {
            label: "Pipelines",
            value: pipelines.length.toString(),
            sub: `${pipelines.reduce((acc, p) => acc + p.steps.length, 0)} steps`,
            color: C.amber,
          },
        ].map((s) => (
          <div
            key={s.label}
            className="flex-1 rounded-md p-3 px-3.5"
            style={{
              background: C.bgCard,
              border: `1px solid ${C.border}`,
            }}
          >
            <div className="text-[9px] text-text-muted uppercase tracking-[1.2px] mb-1.5">
              {s.label}
            </div>
            <div className="text-xl font-bold" style={{ color: s.color }}>
              {s.value}
            </div>
            <div className="text-[10px] text-text-muted mt-0.5">{s.sub}</div>
          </div>
        ))}
      </div>

      {/* Job List */}
      <SectionLabel>Scheduled Jobs -- {project?.name}</SectionLabel>
      <div className="flex flex-col gap-0.5">
        {projectJobs.map((job) => (
          <JobRow
            key={job.id}
            job={job}
            isOpen={selectedJob === job.id}
            onSelect={() => setSelectedJob(selectedJob === job.id ? null : job.id)}
            onToggle={() => toggleJob(job.id)}
            onRunNow={() => runJobNow(job.id)}
            onDelete={() => deleteJob(job.id)}
            onUpdate={(patch) => updateJob(job.id, patch)}
          />
        ))}
      </div>

    </div>
  );
}

// ─── Job Row ───────────────────────────────────────────────────────────────────

interface JobRowProps {
  job: Job;
  isOpen: boolean;
  onSelect: () => void;
  onToggle: () => void;
  onRunNow: () => void;
  onDelete: () => void;
  onUpdate: (patch: { cron?: string; model?: string; mode?: string }) => void;
}

function JobRow({ job, isOpen, onSelect, onToggle, onRunNow, onDelete, onUpdate }: JobRowProps) {
  const st = job.lastRun
    ? STATUS_STYLES[job.lastRun.status] || STATUS_STYLES.pending
    : STATUS_STYLES.pending;
  const next = job.enabled ? getNextRun(job.cron) : null;

  return (
    <div
      onClick={onSelect}
      className="rounded-md p-2.5 px-3.5 cursor-pointer transition-all duration-150"
      style={{
        background: isOpen ? C.bgActive : C.bgCard,
        border: `1px solid ${isOpen ? C.borderActive : C.border}`,
      }}
    >
      {/* Summary Row */}
      <div className="flex items-center gap-2.5">
        <StatusDot status={(job.lastRun?.status as JobStatus) || "pending"} />
        <div className="flex-1 min-w-0">
          <div className="flex items-center gap-1.5 flex-wrap">
            <span
              className="font-semibold"
              style={{ color: job.enabled ? C.text : C.textMuted }}
            >
              {job.name}
            </span>
            <TaskTypeBadge type={job.taskType} />
            <ModelBadge model={job.model} />
            {job.mode === "terminal" && <ModeBadge mode="terminal" />}
          </div>
          <div className="text-[11px] text-text-muted mt-0.5">
            {job.description}
          </div>
        </div>
        <div className="text-right shrink-0 min-w-[90px]">
          <div className="text-[11px] text-text-dim">
            {parseCronHuman(job.cron)}
          </div>
          {next && (
            <div className="text-[10px] text-text-muted mt-px">
              next: {relTime(next)}
            </div>
          )}
          {job.lastRun && (
            <div className="text-[10px] mt-px" style={{ color: st.text }}>
              {timeAgo(job.lastRun.ts)}
            </div>
          )}
        </div>
        <Toggle on={job.enabled} onToggle={onToggle} />
      </div>

      {/* Expanded Detail */}
      {isOpen && (
        <div className="mt-3 pt-3" style={{ borderTop: `1px solid ${C.border}` }}>
          <div className="flex gap-4">
            {/* Schedule */}
            <div className="flex-1">
              <SectionLabel>Schedule</SectionLabel>
              <div className="flex flex-wrap gap-[3px]">
                {CRON_PRESETS.map((p) => (
                  <button
                    key={p.cron}
                    onClick={(e) => { e.stopPropagation(); onUpdate({ cron: p.cron }); }}
                    className="rounded px-[7px] py-[3px] text-[10px] font-mono cursor-pointer"
                    style={{
                      background: job.cron === p.cron ? C.gold : C.bgCard,
                      color: job.cron === p.cron ? "#000" : C.textDim,
                      border: `1px solid ${job.cron === p.cron ? C.gold : C.border}`,
                    }}
                  >
                    {p.label}
                  </button>
                ))}
              </div>
              <div
                className="mt-2 px-2 py-[5px] rounded text-[11px] font-mono"
                style={{
                  background: C.bg,
                  border: `1px solid ${C.border}`,
                  color: C.gold,
                }}
              >
                crontab: {job.cron}
              </div>
            </div>

            {/* Configuration */}
            <div className="flex-1">
              <SectionLabel>Configuration</SectionLabel>
              <div className="flex gap-1.5 mb-2">
                {MODELS.map((m) => (
                  <button
                    key={m.id}
                    onClick={(e) => { e.stopPropagation(); onUpdate({ model: m.id }); }}
                    className="flex-1 py-1 text-[10px] font-mono rounded cursor-pointer text-center"
                    style={{
                      background: job.model === m.id ? `${m.color}20` : C.bgCard,
                      border: `1px solid ${job.model === m.id ? `${m.color}50` : C.border}`,
                      color: job.model === m.id ? m.color : C.textMuted,
                    }}
                  >
                    {m.label}
                  </button>
                ))}
              </div>
              <div className="flex gap-1.5">
                {EXEC_MODES.map((em) => (
                  <button
                    key={em.id}
                    onClick={(e) => { e.stopPropagation(); onUpdate({ mode: em.id }); }}
                    className="flex-1 py-1 text-[10px] font-mono rounded cursor-pointer text-center"
                    style={{
                      background: job.mode === em.id ? C.goldBg : C.bgCard,
                      border: `1px solid ${job.mode === em.id ? `${C.gold}40` : C.border}`,
                      color: job.mode === em.id ? C.gold : C.textMuted,
                    }}
                  >
                    {em.icon} {em.label}
                  </button>
                ))}
              </div>
            </div>

            {/* Actions */}
            <div className="flex flex-col gap-1">
              <Button
                variant="success"
                onClick={(e) => {
                  e.stopPropagation();
                  onRunNow();
                }}
              >
                {"\u25B6"} Run Now
              </Button>
              <Button
                variant="danger"
                onClick={(e) => {
                  e.stopPropagation();
                  onDelete();
                }}
              >
                Delete
              </Button>
            </div>
          </div>

          {/* Last Run */}
          {job.lastRun && (
            <div
              className="mt-2.5 px-2.5 py-1.5 rounded text-[11px] flex gap-3"
              style={{
                background: C.bg,
                border: `1px solid ${st.border}`,
                color: st.text,
              }}
            >
              <span>Last: {job.lastRun.status}</span>
              <span className="text-text-muted">
                Duration: {job.lastRun.duration}
              </span>
              <span className="text-text-muted flex-1">
                {job.lastRun.output}
              </span>
            </div>
          )}
        </div>
      )}
    </div>
  );
}
