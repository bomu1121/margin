import assert from 'node:assert/strict'
import {
  PLUGIN_WORKBENCH_ROUTES,
  pluginCanOpenWorkbench,
  pluginWorkbenchForId,
  pluginWorkbenchForRouteName,
} from '../src/lib/pluginWorkbench.ts'

assert.equal(PLUGIN_WORKBENCH_ROUTES.length, 7)
assert.deepEqual(pluginWorkbenchForId('gitpane.workbench'), {
  pluginId: 'gitpane.workbench',
  routeName: 'gitpane',
  path: '/gitpane',
  navLabel: 'GitPane',
  actionLabel: '打开 GitPane',
})
assert.equal(pluginWorkbenchForRouteName('groupferry')?.path, '/groupferry')
assert.equal(pluginWorkbenchForRouteName('common')?.pluginId, 'commonpages.workbench')
assert.equal(pluginWorkbenchForRouteName('pack')?.pluginId, 'packrunner.workbench')
assert.equal(pluginWorkbenchForRouteName('watch')?.pluginId, 'biliwatch.workbench')
assert.equal(pluginWorkbenchForId('missing.plugin'), null)
assert.equal(pluginWorkbenchForRouteName('note'), null)

assert.equal(pluginCanOpenWorkbench(null), false)
assert.equal(pluginCanOpenWorkbench({ enabled: false, error: '' }), false)
assert.equal(pluginCanOpenWorkbench({ enabled: true, error: 'bad manifest' }), false)
assert.equal(pluginCanOpenWorkbench({ enabled: true, error: '' }), true)

console.log('plugin workbench routes: 10 cases passed')
