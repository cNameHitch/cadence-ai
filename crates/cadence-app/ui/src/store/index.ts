import { create } from "zustand";
import type {
  Job,
  ViewId,
  TerminalLine,
  Project,
  Pipeline,
  LibraryItem,
  AppSettings,
  LaunchdStatus,
  TaskType,
  ClaudeModel,
  ExecMode,
} from "@/lib/types";

interface CreateJobRequest {
  name: string;
  description?: string;
  cron: string;
  taskType: TaskType;
  taskRef: string;
  model?: ClaudeModel;
  mode?: ExecMode;
  project: string;
}

interface AppStore {
  // Navigation
  activeProject: string;
  view: ViewId;
  sidebarCollapsed: boolean;
  selectedJob: string | null;
  showNewJob: boolean;
  showPipelineBuilder: boolean;
  newJobDefaults: { taskType: TaskType; taskRef: string } | null;

  // Data
  projects: Project[];
  jobs: Job[];
  pipelines: Pipeline[];
  globalLibrary: LibraryItem[];
  projectLibrary: LibraryItem[];
  settings: AppSettings | null;
  launchdStatus: LaunchdStatus | null;
  termLines: TerminalLine[];
  loading: boolean;
  initialized: boolean;

  // Navigation actions
  setActiveProject: (id: string) => void;
  setView: (view: ViewId) => void;
  toggleSidebar: () => void;
  setSelectedJob: (id: string | null) => void;
  setShowNewJob: (show: boolean) => void;
  setShowPipelineBuilder: (show: boolean) => void;
  setNewJobDefaults: (defaults: { taskType: TaskType; taskRef: string } | null) => void;

  // Data actions
  loadProjects: () => Promise<void>;
  loadJobs: (projectId: string) => Promise<void>;
  loadPipelines: (projectId: string) => Promise<void>;
  loadGlobalLibrary: () => Promise<void>;
  loadProjectLibrary: (projectId: string) => Promise<void>;
  loadSettings: () => Promise<void>;
  saveSettings: (settings: AppSettings) => Promise<void>;
  getLaunchdStatus: () => Promise<void>;
  syncLaunchd: () => Promise<void>;
  uninstallLaunchd: () => Promise<void>;
  openProject: (path: string) => Promise<void>;
  createJob: (request: CreateJobRequest) => Promise<void>;
  updateJob: (id: string, patch: { name?: string; description?: string; cron?: string; model?: string; mode?: string; enabled?: boolean }) => Promise<void>;
  deleteJob: (id: string) => Promise<void>;
  deletePipeline: (id: string) => Promise<void>;
  toggleJob: (id: string) => void;
  runJobNow: (id: string) => void;
  runPipelineNow: (id: string) => void;
  addTermLine: (line: TerminalLine) => void;
  clearTermLines: () => void;
  initialize: () => Promise<void>;

  // Computed helpers
  getProjectJobs: () => Job[];
  getActiveJobs: () => Job[];
  getAllActiveJobs: () => Job[];
  getProject: () => Project | undefined;
}

async function tauriInvoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  if (typeof window !== "undefined" && "__TAURI_INTERNALS__" in window) {
    const { invoke } = await import("@tauri-apps/api/core");
    return invoke<T>(cmd, args);
  }
  throw new Error("Not in Tauri");
}

export const useAppStore = create<AppStore>((set, get) => ({
  // Navigation
  activeProject: "",
  view: "dashboard",
  sidebarCollapsed: false,
  selectedJob: null,
  showNewJob: false,
  showPipelineBuilder: false,
  newJobDefaults: null,

  // Data — starts empty, loaded from backend
  projects: [],
  jobs: [],
  pipelines: [],
  globalLibrary: [],
  projectLibrary: [],
  settings: null,
  launchdStatus: null,
  loading: false,
  initialized: false,
  termLines: [
    { type: "system", text: "cadence v1.0.0 \u2014 Claude Automation Platform" },
    { type: "prompt", text: "Connecting to backend..." },
  ],

  // Navigation actions
  setActiveProject: (id) => {
    set({ activeProject: id, selectedJob: null });
    get().loadJobs(id);
    get().loadPipelines(id);
    get().loadProjectLibrary(id);
  },
  setView: (view) => set({ view }),
  toggleSidebar: () => set((s) => ({ sidebarCollapsed: !s.sidebarCollapsed })),
  setSelectedJob: (id) => set({ selectedJob: id }),
  setShowNewJob: (show) => set({ showNewJob: show, ...(!show ? { newJobDefaults: null } : {}) }),
  setShowPipelineBuilder: (show) => set({ showPipelineBuilder: show }),
  setNewJobDefaults: (defaults) => set({ newJobDefaults: defaults }),

  // Initialize: load projects from backend, select first one
  initialize: async () => {
    if (get().initialized) return;
    try {
      set({ loading: true });
      await get().loadProjects();
      await get().loadGlobalLibrary();
      await get().loadSettings();
      const { projects, addTermLine } = get();
      if (projects.length > 0) {
        const firstProject = projects[0].id;
        set({ activeProject: firstProject });
        await Promise.all([
          get().loadJobs(firstProject),
          get().loadPipelines(firstProject),
          get().loadProjectLibrary(firstProject),
        ]);
      }
      get().getLaunchdStatus().catch(() => {});
      addTermLine({
        type: "success",
        text: `Loaded ${projects.length} project${projects.length !== 1 ? "s" : ""}`,
      });
      addTermLine({ type: "prompt", text: "Watching for schedule triggers..." });
      set({ initialized: true, loading: false });
    } catch (e) {
      get().addTermLine({ type: "error", text: `Init failed: ${e}` });
      set({ loading: false, initialized: true });
    }
  },

  // Load projects from Tauri backend
  loadProjects: async () => {
    try {
      const projects = await tauriInvoke<Project[]>("list_projects");
      const withIcons = projects.map((p) => ({
        ...p,
        icon: p.icon || p.name.charAt(0).toUpperCase(),
      }));
      set({ projects: withIcons });
    } catch (e) {
      console.error("Failed to load projects:", e);
      get().addTermLine({ type: "error", text: `Failed to load projects: ${e}` });
    }
  },

  // Load jobs for a specific project from Tauri backend
  loadJobs: async (projectId: string) => {
    try {
      const jobs = await tauriInvoke<Job[]>("list_jobs", { projectId });
      set((s) => ({
        jobs: [
          ...s.jobs.filter((j) => j.project !== projectId),
          ...jobs,
        ],
      }));
    } catch (e) {
      console.error("Failed to load jobs:", e);
      get().addTermLine({ type: "error", text: `Failed to load jobs: ${e}` });
    }
  },

  // Load pipelines for a project
  loadPipelines: async (projectId: string) => {
    try {
      const pipelines = await tauriInvoke<Pipeline[]>("list_pipelines", { projectId });
      set({ pipelines });
    } catch (e) {
      console.error("Failed to load pipelines:", e);
    }
  },

  // Load global library items
  loadGlobalLibrary: async () => {
    try {
      const items = await tauriInvoke<LibraryItem[]>("list_global_library");
      set({ globalLibrary: items });
    } catch (e) {
      console.error("Failed to load global library:", e);
    }
  },

  // Load project-scoped library items
  loadProjectLibrary: async (projectId: string) => {
    try {
      const items = await tauriInvoke<LibraryItem[]>("list_project_library", { projectId });
      set({ projectLibrary: items });
    } catch (e) {
      console.error("Failed to load project library:", e);
    }
  },

  // Load settings from backend
  loadSettings: async () => {
    try {
      const settings = await tauriInvoke<AppSettings>("get_settings");
      set({ settings });
    } catch (e) {
      console.error("Failed to load settings:", e);
    }
  },

  // Save settings to backend
  saveSettings: async (settings: AppSettings) => {
    try {
      const saved = await tauriInvoke<AppSettings>("update_settings", { settings });
      set({ settings: saved });
      get().addTermLine({ type: "success", text: "Settings saved" });
    } catch (e) {
      get().addTermLine({ type: "error", text: `Failed to save settings: ${e}` });
    }
  },

  // Get launchd status
  getLaunchdStatus: async () => {
    try {
      const status = await tauriInvoke<LaunchdStatus>("get_launchd_status");
      set({ launchdStatus: status });
    } catch (e) {
      console.error("Failed to get launchd status:", e);
    }
  },

  // Sync all launchd agents
  syncLaunchd: async () => {
    try {
      get().addTermLine({ type: "info", text: "Syncing launchd agents..." });
      const status = await tauriInvoke<LaunchdStatus>("sync_launchd");
      set({ launchdStatus: status });
      get().addTermLine({ type: "success", text: `Synced: ${status.totalAgents} agents loaded` });
    } catch (e) {
      get().addTermLine({ type: "error", text: `Sync failed: ${e}` });
    }
  },

  // Uninstall all launchd agents
  uninstallLaunchd: async () => {
    try {
      get().addTermLine({ type: "warn", text: "Uninstalling all launchd agents..." });
      await tauriInvoke("uninstall_launchd");
      set({ launchdStatus: { totalAgents: 0, activeAgents: 0 } });
      get().addTermLine({ type: "success", text: "All agents uninstalled" });
    } catch (e) {
      get().addTermLine({ type: "error", text: `Uninstall failed: ${e}` });
    }
  },

  // Open/register a project by path
  openProject: async (path: string) => {
    try {
      await tauriInvoke("open_project", { path });
      await get().loadProjects();
      const { projects } = get();
      // Select the newly added project
      const newProject = projects.find((p) => p.path === path);
      if (newProject) {
        get().setActiveProject(newProject.id);
      }
      get().addTermLine({ type: "success", text: `Opened project: ${path}` });
    } catch (e) {
      get().addTermLine({ type: "error", text: `Failed to open project: ${e}` });
    }
  },

  // Create a new job
  createJob: async (request: CreateJobRequest) => {
    try {
      // Map frontend field names to backend expected names
      const payload = {
        name: request.name,
        description: request.description || "",
        cron: request.cron,
        task_type: request.taskType,
        task_ref: request.taskRef,
        model: request.model || null,
        mode: request.mode || "headless",
        project: request.project,
      };
      await tauriInvoke("create_job", { request: payload });
      await get().loadJobs(request.project);
      get().addTermLine({ type: "success", text: `Created job: ${request.name}` });
    } catch (e) {
      get().addTermLine({ type: "error", text: `Failed to create job: ${e}` });
    }
  },

  // Update an existing job
  updateJob: async (id, patch) => {
    try {
      const request = { id, ...patch };
      await tauriInvoke("update_job", { request });
      await get().loadJobs(get().activeProject);
      get().addTermLine({ type: "success", text: `Updated job` });
    } catch (e) {
      get().addTermLine({ type: "error", text: `Failed to update job: ${e}` });
    }
  },

  // Delete a job
  deleteJob: async (id: string) => {
    try {
      const { jobs, activeProject, addTermLine } = get();
      const job = jobs.find((j) => j.id === id);
      await tauriInvoke("delete_job", { jobId: id });
      set({ jobs: jobs.filter((j) => j.id !== id) });
      addTermLine({ type: "warn", text: `Deleted job: ${job?.name || id}` });
      await get().loadJobs(activeProject);
    } catch (e) {
      get().addTermLine({ type: "error", text: `Failed to delete job: ${e}` });
    }
  },

  // Delete a pipeline
  deletePipeline: async (id: string) => {
    try {
      const { pipelines, activeProject, addTermLine } = get();
      const pipeline = pipelines.find((p) => p.id === id);
      await tauriInvoke("delete_pipeline", { pipelineId: id });
      set({ pipelines: pipelines.filter((p) => p.id !== id) });
      addTermLine({ type: "warn", text: `Deleted pipeline: ${pipeline?.name || id}` });
      await get().loadPipelines(activeProject);
    } catch (e) {
      get().addTermLine({ type: "error", text: `Failed to delete pipeline: ${e}` });
    }
  },

  // Toggle a job's enabled state via Tauri backend
  toggleJob: (id) => {
    const { jobs, addTermLine } = get();
    const job = jobs.find((j) => j.id === id);
    if (!job) return;
    const next = !job.enabled;

    // Optimistic update
    set({
      jobs: jobs.map((j) => (j.id === id ? { ...j, enabled: next } : j)),
    });
    addTermLine({
      type: next ? "success" : "warn",
      text: `${next ? "\u25B6 Enabled" : "\u23F8 Disabled"}: ${job.name}`,
    });

    // Call backend
    tauriInvoke("toggle_job", { jobId: id, enabled: next }).catch((e) => {
      addTermLine({ type: "error", text: `Toggle failed: ${e}` });
      // Revert on failure
      set({
        jobs: get().jobs.map((j) => (j.id === id ? { ...j, enabled: !next } : j)),
      });
    });
  },

  // Run a job immediately via Tauri backend
  runJobNow: (id) => {
    const { jobs, addTermLine } = get();
    const job = jobs.find((j) => j.id === id);
    if (!job) return;

    addTermLine({ type: "info", text: `\u25B6 Running ${job.name}...` });

    set({
      jobs: jobs.map((j) =>
        j.id === id
          ? { ...j, lastRun: { status: "running" as const, ts: Date.now(), duration: "\u2014", output: "Executing..." } }
          : j,
      ),
    });

    tauriInvoke<string>("run_job_now", { jobId: id })
      .then((result) => {
        addTermLine({ type: "success", text: `\u2713 ${job.name}: ${result}` });
        get().loadJobs(job.project);
      })
      .catch((e) => {
        addTermLine({ type: "error", text: `\u2717 ${job.name}: ${e}` });
        set({
          jobs: get().jobs.map((j) =>
            j.id === id
              ? { ...j, lastRun: { status: "failed" as const, ts: Date.now(), duration: "0s", output: String(e) } }
              : j,
          ),
        });
      });
  },

  // Run a pipeline immediately
  runPipelineNow: (id) => {
    const { pipelines, addTermLine } = get();
    const pipeline = pipelines.find((p) => p.id === id);
    if (!pipeline) return;

    addTermLine({ type: "info", text: `\u25B6 Running pipeline ${pipeline.name}...` });

    tauriInvoke<string>("run_pipeline_now", { pipelineId: id })
      .then((result) => {
        addTermLine({ type: "success", text: `\u2713 Pipeline ${pipeline.name}: ${result}` });
      })
      .catch((e) => {
        addTermLine({ type: "error", text: `\u2717 Pipeline ${pipeline.name}: ${e}` });
      });
  },

  addTermLine: (line) =>
    set((s) => ({ termLines: [...s.termLines.slice(-80), line] })),

  clearTermLines: () => set({ termLines: [] }),

  // Computed helpers
  getProjectJobs: () => {
    const { jobs, activeProject } = get();
    return jobs.filter((j) => j.project === activeProject);
  },
  getActiveJobs: () => {
    const { jobs, activeProject } = get();
    return jobs.filter((j) => j.project === activeProject && j.enabled);
  },
  getAllActiveJobs: () => {
    const { jobs } = get();
    return jobs.filter((j) => j.enabled);
  },
  getProject: () => {
    const { projects, activeProject } = get();
    return projects.find((p) => p.id === activeProject);
  },
}));
