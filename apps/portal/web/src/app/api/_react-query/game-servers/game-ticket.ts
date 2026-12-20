import type { GameServer } from "./get-game-servers";
import { request } from "../http";

// A ticket must be consumed once. Keep it out of the React Query cache.
export function issueTicket(serverId: string, signal: AbortSignal) {
  return request<{ ticket: string; server: GameServer }>("/api/game-tickets", {
    method: "POST",
    body: JSON.stringify({ serverId }),
    cache: "no-store",
    signal,
  });
}
