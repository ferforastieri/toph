import { backendFetch, proxyResponse, withBackendErrors } from "@/app/api/_backend/backend";

export async function GET(request: Request) {
  return withBackendErrors(async () => {
    const response = await proxyResponse(await backendFetch(`/v1/news${new URL(request.url).search}`));
    response.headers.set("Cache-Control", "no-store");
    return response;
  });
}
