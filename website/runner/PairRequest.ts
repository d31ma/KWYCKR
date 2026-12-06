import type { RunnerSettings } from './RunnerSettings.ts'

export interface PairRequest {
  settings: RunnerSettings
  project: string
  folder: string
  port: string
  environment: Record<string, string>
  milliseconds: number
}
