import test from 'node:test'
import assert from 'node:assert/strict'
import { groups, identity, layout, defaults, duration, memory, runtime, trayDisplay } from '../ui/model.js'

test('watch updates keep the menu bar choice and never leave a blank item', () => {
  const settings = { trayIcon: 'custom', traySymbol: ' PB ', trayStyle: 'inline' }
  assert.deepEqual(trayDisplay(settings, 23), {icon: 'custom', symbol: 'PB', count: 23})
  assert.equal(trayDisplay(settings, 0).count, 0)
  settings.trayStyle = 'icon'
  settings.traySymbol = ' '
  assert.deepEqual(trayDisplay(settings, 0), {icon: 'custom', symbol: '⚡', count: null})
  settings.trayIcon = 'computer'
  assert.deepEqual(trayDisplay(settings, 42), {icon: 'computer', symbol: '', count: null})
})

test('badges update the count without losing the selected icon', () => {
  const settings = { trayIcon: 'network' }
  for (const style of ['badge', 'boltBadge']) {
    settings.trayStyle = style
    for (const count of [0, 1, 23, 1000]) {
      assert.deepEqual(trayDisplay(settings, count), {icon: style, count})
    }
  }
  settings.trayStyle = 'icon'
  assert.deepEqual(trayDisplay(settings, 23), {icon: 'network', symbol: '', count: null})
})

test('settings migration preserves order and repairs invalid columns', () => {
  assert.deepEqual(layout(['pid', 'bogus', 'pid']), ['pid', 'port', 'tools'])
  assert.deepEqual(layout(['__proto__']), defaults)
})

test('add Runtime to old layouts once and respect later removal', () => {
  const old = defaults.filter(key => key !== 'runtime')
  assert.deepEqual(layout(old, true), defaults)
  assert.deepEqual(layout(old), old)
  assert.deepEqual(layout(['port', 'tools'], true), ['port', 'runtime', 'tools'])
  assert.equal(runtime({}), 'Host')
  assert.equal(runtime({container: {runtime: 'Docker'}}), 'Docker')
  assert.equal(runtime({container: {runtime: 'Podman'}}), 'Podman')
})

test('group related ports by project and by container within its runtime', () => {
  const one = {port: 100, path: '/project'}
  const two = {port: 300, path: '/project'}
  const docker = {port: 200, container: {runtime: 'Docker', name: 'dev', image: 'redis:alpine'}}
  const podman = {port: 220, container: {runtime: 'Podman', name: 'dev'}}
  const rows = [two, docker, podman, one]
  assert.deepEqual([...groups(rows, '')], [[one, two], [docker], [podman]])
  assert.deepEqual([...groups(rows, 'ALPINE', true)], [[docker]])
  assert.deepEqual([...groups(rows, ':300', true)], [])
  assert.notEqual(identity(one), identity({...one, pid: 42}))
})

test('format uptime and resource usage without assigning a shared runtime’s memory', () => {
  assert.equal(duration(59), '59s')
  assert.equal(duration(60), '1m')
  assert.equal(duration(3660), '1h 1m')
  assert.equal(duration(90000), '1d 1h')
  assert.equal(memory(1023), '1023 KB')
  assert.equal(memory(1024), '1 MB')
  assert.equal(memory(1536 * 1024), '1.5 GB')
  assert.equal(memory(null), '—')
})

test('combine search terms and match exact host or container ports', () => {
  const cache = { port: 16379, container: { runtime: 'Podman', name: 'cache', port: 6379 } }
  const host = { port: 63790, process: 'cache' }
  const find = query => [...groups([host, cache], query, false)].flat()
  for (const query of ['PODMAN :6379', ':16379 cache', 'cache podman']) {
    assert.deepEqual(find(query), [cache])
  }
  assert.deepEqual(find(':637'), [])
  assert.deepEqual(find('host :63790'), [host])
})
