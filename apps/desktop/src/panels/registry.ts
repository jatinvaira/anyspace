import type { ComponentType } from "react";
import { ConnectionPanel } from "./ConnectionPanel";
import { DiagnosticsPanel } from "./DiagnosticsPanel";
import { ExtensionsPanel } from "./ExtensionsPanel";
import { FilesPanel } from "./FilesPanel";
import { LogsPanel } from "./LogsPanel";
import { RuntimePanel } from "./RuntimePanel";
import { SyncPanel } from "./SyncPanel";
import { TelemetryPanel } from "./TelemetryPanel";
import { TunnelsPanel } from "./TunnelsPanel";
import { PlatformPanel } from "./PlatformPanel";

export type PanelId =
  | "connection"
  | "telemetry"
  | "runtime"
  | "sync"
  | "files"
  | "logs"
  | "tunnels"
  | "diagnostics"
  | "extensions"
  | "platform";

export const panelLabels: Record<PanelId, string> = {
  connection: "Connection",
  telemetry: "Telemetry",
  runtime: "Runtime",
  sync: "Sync",
  files: "Files",
  logs: "Logs",
  tunnels: "Tunnels",
  diagnostics: "Diagnostics",
  extensions: "Extensions",
  platform: "Resources & platform",
};

export const panelRegistry: Record<PanelId, ComponentType<{ workspaceName: string }>> = {
  connection: ConnectionPanel,
  telemetry: TelemetryPanel,
  runtime: RuntimePanel,
  sync: SyncPanel,
  files: FilesPanel,
  logs: LogsPanel,
  tunnels: TunnelsPanel,
  diagnostics: DiagnosticsPanel,
  extensions: ExtensionsPanel,
  platform: PlatformPanel,
};
