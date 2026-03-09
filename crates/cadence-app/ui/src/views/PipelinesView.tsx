import { C, TASK_TYPES } from "@/lib/constants";
import { useAppStore } from "@/store";
import { Badge, ModelBadge, TaskTypeBadge } from "@/components/Badge";
import { Button } from "@/components/Button";
import { SectionLabel } from "@/components/SectionLabel";
import type { Pipeline } from "@/lib/types";

function PipelineCard({ pipeline }: { pipeline: Pipeline }) {
  const { runPipelineNow, deletePipeline } = useAppStore();

  return (
    <div
      className="rounded-lg overflow-hidden mb-3"
      style={{
        background: C.bgCard,
        border: `1px solid ${C.border}`,
      }}
    >
      {/* Pipeline Header */}
      <div
        className="px-4 py-3 flex items-center gap-2.5"
        style={{ borderBottom: `1px solid ${C.border}` }}
      >
        <span className="text-base" style={{ color: C.amber }}>
          {"\u27D0"}
        </span>
        <div className="flex-1">
          <div className="font-bold text-sm">{pipeline.name}</div>
          <div className="text-[11px] text-text-muted">
            {pipeline.steps.length} step{pipeline.steps.length !== 1 ? "s" : ""} {"\u00B7"} On failure:{" "}
            {pipeline.onFailure}
          </div>
          {pipeline.description && (
            <div className="text-[10px] text-text-dim mt-0.5">{pipeline.description}</div>
          )}
        </div>
        <Badge color={C.green}>Active</Badge>
        <Button
          variant="success"
          style={{ fontSize: 10 }}
          onClick={() => runPipelineNow(pipeline.id)}
        >
          {"\u25B6"} Test Run
        </Button>
        <Button
          variant="danger"
          style={{ fontSize: 10 }}
          onClick={() => deletePipeline(pipeline.id)}
        >
          Delete
        </Button>
      </div>

      {/* Pipeline Steps */}
      <div className="px-5 py-4 relative">
        {pipeline.steps.length > 1 && (
          <div
            className="absolute top-4 bottom-4 w-px"
            style={{ left: 34, background: `${C.gold}30` }}
          />
        )}

        {pipeline.steps.map((step, i) => {
          const tt = TASK_TYPES.find((x) => x.id === step.type);
          return (
            <div
              key={step.id}
              className="flex items-start gap-3.5 relative"
              style={{
                marginBottom: i < pipeline.steps.length - 1 ? 20 : 0,
              }}
            >
              <div
                className="w-7 h-7 rounded-md flex items-center justify-center text-[13px] shrink-0 relative z-[1]"
                style={{
                  background: C.bgActive,
                  border: `1px solid ${tt?.color || C.border}`,
                  color: tt?.color || C.textDim,
                }}
              >
                {i + 1}
              </div>

              <div
                className="flex-1 rounded-md px-3.5 py-2.5"
                style={{
                  background: C.bg,
                  border: `1px solid ${C.border}`,
                }}
              >
                <div className="flex items-center gap-1.5 mb-1">
                  <span className="font-semibold">{step.name}</span>
                  <TaskTypeBadge type={step.type} />
                  {step.model && <ModelBadge model={step.model} />}
                </div>
                <div className="text-[11px] text-text-muted font-mono">
                  {step.type === "command"
                    ? `$ ${step.ref}`
                    : `ref: ${step.ref}`}
                </div>
                {step.passOutput && (
                  <div
                    className="text-[10px] mt-1"
                    style={{ color: C.amber }}
                  >
                    {"\u2193"} stdout {"\u2192"} next step
                  </div>
                )}
              </div>
            </div>
          );
        })}
      </div>
    </div>
  );
}

export function PipelinesView() {
  const { getProject, setShowPipelineBuilder, pipelines } = useAppStore();
  const project = getProject();

  return (
    <div className="p-[18px]">
      {/* Header */}
      <div className="flex justify-between items-center mb-4">
        <SectionLabel className="!mb-0">
          Pipelines -- {project?.name}
        </SectionLabel>
        <Button variant="primary" onClick={() => setShowPipelineBuilder(true)}>
          + New Pipeline
        </Button>
      </div>

      {/* Pipeline Cards */}
      {pipelines.length === 0 ? (
        <div
          className="p-8 text-center rounded-lg"
          style={{
            background: C.bgCard,
            border: `1px dashed ${C.border}`,
          }}
        >
          <div className="text-2xl mb-2">{"\u27D0"}</div>
          <div className="text-sm text-text-dim mb-1">No pipelines yet</div>
          <div className="text-[11px] text-text-muted mb-3">
            Pipelines chain multiple tasks together sequentially.
          </div>
          <Button variant="primary" onClick={() => setShowPipelineBuilder(true)}>
            Create Your First Pipeline
          </Button>
        </div>
      ) : (
        pipelines.map((pipeline) => (
          <PipelineCard key={pipeline.id} pipeline={pipeline} />
        ))
      )}

      {/* How Pipelines Work */}
      <div
        className="mt-5 p-3.5 px-4 rounded-md"
        style={{
          background: C.bgCard,
          border: `1px solid ${C.border}`,
        }}
      >
        <SectionLabel className="!mb-1.5">How Pipelines Work</SectionLabel>
        <div className="text-[11px] text-text-dim leading-[1.7]">
          Pipelines chain multiple tasks together sequentially. Each step's
          stdout can be passed to the next step as context. Skills receive it
          as injected context, prompts use{" "}
          <span style={{ color: C.gold }}>
            {"{"}step-N.output{"}"}
          </span>{" "}
          template variables, and commands receive it via stdin pipe. Each
          step can use a different model -- start cheap with Haiku for data
          gathering, escalate to Opus for synthesis.
        </div>
      </div>
    </div>
  );
}
