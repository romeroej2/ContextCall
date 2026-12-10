import { useState, type ReactNode } from "react";
import { invoke } from "@tauri-apps/api/core";
import type { AppSettings } from "../types";
import { colors, spacing, typography } from "../theme";
import type { SettingsStyles } from "./settings/settingsStyles";

interface Props {
  settings: AppSettings;
  disabled: boolean;
  switchDisabled: boolean;
  styles: SettingsStyles;
  onSelectProject: (projectId: string | null, name?: string) => Promise<void>;
  applyImmediateSettings: (settings: Partial<AppSettings>) => Promise<boolean>;
  onOpenSourceSettings: () => void;
  children: ReactNode;
}

export function ProjectsView({
  settings, disabled, switchDisabled, styles, onSelectProject, applyImmediateSettings, onOpenSourceSettings, children,
}: Props) {
  const [name, setName] = useState("");
  const [working, setWorking] = useState(false);
  const [scan, setScan] = useState<string | null>(null);
  const [error, setError] = useState<{ message: string; source: "project" | "documents" } | null>(null);
  const folders = settings.documentFolders;
  const projectName = settings.projects.find((project) => project.id === settings.activeProjectId)?.name ?? "Default";

  async function updateFolders(nextFolders: string[]) {
    if (await applyImmediateSettings({ documentFolders: nextFolders })) {
      setScan(null);
    }
  }

  async function run(source: "project" | "documents", action: () => Promise<void>) {
    setWorking(true);
    setError(null);
    try {
      await action();
    } catch (err) {
      setError({ message: String(err), source });
    } finally {
      setWorking(false);
    }
  }

  return (
    <>
      <section style={styles.section}>
        <div style={styles.fieldWrap}>
          <label htmlFor="active-project" style={styles.labelStyle}>Active project</label>
          <select
            id="active-project"
            value={settings.activeProjectId ?? ""}
            style={styles.selectStyle}
            disabled={disabled || switchDisabled || working}
            onChange={(event) => {
              const id = event.target.value || null;
              void run("project", () => onSelectProject(id));
            }}
          >
            <option value="">Default</option>
            {settings.projects.map((project) => (
              <option key={project.id} value={project.id}>{project.name}</option>
            ))}
          </select>
        </div>
        <form
          style={{ display: "flex", gap: spacing[2], flexWrap: "wrap", marginBottom: spacing[4] }}
          onSubmit={(event) => {
            event.preventDefault();
            void run("project", async () => {
              await onSelectProject(null, name.trim());
              setName("");
            });
          }}
        >
          <input
            aria-label="New project name"
            placeholder="Client or project name"
            value={name}
            maxLength={80}
            onChange={(event) => setName(event.target.value)}
            style={{ ...styles.inputStyle, flex: 1, minWidth: 120 }}
            disabled={disabled || switchDisabled || working}
          />
          <button type="submit" style={styles.buttonSecondary} disabled={disabled || switchDisabled || working || !name.trim()}>
            Create project
          </button>
        </form>
        {switchDisabled && <p style={styles.sectionDescription}>Save or discard the copilot profile changes to switch projects.</p>}

        {error?.source === "project" && <p role="alert" style={{ margin: 0, color: colors.error }}>{error.message}</p>}
        {disabled && <p style={{ margin: 0, color: colors.textSecondary }}>Finish the current capture before changing projects or folders.</p>}
      </section>
      {children}
      <section style={{ ...styles.section, display: "grid", gap: spacing[2] }}>
        <h3 style={{ margin: 0 }}>{projectName} documents</h3>
        <p style={{ margin: 0, color: colors.textSecondary, fontSize: typography.sm }}>
          Add folders of client briefs, notes, and reference documents. ContextCall searches subfolders for relevant material during live Ideas and copilot answers.
        </p>
        {folders.map((folder) => (
          <div key={folder} style={{ display: "flex", alignItems: "center", gap: spacing[2] }}>
            <span style={{ flex: 1, overflowWrap: "anywhere", fontSize: typography.sm }}>{folder}</span>
            <button
              type="button"
              style={styles.buttonSecondary}
              disabled={disabled || working}
              onClick={() => void run("documents", () => updateFolders(folders.filter((path) => path !== folder)))}
            >
              Remove
            </button>
          </div>
        ))}
        {settings.interviewContextFolder && (
          <p style={{ margin: 0, overflowWrap: "anywhere", fontSize: typography.sm }}>
            Copilot folder · {settings.interviewContextFolder}
          </p>
        )}
        {settings.obsidianVaultPath && (
          <p style={{ margin: 0, overflowWrap: "anywhere", fontSize: typography.sm }}>
            Obsidian vault · {settings.obsidianVaultPath}
          </p>
        )}
        {settings.kbFolderPath && !settings.obsidianVaultPath && (
          <p style={{ margin: 0, overflowWrap: "anywhere", fontSize: typography.sm }}>
            Knowledge folder · {settings.kbFolderPath}
          </p>
        )}
        <div style={{ display: "flex", flexWrap: "wrap", gap: spacing[2] }}>
          <button
            type="button"
            style={styles.buttonSecondary}
            disabled={disabled || working}
            onClick={() => void run("documents", async () => {
              const path = await invoke<string | null>("choose_folder");
              if (path && !folders.includes(path)) await updateFolders([...folders, path]);
            })}
          >
            Add folder…
          </button>
          <button
            type="button"
            style={styles.buttonSecondary}
            disabled={working}
            onClick={() => void run("documents", async () => {
              setScan("Scanning folders…");
              try {
                setScan(await invoke<string>("check_project_documents"));
              } catch (err) {
                setScan(null);
                throw err;
              }
            })}
          >
            Check document access
          </button>
          <button type="button" style={styles.buttonSecondary} onClick={onOpenSourceSettings}>Obsidian settings</button>
        </div>
        {scan && <p role="status" style={{ margin: 0, fontSize: typography.sm }}>{scan}</p>}
        {error?.source === "documents" && <p role="alert" style={{ margin: 0, color: colors.error }}>{error.message}</p>}
      </section>
    </>
  );
}
