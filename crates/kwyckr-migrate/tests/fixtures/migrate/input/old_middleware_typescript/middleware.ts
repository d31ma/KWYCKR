
export class Handler {
  static GET(request: Request): Response {
    return new Response(null, { status: 204, headers: { 'x-phase': `seen-${request.method}` } })
  }

  static POST(request: Request): Response {
    return new Response(null, { status: 204, headers: { 'x-phase': `seen-${request.method}` } })
  }
}
