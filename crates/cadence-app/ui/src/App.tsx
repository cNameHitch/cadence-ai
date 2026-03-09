import { useEffect } from "react";
import { useAppStore } from "@/store";
import { C, TABS } from "@/lib/constants";
import { SectionLabel } from "@/components/SectionLabel";
import { Button } from "@/components/Button";
import { NewJobModal } from "@/components/NewJobModal";
import { DashboardView } from "@/views/DashboardView";
import { JobsView } from "@/views/JobsView";
import { PipelinesView } from "@/views/PipelinesView";
import { LibraryView } from "@/views/LibraryView";
import { HistoryView } from "@/views/HistoryView";
import { TerminalView } from "@/views/TerminalView";
import { SettingsView } from "@/views/SettingsView";

export default function App() {
  const {
    activeProject,
    setActiveProject,
    view,
    setView,
    sidebarCollapsed,
    toggleSidebar,
    showNewJob,
    setShowNewJob,
    getAllActiveJobs,
    getProject,
    projects,
    initialize,
    loading,
  } = useAppStore();

  // Load data from Tauri backend on mount
  useEffect(() => {
    initialize();
  }, [initialize]);

  const project = getProject();
  const allActiveJobs = getAllActiveJobs();

  const renderView = () => {
    switch (view) {
      case "dashboard":
        return <DashboardView />;
      case "jobs":
        return <JobsView />;
      case "pipelines":
        return <PipelinesView />;
      case "history":
        return <HistoryView />;
      case "library":
        return <LibraryView />;
      case "terminal":
        return <TerminalView />;
      case "settings":
        return <SettingsView />;
      default:
        return <DashboardView />;
    }
  };

  return (
    <div className="h-screen flex flex-col overflow-hidden text-[13px]" style={{ background: C.bg, color: C.text }}>
      {/* Title Bar */}
      <div
        className="h-9 flex items-center px-3.5 gap-2 shrink-0"
        style={{
          background: "linear-gradient(180deg, #161618 0%, #0e0e10 100%)",
          borderBottom: `1px solid ${C.border}`,
        }}
      >
        <div
          className="flex-1 text-center text-[11px] tracking-[0.5px]"
          style={{ color: C.textMuted }}
        >
          cadence {"\u2014"} {project?.name || "No Project"} {project?.path ? ` \u2014 ${project.path}` : ""}
        </div>
        <div className="text-[10px]" style={{ color: C.textMuted }}>
          {allActiveJobs.length} active across {projects.length} project{projects.length !== 1 ? "s" : ""}
        </div>
      </div>

      <div className="flex flex-1 overflow-hidden">
        {/* Sidebar */}
        <div
          className="shrink-0 flex flex-col transition-[width] duration-200 overflow-hidden"
          style={{
            width: sidebarCollapsed ? 44 : 180,
            background: "#0a0a0c",
            borderRight: `1px solid ${C.border}`,
          }}
        >
          {/* Sidebar Header */}
          <div
            className="flex items-center justify-between"
            style={{
              padding: sidebarCollapsed ? "10px 8px" : "10px 12px",
              borderBottom: `1px solid ${C.border}`,
            }}
          >
            {!sidebarCollapsed && <SectionLabel className="!mb-0">Projects</SectionLabel>}
            <button
              onClick={toggleSidebar}
              className="cursor-pointer text-sm px-0.5"
              style={{ background: "none", border: "none", color: C.textMuted, fontSize: 14 }}
            >
              {sidebarCollapsed ? "\u25B8" : "\u25C2"}
            </button>
          </div>

          {/* Project List */}
          <div
            className="flex-1 overflow-auto"
            style={{ padding: sidebarCollapsed ? 4 : 6 }}
          >
            {loading && projects.length === 0 ? (
              <div className="text-[10px] text-center py-4" style={{ color: C.textMuted }}>
                Loading...
              </div>
            ) : projects.length === 0 ? (
              <div className="text-[10px] text-center py-4" style={{ color: C.textMuted }}>
                No projects
              </div>
            ) : (
              projects.map((p) => (
                <button
                  key={p.id}
                  onClick={() => setActiveProject(p.id)}
                  className="flex items-center gap-2 w-full mb-0.5 rounded-[5px] cursor-pointer text-left font-mono text-xs transition-all duration-150"
                  style={{
                    padding: sidebarCollapsed ? "8px 6px" : "7px 10px",
                    background: activeProject === p.id ? C.goldBg : "transparent",
                    border: `1px solid ${activeProject === p.id ? `${C.gold}25` : "transparent"}`,
                    color: activeProject === p.id ? C.gold : C.textDim,
                    justifyContent: sidebarCollapsed ? "center" : "flex-start",
                  }}
                >
                  <span className="text-[15px] shrink-0">{p.icon}</span>
                  {!sidebarCollapsed && (
                    <div className="min-w-0 flex-1">
                      <div className="font-semibold whitespace-nowrap overflow-hidden text-ellipsis">
                        {p.name}
                      </div>
                      <div className="text-[9px]" style={{ color: C.textMuted }}>
                        {p.jobCount} job{p.jobCount !== 1 ? "s" : ""}
                      </div>
                    </div>
                  )}
                </button>
              ))
            )}
          </div>

          {/* Sidebar Footer */}
          <div style={{ borderTop: `1px solid ${C.border}`, padding: sidebarCollapsed ? 4 : 6 }}>
            <button
              onClick={async () => {
                try {
                  const { open } = await import("@tauri-apps/plugin-dialog");
                  const selected = await open({ directory: true, title: "Select Project Directory" });
                  if (selected && typeof selected === "string") {
                    useAppStore.getState().openProject(selected);
                  }
                } catch (e) {
                  console.error("Failed to open project dialog:", e);
                }
              }}
              className="flex items-center gap-2 w-full rounded-[5px] cursor-pointer font-mono text-[11px]"
              style={{
                padding: sidebarCollapsed ? "8px 6px" : "7px 10px",
                background: "transparent",
                border: `1px dashed ${C.border}`,
                color: C.textMuted,
                justifyContent: sidebarCollapsed ? "center" : "flex-start",
              }}
            >
              <span className="text-sm">+</span>
              {!sidebarCollapsed && <span>Open Project...</span>}
            </button>

            <div className="mt-1.5">
              <button
                onClick={() => setView("library")}
                className="flex items-center gap-2 w-full rounded-[5px] cursor-pointer font-mono text-[11px]"
                style={{
                  padding: sidebarCollapsed ? "8px 6px" : "7px 10px",
                  background: view === "library" ? C.goldBg : "transparent",
                  border: `1px solid ${view === "library" ? `${C.gold}25` : "transparent"}`,
                  color: view === "library" ? C.gold : C.textMuted,
                  justifyContent: sidebarCollapsed ? "center" : "flex-start",
                }}
              >
                <span className="text-[13px]">{"\u229B"}</span>
                {!sidebarCollapsed && <span>Global</span>}
              </button>
            </div>
          </div>
        </div>

        {/* Main Area */}
        <div className="flex-1 flex flex-col overflow-hidden">
          {/* Tab Bar */}
          <div
            className="flex shrink-0 items-center"
            style={{
              borderBottom: `1px solid ${C.border}`,
              background: "#0c0c0e",
            }}
          >
            {TABS.map((t) => (
              <button
                key={t.id}
                onClick={() => setView(t.id)}
                className="cursor-pointer uppercase tracking-[1.2px] font-mono text-[11px] transition-all duration-150"
                style={{
                  background: view === t.id ? C.bgActive : "transparent",
                  border: "none",
                  borderBottom: `2px solid ${view === t.id ? C.gold : "transparent"}`,
                  color: view === t.id ? C.text : C.textMuted,
                  padding: "9px 16px",
                }}
              >
                {t.label}
              </button>
            ))}
            <div className="flex-1" />
            <Button
              variant="primary"
              onClick={() => setShowNewJob(true)}
              className="mr-3 !text-[10px]"
            >
              + New Job
            </Button>
          </div>

          {/* Content */}
          <div className="flex-1 overflow-auto">{renderView()}</div>
        </div>
      </div>

      {/* New Job Modal */}
      {showNewJob && (
        <NewJobModal
          projectId={activeProject}
          projectName={project?.name || ""}
          onClose={() => setShowNewJob(false)}
          onCreate={async (job) => {
            await useAppStore.getState().createJob({
              ...job,
              project: activeProject,
            });
            setShowNewJob(false);
          }}
        />
      )}
    </div>
  );
}
