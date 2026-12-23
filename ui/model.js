export const titles = {
  health: 'Health', port: 'Port', process: 'Process / container', runtime: 'Runtime', type: 'Type',
  project: 'Project / image', uptime: 'Uptime', cpu: 'CPU', memory: 'Memory',
  memoryPercent: 'Mem %', pid: 'PID', tools: 'Actions'
}
export const defaults = ['health', 'port', 'process', 'runtime', 'type', 'project', 'uptime', 'tools']
export const locked = ['port', 'tools']

export function layout(columns, legacy = false) {
  if (!Array.isArray(columns)) return [...defaults]
  const valid = columns.filter(key => Object.hasOwn(titles, key))
  if (!valid.length) return [...defaults]
  const order = [...new Set([...valid, ...locked])]
  if (legacy && !order.includes('runtime')) {
    const anchor = order.includes('process') ? 'process' : 'port'
    order.splice(order.indexOf(anchor) + 1, 0, 'runtime')
  }
  return order
}

export function runtime(row) {
  return row.container?.runtime || 'Host'
}

export function trayDisplay(settings, total) {
  const style = settings.trayStyle
  if (style === 'badge' || style === 'boltBadge') return { icon: style, count: total }
  const icon = settings.trayIcon
  const symbol = icon === 'custom' ? settings.traySymbol.trim() || '⚡' : ''
  return { icon, symbol, count: style === 'inline' ? total : null }
}

export function identity(row) {
  return JSON.stringify([row.pid, row.port, row.container?.runtime, row.container?.name, row.container?.port, row.address])
}

export function groups(rows, query, containers) {
  const terms = query.toLowerCase().match(/\S+/g) || []
  const groups = new Map()
  for (const row of [...rows].sort((a, b) => a.port - b.port)) {
    const c = row.container
    if (containers && !c) continue
    if (terms.length) {
      const fields = [row.port, row.process, row.project, row.path, row.pid, row.framework,
        row.address, c?.name, c?.image, runtime(row), c?.port].join(' ').toLowerCase()
      const matches = terms.every(term => /^:\d+$/.test(term)
        ? term === ':' + row.port || (c && term === ':' + c.port)
        : fields.includes(term))
      if (!matches) continue
    }
    const key = c ? JSON.stringify([c.runtime, c.name]) : row.path || row
    if (!groups.has(key)) groups.set(key, [])
    groups.get(key).push(row)
  }
  return groups.values()
}

export function duration(seconds) {
  const d = Math.floor(seconds / 86400)
  const h = Math.floor(seconds / 3600) % 24
  const m = Math.floor(seconds / 60) % 60
  if (d) return `${d}d ${h}h`
  if (h) return `${h}h ${m}m`
  return m ? `${m}m` : `${seconds}s`
}

export function memory(kb) {
  if (kb == null) return '—'
  if (kb < 1024) return `${kb} KB`
  if (kb < 1024 ** 2) return `${Math.round(kb / 1024)} MB`
  return `${(kb / 1024 ** 2).toFixed(1)} GB`
}
