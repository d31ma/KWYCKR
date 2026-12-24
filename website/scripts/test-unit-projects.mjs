import path from 'node:path'
import { SiteContent } from './site-content.mjs'

/** @typedef {{name:string, code:string}} ProjectFile */
/** @typedef {{folder:string, product:'frontend'|'backend', files:ProjectFile[]}} TestUnitProject */

export class TestUnitProjects {
  /** @type {{folder:string, product:'frontend'|'backend'}[]} */
  static runners = [
    { folder: 'client', product: 'frontend' },
    { folder: 'server', product: 'backend' },
  ]
  static controllerFile = /^server\/controllers\//
  static typedModelFile = /^(client|server)\/models\/[^/]+\.ts$/
  static javaScript = '.js'
  /** @type {ProjectFile[]} */
  static excerptFiles = [
    { name: 'server/application.json', code: '{"visibility":{"check":false}}\n' },
    { name: 'server/controllers/ExcerptController.js', code: '@RequestRoute("/excerpt")\n@Public\nclass ExcerptController {\n  /** @returns {number} */\n  @GetRoute\n  getExcerpt() {\n    return 1\n  }\n}\n' },
  ]

  /**
   * @param {ProjectFile[]} files
   * @param {ProjectFile[]} earlierFiles
   * @param {string} extension
   * @returns {TestUnitProject[]}
   */
  static collect(files, earlierFiles, extension) {
    const runners = TestUnitProjects.runners.filter(runner => TestUnitProjects.hasUnits(files, runner.folder, extension))
    return runners.map(runner => ({ ...runner, files: TestUnitProjects.projectFiles([...earlierFiles, ...files], runner.folder, extension) }))
  }

  /**
   * @param {ProjectFile[]} files
   * @param {string} folder
   * @param {string} extension
   * @returns {boolean}
   */
  static hasUnits(files, folder, extension) {
    return files.some(file => file.name.startsWith(`${folder}/`) && path.extname(file.name) === extension && SiteContent.TEST_UNIT_PATH.test(file.name))
  }

  /**
   * @param {ProjectFile[]} files
   * @param {string} folder
   * @param {string} extension
   * @returns {ProjectFile[]}
   */
  static projectFiles(files, folder, extension) {
    const folderFiles = files.filter(file => file.name.startsWith(`${folder}/`) && TestUnitProjects.belongsToLanguage(file.name, extension))
    return [...TestUnitProjects.missingServerFiles(folderFiles, folder), ...folderFiles]
  }

  /**
   * @param {string} name
   * @param {string} extension
   * @returns {boolean}
   */
  static belongsToLanguage(name, extension) {
    if (path.extname(name) === extension) return true
    return extension === TestUnitProjects.javaScript && TestUnitProjects.typedModelFile.test(name)
  }

  /**
   * @param {ProjectFile[]} folderFiles
   * @param {string} folder
   * @returns {ProjectFile[]}
   */
  static missingServerFiles(folderFiles, folder) {
    if (folder !== 'server') return []
    if (folderFiles.some(file => TestUnitProjects.controllerFile.test(file.name))) return []
    return TestUnitProjects.excerptFiles
  }
}
