export function describeAgentError(code?: string, message?: string): string {
  switch (code) {
    case "host_key_unknown":
      return "Unknown host key — review the fingerprint and choose Trust.";
    case "host_key_changed":
      return "Host key changed — connection blocked until you verify the host out of band.";
    case "outside_root":
      return "Path is outside the workspace root.";
    case "denied":
      return message ?? "Operation denied.";
    case "unavailable":
      return "Agent or remote path unavailable — run Diagnostics.";
    case "unknown_operation":
      return "Unknown operation.";
    default:
      return message ?? code ?? "Request failed.";
  }
}
