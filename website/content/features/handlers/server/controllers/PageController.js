@RequestRoute("/page")
@Public
class PageController {
  /** @returns {Response} */
  @GetRoute
  getPage() {
    return new Response('<article><h1>Unchanged HTML</h1><p>{not-a-template}</p><if>literal</if></article>', {
      status: 202,
      headers: {
        'content-type': 'text/html; charset=utf-8',
        'x-origin': 'controller',
      },
    })
  }
}
