import { useState } from "react";
import { C, TASK_TYPES, CRON_PRESETS, MODELS, EXEC_MODES } from "@/lib/constants";
import { useAppStore } from "@/store";
import { SectionLabel } from "./SectionLabel";
import { Badge } from "./Badge";
import { Button } from "./Button";
import type { TaskType, ClaudeModel, ExecMode } from "@/lib/types";

interface NewJobModalProps {
  projectId: string;
  projectName: string;
  onClose: () => void;
  onCreate: (job: {
    name: string;
    taskType: TaskType;
    taskRef: string;
    cron: string;
    model: ClaudeModel;
    mode: ExecMode;
  }) => void;
}

export function NewJobModal({ projectId, projectName, onClose, onCreate }: NewJobModalProps) {
  const { globalLibrary, projectLibrary, newJobDefaults } = useAppStore();

  const [name, setName] = useState("");
  const [taskType, setTaskType] = useState<TaskType>(newJobDefaults?.taskType ?? "command");
  const [taskRef, setTaskRef] = useState(newJobDefaults?.taskRef ?? "");
  const [cron, setCron] = useState("0 9 * * *");
  const [model, setModel] = useState<ClaudeModel>("sonnet");
  const [mode, setMode] = useState<ExecMode>("headless");
  const [sourceTab, setSourceTab] = useState<"project" | "global" | "custom">(
    newJobDefaults ? "custom" : "custom"
  );

  const handleCreate = () => {
    if (!name.trim() || !taskRef.trim()) return;
    onCreate({ name, taskType, taskRef, cron, model, mode });
    onClose();
  };

  // Filter library items by current task type
  const filteredGlobal = globalLibrary.filter((s) => s.type === taskType);
  const filteredProject = projectLibrary.filter((s) => s.type === taskType);

  return (
    <div
      className="fixed inset-0 bg-black/70 flex items-center justify-center z-[100]"
      onClick={onClose}
    >
      <div
        onClick={(e) => e.stopPropagation()}
        className="w-[520px] max-h-[80vh] overflow-auto rounded-[10px] p-5 px-6"
        style={{
          background: C.bgCard,
          border: `1px solid ${C.borderActive}`,
        }}
      >
        <div className="text-[15px] font-bold mb-4" style={{ color: C.gold }}>
          New Scheduled Job
        </div>

        {/* Job Name */}
        <SectionLabel>Job Name</SectionLabel>
        <input
          className="w-full px-2.5 py-2 rounded-[5px] text-xs font-mono mb-3.5"
          style={{
            background: C.bg,
            border: `1px solid ${C.border}`,
            color: C.text,
          }}
          placeholder="e.g. Daily Spec Lint"
          value={name}
          onChange={(e) => setName(e.target.value)}
        />

        {/* Task Type */}
        <SectionLabel>Task Type</SectionLabel>
        <div className="flex gap-1.5 mb-3.5">
          {TASK_TYPES.map((t) => (
            <button
              key={t.id}
              onClick={() => {
                setTaskType(t.id);
                setTaskRef("");
                setSourceTab("custom");
              }}
              className="flex-1 py-2.5 text-center rounded-md cursor-pointer font-mono text-[11px]"
              style={{
                background: taskType === t.id ? `${t.color}18` : C.bg,
                border: `1px solid ${taskType === t.id ? `${t.color}50` : C.border}`,
                color: taskType === t.id ? t.color : C.textMuted,
              }}
            >
              <div className="text-lg mb-0.5">{t.icon}</div>
              {t.label}
            </button>
          ))}
        </div>

        {/* Source */}
        <SectionLabel>Source</SectionLabel>
        <div className="flex gap-1.5 mb-1.5">
          <button onClick={() => setSourceTab("custom")}>
            <Badge color={sourceTab === "custom" ? C.gold : C.textDim}>
              Custom
            </Badge>
          </button>
          {filteredProject.length > 0 && (
            <button onClick={() => setSourceTab("project")}>
              <Badge color={sourceTab === "project" ? C.gold : C.textDim}>
                Project ({filteredProject.length})
              </Badge>
            </button>
          )}
          {filteredGlobal.length > 0 && (
            <button onClick={() => setSourceTab("global")}>
              <Badge color={sourceTab === "global" ? C.gold : C.textDim}>
                Global ({filteredGlobal.length})
              </Badge>
            </button>
          )}
        </div>

        {sourceTab === "custom" ? (
          <input
            className="w-full px-2.5 py-2 rounded-[5px] text-xs font-mono mb-3.5"
            style={{
              background: C.bg,
              border: `1px solid ${C.border}`,
              color: C.text,
            }}
            placeholder={
              taskType === "command"
                ? "e.g. cargo test --all"
                : taskType === "prompt"
                  ? "e.g. daily-summary"
                  : taskType === "pipeline"
                    ? "e.g. morning-review"
                    : "e.g. code-review"
            }
            value={taskRef}
            onChange={(e) => setTaskRef(e.target.value)}
          />
        ) : (
          <select
            className="w-full px-2.5 py-2 rounded-[5px] text-xs font-mono mb-3.5"
            style={{
              background: C.bg,
              border: `1px solid ${C.border}`,
              color: C.text,
            }}
            value={taskRef}
            onChange={(e) => setTaskRef(e.target.value)}
          >
            <option value="">Select a {taskType}...</option>
            {(sourceTab === "project" ? filteredProject : filteredGlobal).map((s) => (
              <option key={s.id} value={s.id}>
                {s.name} ({s.scope})
              </option>
            ))}
          </select>
        )}

        {/* Schedule */}
        <SectionLabel>Schedule</SectionLabel>
        <div className="flex flex-wrap gap-1 mb-1.5">
          {CRON_PRESETS.map((p) => (
            <button
              key={p.cron}
              onClick={() => setCron(p.cron)}
              className="rounded px-2 py-1 text-[10px] font-mono cursor-pointer"
              style={{
                background: cron === p.cron ? C.gold : C.bg,
                color: cron === p.cron ? "#000" : C.textDim,
                border: `1px solid ${cron === p.cron ? C.gold : C.border}`,
              }}
            >
              {p.label}
            </button>
          ))}
        </div>
        <input
          className="w-full px-2.5 py-1.5 rounded text-[11px] font-mono mb-3.5"
          style={{
            background: C.bg,
            border: `1px solid ${C.border}`,
            color: C.gold,
          }}
          value={cron}
          onChange={(e) => setCron(e.target.value)}
          placeholder="Custom cron expression"
        />

        {/* Model & Mode */}
        <div className="flex gap-3.5">
          <div className="flex-1">
            <SectionLabel>Model</SectionLabel>
            <div className="flex gap-1">
              {MODELS.map((m) => (
                <button
                  key={m.id}
                  onClick={() => setModel(m.id)}
                  className="flex-1 py-1.5 text-[10px] font-mono rounded cursor-pointer text-center"
                  style={{
                    background: model === m.id ? `${m.color}20` : C.bg,
                    border: `1px solid ${model === m.id ? `${m.color}50` : C.border}`,
                    color: model === m.id ? m.color : C.textMuted,
                  }}
                >
                  {m.label}
                </button>
              ))}
            </div>
          </div>
          <div className="flex-1">
            <SectionLabel>Execution Mode</SectionLabel>
            <div className="flex gap-1">
              {EXEC_MODES.map((em) => (
                <button
                  key={em.id}
                  onClick={() => setMode(em.id)}
                  className="flex-1 py-1.5 text-[10px] font-mono rounded cursor-pointer text-center"
                  style={{
                    background: mode === em.id ? C.goldBg : C.bg,
                    border: `1px solid ${mode === em.id ? `${C.gold}40` : C.border}`,
                    color: mode === em.id ? C.gold : C.textMuted,
                  }}
                >
                  {em.icon} {em.label}
                </button>
              ))}
            </div>
          </div>
        </div>

        {/* Actions */}
        <div className="flex gap-2 mt-5 justify-end">
          <Button onClick={onClose}>Cancel</Button>
          <Button
            variant="primary"
            onClick={handleCreate}
            style={{ opacity: (!name.trim() || !taskRef.trim()) ? 0.5 : 1 }}
          >
            Create & Enable
          </Button>
        </div>
      </div>
    </div>
  );
}
