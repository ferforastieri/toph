export function GET() {
  return Response.json({
    service: "toph-portal",
    status: "healthy",
  });
}
