import { useCallback } from "react";
import type { Job, Pipeline, AppSettings } from "@/lib/types";

/**
 * Detect whether we are running inside a Tauri webview.
 */
function isTauri(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

/**
 * Invoke a Tauri command, falling back gracefully when running in a browser.
 */
async function invoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  if (!isTauri()) {
    console.warn(`[useTauri] Not in Tauri context, skipping invoke("${cmd}")`, args);
    throw new Error("Not running in Tauri");
  }
  const { invoke: tauriInvoke } = await import("@tauri-apps/api/core");
  return tauriInvoke<T>(cmd, args);
}

// ─── Job Hooks ─────────────────────────────────────────────────────────────────

export function useListJobs() {
  return useCallback(async (projectId: string): Promise<Job[]> => {
    return invoke<Job[]>("list_jobs", { projectId });
  }, []);
}

export function useGetJob() {
  return useCallback(async (jobId: string): Promise<Job | null> => {
    return invoke<Job | null>("get_job", { jobId });
  }, []);
}

export function useCreateJob() {
  return useCallback(async (request: {
    name: string;
    description?: string;
    cron: string;
    taskType: string;
    taskRef: string;
    model?: string;
    mode?: string;
    project: string;
  }): Promise<Job> => {
    return invoke<Job>("create_job", { request });
  }, []);
}

export function useUpdateJob() {
  return useCallback(async (request: {
    id: string;
    name?: string;
    description?: string;
    cron?: string;
    model?: string;
    mode?: string;
    enabled?: boolean;
  }): Promise<Job> => {
    return invoke<Job>("update_job", { request });
  }, []);
}

export function useDeleteJob() {
  return useCallback(async (jobId: string): Promise<void> => {
    return invoke<void>("delete_job", { jobId });
  }, []);
}

export function useToggleJob() {
  return useCallback(async (jobId: string, enabled: boolean): Promise<Job> => {
    return invoke<Job>("toggle_job", { jobId, enabled });
  }, []);
}

export function useRunJobNow() {
  return useCallback(async (jobId: string): Promise<void> => {
    return invoke<void>("run_job_now", { jobId });
  }, []);
}

// ─── Pipeline Hooks ────────────────────────────────────────────────────────────

export function useListPipelines() {
  return useCallback(async (projectId: string): Promise<Pipeline[]> => {
    return invoke<Pipeline[]>("list_pipelines", { projectId });
  }, []);
}

export function useRunPipelineNow() {
  return useCallback(async (pipelineId: string): Promise<void> => {
    return invoke<void>("run_pipeline_now", { pipelineId });
  }, []);
}

// ─── Project Hooks ─────────────────────────────────────────────────────────────

export function useOpenProject() {
  return useCallback(async (path: string) => {
    return invoke("open_project", { path });
  }, []);
}

export function useSetActiveProject() {
  return useCallback(async (projectId: string): Promise<void> => {
    return invoke<void>("set_active_project", { projectId });
  }, []);
}

// ─── Settings Hooks ────────────────────────────────────────────────────────────

export function useGetSettings() {
  return useCallback(async (): Promise<AppSettings> => {
    return invoke<AppSettings>("get_settings");
  }, []);
}

export function useUpdateSettings() {
  return useCallback(async (settings: AppSettings): Promise<AppSettings> => {
    return invoke<AppSettings>("update_settings", { settings });
  }, []);
}

// ─── Launchd Hooks ─────────────────────────────────────────────────────────────

export function useSyncLaunchd() {
  return useCallback(async () => {
    return invoke("sync_launchd");
  }, []);
}

export function useUninstallLaunchd() {
  return useCallback(async () => {
    return invoke("uninstall_launchd");
  }, []);
}

// ─── Logs Hooks ────────────────────────────────────────────────────────────────

export function useGetTerminalLogs() {
  return useCallback(async (limit?: number) => {
    return invoke("get_terminal_logs", { limit });
  }, []);
}

export function useClearTerminalLogs() {
  return useCallback(async () => {
    return invoke("clear_terminal_logs");
  }, []);
}
