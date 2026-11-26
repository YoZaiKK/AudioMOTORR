import type {
  ServiceSnapshotDto,
  NavigationRejectionDto,
} from "../../shared/api/generated/api";
export type SeekObservation = {
  commandId: string;
  status: "pending" | "applied" | "rejected" | "unknown";
  error?: NavigationRejectionDto;
};
export function observeSeek(
  snapshot: ServiceSnapshotDto | null,
  commandId: string,
): SeekObservation {
  const result = snapshot?.engine?.navigation?.lastSeek;
  if (snapshot?.state !== "ready") return { commandId, status: "unknown" };
  if (result?.commandId === commandId)
    return result.error
      ? { commandId, status: "rejected", error: result.error }
      : { commandId, status: "applied" };
  return {
    commandId,
    status:
      snapshot.lastAppliedCommand !== null &&
      BigInt(snapshot.lastAppliedCommand) >= BigInt(commandId)
        ? "unknown"
        : "pending",
  };
}
