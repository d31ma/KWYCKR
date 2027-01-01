import { randomBytes } from 'node:crypto'
import { writeFileSync } from 'node:fs'
import path from 'node:path'
import type { Subprocess } from 'bun'
import type { BackendLink } from './BackendLink.ts'
import { LauncherCommand } from './LauncherCommand.ts'
import { MachineSettings } from './MachineSettings.ts'
import type { PairRequest } from './PairRequest.ts'
import { ReadyLine } from './ReadyLine.ts'

export class ServerPair {
  static readonly BACKEND_READY = /kyckr (?:\S+ )?ready at (127\.0\.0\.1:\d+)/
  static readonly FRONTEND_READY = /ready at http:\/\/127\.0\.0\.1:(\d+)\//
  static readonly BACKEND = 'kyckr'
  static readonly FRONTEND = 'kwyckr'
  static readonly KEY_FILE = 'backend.key'
  static readonly SECRET_BYTES = 32
  static readonly OWNER_ONLY = 0o600
  static readonly STOP_MILLISECONDS = 5000

  private constructor(readonly port: number, private readonly frontend: Subprocess<'ignore', 'pipe', 'pipe'>, private readonly backend: Subprocess<'ignore', 'pipe', 'pipe'>) {}

  static async start(request: PairRequest): Promise<ServerPair> {
    const keyFile = ServerPair.writeKey(request.folder)
    MachineSettings.write(request.folder, request.settings)
    const backend = ServerPair.spawn(LauncherCommand.backend(request.settings, request.project, keyFile, request.backendOptions), request.environment)
    const address = await ReadyLine.wait(backend, ServerPair.BACKEND_READY, ServerPair.BACKEND, request.milliseconds).catch(error => ServerPair.abandon([backend], error))
    const link: BackendLink = { url: `http://${address}`, keyFile }
    const frontend = ServerPair.spawn(LauncherCommand.frontend(request.settings, request.project, link, request.port), request.environment)
    const port = await ReadyLine.wait(frontend, ServerPair.FRONTEND_READY, ServerPair.FRONTEND, request.milliseconds).catch(error => ServerPair.abandon([frontend, backend], error))
    return new ServerPair(Number(port), frontend, backend)
  }

  async stop(): Promise<void> {
    await ServerPair.stopAll([this.frontend, this.backend])
  }

  exited(): Promise<number> {
    return Promise.race([this.frontend.exited, this.backend.exited])
  }

  kill(signal: NodeJS.Signals): void {
    this.frontend.kill(signal)
    this.backend.kill(signal)
  }

  private static writeKey(folder: string): string {
    const keyFile = path.join(folder, ServerPair.KEY_FILE)
    writeFileSync(keyFile, randomBytes(ServerPair.SECRET_BYTES).toString('base64url'), { mode: ServerPair.OWNER_ONLY, flag: 'wx' })
    return keyFile
  }

  private static spawn(command: string[], environment: Record<string, string>): Subprocess<'ignore', 'pipe', 'pipe'> {
    return Bun.spawn(command, { env: environment, stdin: 'ignore', stdout: 'pipe', stderr: 'pipe' })
  }

  private static async abandon(children: Subprocess<'ignore', 'pipe', 'pipe'>[], error: unknown): Promise<never> {
    await ServerPair.stopAll(children)
    throw error
  }

  private static async stopAll(children: Subprocess<'ignore', 'pipe', 'pipe'>[]): Promise<void> {
    for (const child of children) await ServerPair.stopOne(child)
  }

  private static async stopOne(child: Subprocess<'ignore', 'pipe', 'pipe'>): Promise<void> {
    child.kill()
    const exited = await Promise.race([child.exited.then(() => true), Bun.sleep(ServerPair.STOP_MILLISECONDS).then(() => false)])
    ServerPair.forceUnless(child, exited)
    await child.exited
  }

  private static forceUnless(child: Subprocess<'ignore', 'pipe', 'pipe'>, exited: boolean): void {
    if (exited) return
    child.kill('SIGKILL')
  }
}
