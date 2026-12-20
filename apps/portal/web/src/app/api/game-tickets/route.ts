import { authenticatedBackendFetch, proxyResponse, withBackendErrors } from "@/app/api/_backend/backend";

export async function POST(request: Request) {
  if (request.headers.get("sec-fetch-site") === "cross-site" ||
      request.headers.get("content-type")?.split(";")[0] !== "application/json") {
    return Response.json({ error: "invalid_request" }, { status: 403 });
  }
  const body = await request.json().catch(() => null);
  if (typeof body?.serverId !== "string" || !body.serverId || body.serverId.length > 128) {
    return Response.json({ error: "invalid_server" }, { status: 400 });
  }
  return withBackendErrors(async () => {
    const response = await proxyResponse(await authenticatedBackendFetch("/v1/game-tickets", {
      method: "POST",
      body: JSON.stringify({ serverId: body.serverId }),
    }));
    response.headers.set("cache-control", "private, no-store");
    return response;
  });
}
