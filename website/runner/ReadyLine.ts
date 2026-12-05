export class ReadyLine {
  static readonly PATTERN = /ready at http:\/\/127\.0\.0\.1:(\d+)\//
  static readonly NEW_LINE = '\n'
  static readonly STOPPED = 'The example server stopped before it was ready'

  private readonly ready = Promise.withResolvers<number>()

  static wait(output: ReadableStream<Uint8Array>, errors: ReadableStream<Uint8Array>, milliseconds: number): Promise<number> {
    const reader = new ReadyLine()
    const following = Promise.all([reader.follow(output, ReadyLine.ignore), reader.follow(errors, ReadyLine.echo)])
    void following.then(() => reader.stopped(), () => reader.stopped())
    return Promise.race([reader.ready.promise, ReadyLine.failAfter(milliseconds)])
  }

  private async follow(stream: ReadableStream<Uint8Array>, write: (line: string) => void): Promise<void> {
    for await (const line of ReadyLine.lines(stream)) this.take(line, write)
  }

  private take(line: string, write: (line: string) => void): void {
    write(line)
    this.check(line)
  }

  private check(line: string): void {
    const match = line.match(ReadyLine.PATTERN)
    if (match) this.ready.resolve(Number(match[1]))
  }

  private stopped(): void {
    this.ready.reject(new Error(ReadyLine.STOPPED))
  }

  private static async *lines(stream: ReadableStream<Uint8Array>): AsyncGenerator<string> {
    const decoder = new TextDecoder()
    let buffered = ''
    for await (const chunk of stream) {
      buffered += decoder.decode(chunk, { stream: true })
      const parts = buffered.split(ReadyLine.NEW_LINE)
      buffered = parts.pop() ?? ''
      yield* parts
    }
  }

  private static async failAfter(milliseconds: number): Promise<never> {
    await Bun.sleep(milliseconds)
    throw new Error(`The example server was not ready within ${milliseconds} ms`)
  }

  private static echo(line: string): void {
    process.stderr.write(`${line}${ReadyLine.NEW_LINE}`)
  }

  private static ignore(_line: string): void {}
}
