import { connectCdp, invoke } from './lib/cdp.mjs'
const cdp = await connectCdp(9222)
const before = await invoke(cdp.evaluate, 'production_auto_settings')
console.log('before', JSON.stringify({enabled: before.enabled, month: before.monthSpend ?? before.monthlySpend ?? null, budget: before.monthlyBudget ?? null}))
if (!before.enabled) {
  await invoke(cdp.evaluate, 'production_save_auto_settings', { input: { enabled: true } })
}
const after = await invoke(cdp.evaluate, 'production_auto_settings')
console.log('after', JSON.stringify({enabled: after.enabled}))
cdp.close()
