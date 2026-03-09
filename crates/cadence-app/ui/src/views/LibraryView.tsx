import { C, TASK_TYPES } from "@/lib/constants";
import { useAppStore } from "@/store";
import { Badge, TaskTypeBadge } from "@/components/Badge";
import { Button } from "@/components/Button";
import { SectionLabel } from "@/components/SectionLabel";
import type { LibraryItem } from "@/lib/types";

function LibraryItemRow({ item }: { item: LibraryItem }) {
  const { setShowNewJob, setNewJobDefaults } = useAppStore();
  const tt = TASK_TYPES.find((x) => x.id === item.type);
  const iconMap: Record<string, string> = {
    wand: "\u2325",
    "message-square": "\u270E",
    terminal: "\u2318",
    "git-branch": "\u27D0",
  };
  const displayIcon = iconMap[item.icon] || item.icon || tt?.icon || "\u2022";

  return (
    <div
      className="flex items-center gap-2.5 px-3.5 py-2.5 rounded-md"
      style={{
        background: C.bgCard,
        border: `1px solid ${C.border}`,
      }}
    >
      <span className="text-base" style={{ color: tt?.color }}>
        {displayIcon}
      </span>
      <div className="flex-1">
        <div className="font-semibold">{item.name}</div>
        <div className="text-[10px] text-text-muted">
          id: {item.id}
          {item.description && ` \u2014 ${item.description}`}
        </div>
      </div>
      <TaskTypeBadge type={item.type} />
      <Badge color={item.scope === "global" ? C.textMuted : C.gold}>
        {item.scope === "global" ? "Global" : "Project"}
      </Badge>
      <Button
        variant="default"
        style={{ fontSize: 10 }}
        onClick={() => {
          setNewJobDefaults({ taskType: item.type, taskRef: item.id });
          setShowNewJob(true);
        }}
      >
        Use in Job
      </Button>
    </div>
  );
}

export function LibraryView() {
  const { getProject, globalLibrary, projectLibrary } = useAppStore();
  const project = getProject();

  return (
    <div className="p-[18px]">
      {/* Global Library */}
      <SectionLabel>Global Skills, Prompts & Commands</SectionLabel>
      {globalLibrary.length === 0 ? (
        <div
          className="p-5 text-center rounded-md text-xs text-text-muted mb-4"
          style={{
            background: C.bgCard,
            border: `1px dashed ${C.border}`,
          }}
        >
          <div className="mb-1">No global library items</div>
          <div className="text-[10px]">
            Add skills, prompts, or commands to ~/.cadence/global/
          </div>
        </div>
      ) : (
        <div className="flex flex-col gap-[3px]">
          {globalLibrary.map((item) => (
            <LibraryItemRow key={item.id} item={item} />
          ))}
        </div>
      )}

      {/* Project Library */}
      <SectionLabel className="mt-6">
        Project Library -- {project?.name}
      </SectionLabel>
      {projectLibrary.length === 0 ? (
        <div
          className="p-5 text-center rounded-md text-xs text-text-muted"
          style={{
            background: C.bgCard,
            border: `1px dashed ${C.border}`,
          }}
        >
          <div className="mb-1">No project-specific library items</div>
          <div className="text-[10px]">
            Add skills, prompts, or commands to your project's .cadence/ directory
          </div>
        </div>
      ) : (
        <div className="flex flex-col gap-[3px]">
          {projectLibrary.map((item) => (
            <LibraryItemRow key={item.id} item={item} />
          ))}
        </div>
      )}
    </div>
  );
}
