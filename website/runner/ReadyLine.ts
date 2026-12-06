import type { Subprocess } from 'bun'

export class ReadyLine {
  static readonly NEW_LINE = '\n'

  private readonly ready = Promise.withResolvers<string>()

  private constructor(private readonly pattern: RegExp, private readonly name: string) {}

  static wait(child: Subprocess<'ignore', 'pipe', 'pipe'>, pattern: RegExp, name: string, milliseconds: number): Promise<string> {
    const reader = new ReadyLine(pattern, name)
    const following = Promise.all([reader.follow(child.stdout, process.stdout), reader.follow(child.stderr, process.stderr)])
    void following.then(() => reader.stopped(), () => reader.stopped())
    return Promise.race([reader.ready.promise, ReadyLine.failAfter(name, milliseconds)])
  }

  private async follow(stream: ReadableStream<Uint8Array>, output: NodeJS.WriteStream): Promise<void> {
    for await (const line of ReadyLine.lines(stream)) this.take(line, output)
  }

  private take(line: string, output: NodeJS.WriteStream): void {
    output.write(`${line}${ReadyLine.NEW_LINE}`)
    this.check(line)
  }

  private check(line: string): void {
    const match = line.match(this.pattern)
    if (match) this.ready.resolve(match[1])
  }

  private stopped(): void {
    this.ready.reject(new Error(`${this.name} stopped before it was ready`))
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

  private static async failAfter(name: string, milliseconds: number): Promise<never> {
    await Bun.sleep(milliseconds)
    throw new Error(`${name} was not ready within ${milliseconds} ms`)
  }
}
