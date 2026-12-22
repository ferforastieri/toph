import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { request } from "../http";
import type { GameClassId } from "@/components/game/model";

export type Stats = Record<string, number>;
export type Profile = { revision: number; stats: Stats; initial: Stats };
type Balance = { min: Stats; max: Stats; classes: Record<GameClassId, Profile> };
const path = "/api/admin/balance";

export function useBalance() {
  return useQuery({ queryKey: ["admin", "balance"], queryFn: () => request<Balance>(path) });
}

export function useUpdateBalance() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: ({ id, ...edit }: { id: GameClassId; reason: string; revision: number; stats: Stats }) =>
      request(`${path}/${id}`, { method: "PUT", body: JSON.stringify(edit) }),
    onSuccess: () => client.invalidateQueries({ queryKey: ["admin"] }),
  });
}
