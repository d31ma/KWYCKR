
export class Handler {
  static GET(request) {
    return new Response(null, { status: 204, headers: { 'x-phase': `seen-${request.method}` } })
  }

  static POST(request) {
    return new Response(null, { status: 204, headers: { 'x-phase': `seen-${request.method}` } })
  }
}
