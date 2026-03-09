import { useEffect, useCallback } from "react";
import { C, MODELS, EXEC_MODES, TERMINAL_APPS } from "@/lib/constants";
import { useAppStore } from "@/store";
import { Button } from "@/components/Button";
import { SectionLabel } from "@/components/SectionLabel";
import type { AppSettings } from "@/lib/types";

export function SettingsView() {
  const { settings, launchdStatus, loadSettings, saveSettings, getLaunchdStatus, syncLaunchd, uninstallLaunchd } = useAppStore();

  // Load settings on mount
  useEffect(() => {
    loadSettings();
    getLaunchdStatus();
  }, [loadSettings, getLaunchdStatus]);

  const update = useCallback((patch: Partial<AppSettings>) => {
    if (!settings) return;
    const next = { ...settings, ...patch };
    saveSettings(next);
  }, [settings, saveSettings]);

  if (!settings) {
    return (
      <div className="p-[18px] text-text-muted text-xs">Loading settings...</div>
    );
  }

  return (
    <div className="p-[18px] max-w-[640px]">
      <SectionLabel>Global Configuration</SectionLabel>

      {/* Default Model */}
      <SettingCard label="Default Model">
        <div className="flex gap-1.5">
          {MODELS.map((m) => (
            <button
              key={m.id}
              onClick={() => update({ defaultModel: m.id })}
              className="flex-1 py-1.5 text-[11px] font-mono rounded cursor-pointer text-center"
              style={{
                background: settings.defaultModel === m.id ? `${m.color}20` : C.bgCard,
                border: `1px solid ${settings.defaultModel === m.id ? `${m.color}50` : C.border}`,
                color: settings.defaultModel === m.id ? m.color : C.textMuted,
              }}
            >
              {m.label}{" "}
              <span className="text-[9px] opacity-60">{m.badge}</span>
            </button>
          ))}
        </div>
      </SettingCard>

      {/* Default Execution Mode */}
      <SettingCard label="Default Execution Mode">
        <div className="flex gap-1.5">
          {EXEC_MODES.map((em) => (
            <button
              key={em.id}
              onClick={() => update({ defaultMode: em.id })}
              className="flex-1 py-2 text-[11px] font-mono rounded cursor-pointer text-center"
              style={{
                background: settings.defaultMode === em.id ? C.goldBg : C.bgCard,
                border: `1px solid ${settings.defaultMode === em.id ? `${C.gold}40` : C.border}`,
                color: settings.defaultMode === em.id ? C.gold : C.textMuted,
              }}
            >
              <div>
                {em.icon} {em.label}
              </div>
              <div className="text-[9px] text-text-muted mt-0.5">
                {em.desc}
              </div>
            </button>
          ))}
        </div>
      </SettingCard>

      {/* Terminal Application */}
      <SettingCard label="Terminal Application">
        <div className="flex gap-1.5">
          {TERMINAL_APPS.map((t) => (
            <button
              key={t}
              onClick={() => update({ terminalApp: t })}
              className="flex-1 py-1.5 text-[11px] font-mono rounded cursor-pointer text-center"
              style={{
                background: settings.terminalApp === t ? C.goldBg : C.bgCard,
                border: `1px solid ${settings.terminalApp === t ? `${C.gold}40` : C.border}`,
                color: settings.terminalApp === t ? C.gold : C.textMuted,
              }}
            >
              {t}
            </button>
          ))}
        </div>
      </SettingCard>

      {/* Claude Binary Path */}
      <SettingCard label="Claude Binary Path">
        <input
          className="w-full px-2.5 py-1.5 rounded text-xs font-mono"
          style={{
            background: C.bg,
            border: `1px solid ${C.border}`,
            color: C.gold,
          }}
          value={settings.claudeBinaryPath}
          onChange={(e) => {
            useAppStore.setState({
              settings: { ...settings, claudeBinaryPath: e.target.value },
            });
          }}
          onBlur={(e) => update({ claudeBinaryPath: e.target.value })}
        />
      </SettingCard>

      {/* Launchd Status */}
      <SettingCard label="Launchd Status">
        <div className="flex gap-2.5 items-center">
          <div className="flex items-center gap-1.5">
            <div
              className="w-2 h-2 rounded-full"
              style={{ background: launchdStatus && launchdStatus.totalAgents > 0 ? C.green : C.textMuted }}
            />
            <span className="text-xs">
              {launchdStatus ? `${launchdStatus.totalAgents} agent${launchdStatus.totalAgents !== 1 ? "s" : ""} loaded` : "Loading..."}
            </span>
          </div>
          <Button variant="default" style={{ fontSize: 10 }} onClick={syncLaunchd}>
            Sync All
          </Button>
          <Button variant="danger" style={{ fontSize: 10 }} onClick={uninstallLaunchd}>
            Uninstall All
          </Button>
        </div>
      </SettingCard>

      {/* Log Retention */}
      <SettingCard label="Log Retention">
        <div className="flex items-center gap-2">
          <input
            type="number"
            className="w-20 px-2.5 py-1.5 rounded text-xs font-mono"
            style={{
              background: C.bg,
              border: `1px solid ${C.border}`,
              color: C.text,
            }}
            value={settings.logRetentionDays}
            onBlur={(e) => update({ logRetentionDays: Number(e.target.value) || 30 })}
            onChange={(e) => {
              // Update local display immediately, save on blur
              useAppStore.setState({
                settings: { ...settings, logRetentionDays: Number(e.target.value) || 30 },
              });
            }}
            min={1}
            max={365}
          />
          <span className="text-xs text-text-dim">days</span>
        </div>
      </SettingCard>

      {/* Architecture */}
      <SectionLabel className="mt-6">Architecture</SectionLabel>
      <div
        className="p-3.5 px-4 rounded-md text-[11px] text-text-dim leading-[1.8]"
        style={{
          background: C.bgCard,
          border: `1px solid ${C.border}`,
        }}
      >
        <div className="font-semibold mb-1.5" style={{ color: C.gold }}>
          How cadence works
        </div>
        <div>
          Each job generates a macOS LaunchAgent plist that invokes the{" "}
          <span style={{ color: C.gold }}>cadence-runner</span> binary.
          launchd owns the scheduling -- jobs persist and fire even when this
          app is closed. The runner reads job config, executes the task
          (skill/prompt/command/pipeline), captures output, and writes logs.
          The UI is purely a management layer.
        </div>
        <pre
          className="mt-2.5 px-3 py-2.5 rounded text-[10px] text-text-muted overflow-auto"
          style={{
            background: C.bg,
            border: `1px solid ${C.border}`,
          }}
        >{`launchd
  \u2514\u2500\u25B6 cadence-runner --project /path --job {id}
        \u251C\u2500\u2500 Read project.toml + job.toml
        \u251C\u2500\u2500 Resolve task (skill/prompt/cmd/pipeline)
        \u251C\u2500\u2500 Check mode: headless \u2192 capture | terminal \u2192 open window
        \u251C\u2500\u2500 Execute with model selection
        \u251C\u2500\u2500 Write logs + results
        \u2514\u2500\u2500 Send notification if configured`}</pre>
      </div>
    </div>
  );
}

// Setting Card component
interface SettingCardProps {
  label: string;
  children: React.ReactNode;
}

function SettingCard({ label, children }: SettingCardProps) {
  return (
    <div
      className="mb-3 rounded-md p-3 px-4"
      style={{
        background: C.bgCard,
        border: `1px solid ${C.border}`,
      }}
    >
      <div className="text-[10px] text-text-muted uppercase tracking-[1px] mb-2 font-semibold">
        {label}
      </div>
      {children}
    </div>
  );
}
