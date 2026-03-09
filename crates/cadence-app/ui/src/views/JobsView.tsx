import { C, STATUS_STYLES, TASK_TYPES } from "@/lib/constants";
import { parseCronHuman } from "@/lib/cron";
import { useAppStore } from "@/store";
import { Badge, ModelBadge, TaskTypeBadge, ModeBadge } from "@/components/Badge";
import { Toggle } from "@/components/Toggle";
import { Button } from "@/components/Button";
import { SectionLabel } from "@/components/SectionLabel";
import { StatusDot } from "@/components/StatusDot";
import type { JobStatus } from "@/lib/types";

export function JobsView() {
  const { toggleJob, runJobNow, deleteJob, getProjectJobs, getProject } = useAppStore();
  const projectJobs = getProjectJobs();
  const project = getProject();

  return (
    <div className="p-[18px]">
      {/* Header */}
      <div className="flex gap-4 mb-4">
        <SectionLabel className="!mb-0 flex-1">
          All Jobs -- {project?.name}
        </SectionLabel>
        <div className="flex gap-1.5">
          {TASK_TYPES.map((t) => (
            <Badge key={t.id} color={t.color}>
              {t.icon} {projectJobs.filter((j) => j.taskType === t.id).length}
            </Badge>
          ))}
        </div>
      </div>

      {/* Job Grid */}
      <div className="grid grid-cols-2 gap-2">
        {projectJobs.map((job) => {
          const st = job.lastRun
            ? STATUS_STYLES[job.lastRun.status] || STATUS_STYLES.pending
            : STATUS_STYLES.pending;

          return (
            <div
              key={job.id}
              className="rounded-lg p-3.5 px-4"
              style={{
                background: C.bgCard,
                border: `1px solid ${C.border}`,
              }}
            >
              {/* Name + Toggle */}
              <div className="flex items-center gap-2 mb-2">
                <StatusDot
                  status={(job.lastRun?.status as JobStatus) || "pending"}
                />
                <span className="font-bold flex-1">{job.name}</span>
                <Toggle on={job.enabled} onToggle={() => toggleJob(job.id)} />
              </div>

              {/* Description */}
              <div className="text-[11px] text-text-muted mb-2.5">
                {job.description}
              </div>

              {/* Badges */}
              <div className="flex gap-1 flex-wrap mb-2">
                <TaskTypeBadge type={job.taskType} />
                <ModelBadge model={job.model} />
                <ModeBadge mode={job.mode} />
                <Badge color={C.textDim}>{parseCronHuman(job.cron)}</Badge>
              </div>

              {/* Last Run */}
              {job.lastRun && (
                <div
                  className="text-[10px] px-2 py-[5px] rounded mb-2"
                  style={{
                    background: st.bg,
                    border: `1px solid ${st.border}`,
                    color: st.text,
                  }}
                >
                  {job.lastRun.status}: {job.lastRun.output} (
                  {job.lastRun.duration})
                </div>
              )}

              {/* Actions */}
              <div className="flex gap-1">
                <Button
                  variant="success"
                  onClick={() => runJobNow(job.id)}
                  className="flex-1"
                  style={{ fontSize: 10 }}
                >
                  {"\u25B6"} Run
                </Button>
                <Button
                  variant="danger"
                  onClick={() => deleteJob(job.id)}
                  className="flex-1"
                  style={{ fontSize: 10 }}
                >
                  Delete
                </Button>
              </div>
            </div>
          );
        })}
      </div>
    </div>
  );
}
