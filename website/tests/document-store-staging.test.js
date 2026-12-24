import { describe, expect, test } from 'bun:test'
import { DocumentStoreStaging } from '../scripts/document-store-staging.mjs'

class StagingFiles {
  static fylo = [{ name: 'server/application.json', code: '{"datasource":{"driver":"byckr","url":"data"}}' }]
  static sqlite = [{ name: 'server/application.json', code: '{"datasource":{"driver":"sqlite","url":"data.db"}}' }]
  static none = [{ name: 'server/controllers/EchoController.js', code: 'export default class EchoController {}' }]
}

describe('DocumentStoreStaging.serverOptions', () => {
  test('a FYLO example lets its server keep data on the system disk', () => {
    expect(DocumentStoreStaging.serverOptions(StagingFiles.fylo).env?.YCKR_ALLOW_SYSTEM_DISK).toBe('1')
  })

  test('a FYLO example keeps the rest of the environment', () => {
    expect(DocumentStoreStaging.serverOptions(StagingFiles.fylo).env?.PATH).toBe(process.env.PATH)
  })

  test('an example with another datasource gets no options', () => {
    expect(DocumentStoreStaging.serverOptions(StagingFiles.sqlite)).toEqual({})
  })

  test('an example without settings gets no options', () => {
    expect(DocumentStoreStaging.serverOptions(StagingFiles.none)).toEqual({})
  })
})
