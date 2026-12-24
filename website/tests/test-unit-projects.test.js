import { describe, expect, test } from 'bun:test'
import { TestUnitProjects } from '../scripts/test-unit-projects.mjs'

class Examples {
  static clientTest = { name: 'client/tests/CounterServiceTest.js', code: 'client test' }
  static serverTest = { name: 'server/tests/GreetingControllerTest.js', code: 'server test' }
  static controller = { name: 'server/controllers/GreetingController.js', code: 'controller' }
  static service = { name: 'client/services/CounterService.js', code: 'service' }
  static view = { name: 'client/pages/view.html', code: '<main></main>' }

  /**
   * @param {{name:string, code:string}[]} files
   * @param {string} [extension]
   */
  static names(files, extension = '.js') {
    return TestUnitProjects.collect(files, [], extension).map(project => project.files.map(file => file.name))
  }
}

describe('the projects for published test units', () => {
  test('give each unit to the product of its folder, with the language files of that folder only', () => {
    const files = [Examples.view, Examples.service, Examples.clientTest, Examples.controller, Examples.serverTest]
    expect(TestUnitProjects.collect(files, [], '.js')).toEqual([
      { folder: 'client', product: 'frontend', files: [Examples.service, Examples.clientTest] },
      { folder: 'server', product: 'backend', files: [Examples.controller, Examples.serverTest] },
    ])
  })

  test('leave out a product without a unit in this language', () => {
    const pythonTest = { name: 'server/tests/GreetingControllerTest.py', code: '' }
    const projects = TestUnitProjects.collect([Examples.clientTest, pythonTest], [], '.js')
    expect(projects.map(project => project.folder)).toEqual(['client'])
  })

  test('keep the files of earlier steps before the files of this step', () => {
    const newer = { ...Examples.controller, code: 'newer' }
    const [project] = TestUnitProjects.collect([newer, Examples.serverTest], [Examples.controller], '.js')
    expect(project.files).toEqual([Examples.controller, newer, Examples.serverTest])
  })

  test('add the TypeScript models to JavaScript only', () => {
    const model = { name: 'server/models/Greeting.ts', code: '' }
    const typedController = { name: 'server/controllers/GreetingController.ts', code: '' }
    const files = [model, typedController, Examples.controller, Examples.serverTest]
    expect(Examples.names(files)).toEqual([[model.name, Examples.controller.name, Examples.serverTest.name]])
    const python = [model, { name: 'server/controllers/GreetingController.py', code: '' }, { name: 'server/tests/GreetingControllerTest.py', code: '' }]
    expect(Examples.names(python, '.py')).toEqual([['server/controllers/GreetingController.py', 'server/tests/GreetingControllerTest.py']])
  })

  test('add a controller and settings to a server excerpt that has no controller', () => {
    const helper = { name: 'server/utils/PriceUtils.js', code: '' }
    expect(Examples.names([helper, Examples.serverTest])).toEqual([
      ['server/application.json', 'server/controllers/ExcerptController.js', helper.name, Examples.serverTest.name],
    ])
    expect(TestUnitProjects.excerptFiles[0].code).not.toContain('cohesion')
  })
})
