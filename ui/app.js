import { titles, defaults, locked, layout, identity, groups, duration, memory, runtime, trayDisplay } from './model.js'

const $ = selector => document.querySelector(selector)
const { invoke } = window.__TAURI__.core
const prefKey = 'portbar.settings'
const settings = { autoWatch: true, defaultShowAll: false, notifyOnNewPort: false }
let rows = [], watching, mode, loadedMode, scanning = false, queued = false
let messageTimer

function message(text) {
  clearTimeout(messageTimer)
  $('#message').textContent = text
  $('#message').hidden = false
  messageTimer = setTimeout(() => { $('#message').hidden = true }, 4000)
}

async function command(name, args, success) {
  try {
    await invoke(name, args)
    if (success) message(success)
  } catch (error) {
    message(String(error))
  }
}

function element(tag, className, text) {
  const el = document.createElement(tag)
  el.className = className
  if (text != null) el.textContent = text
  return el
}

function icon(id) {
  const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg')
  const use = document.createElementNS(svg.namespaceURI, 'use')
  use.setAttribute('href', '#' + id)
  svg.setAttribute('aria-hidden', 'true')
  svg.append(use)
  return svg
}

function button(symbol, title, click) {
  const btn = element('button', symbol)
  btn.append(icon(symbol))
  btn.title = title
  btn.setAttribute('aria-label', title)
  btn.disabled = !click
  btn.onclick = click
  return btn
}

function confirmStop(row) {
  const c = row.container
  $('#terminate').textContent = c ? 'Stop container' : 'Stop process'
  const others = rows.filter(r => r.pid === row.pid && r.port !== row.port).map(r => ':' + r.port)
  $('#question').textContent = `Stop ${row.container?.name || row.process} on :${row.port}?`
  $('#consequence').textContent = `This ends process ${row.pid}.` +
    (others.length ? ' It also listens on ' + others.join(', ') + '.' : '') +
    (row.project ? ` Other services in ${row.project} may be affected.` : '')
  if (c) {
    $('#question').textContent = 'Stop ' + c.name + ' in ' + c.runtime + '?'
    $('#consequence').textContent = 'This stops the entire container and all its published ports. The runtime removes containers configured for automatic removal.'
  }
  $('#terminate').onclick = async () => {
    $('#confirm').close()
    message(`Stopping ${c?.name || row.process}…`)
    if (c) await command('stop_container', {runtime: c.runtime, id: c.id, port: row.port}, 'Stopped ' + c.name)
    else await command('terminate', { pid: row.pid, port: row.port }, `Stopped ${row.process}`)
    refresh()
  }
  $('#confirm').showModal()
}

function cell(key, row) {
  const td = element('td', key)
  const { container: c, port, pid } = row
  const percent = n => n == null ? '—' : n.toFixed(1) + '%'
  switch (key) {
    case 'health': {
      const dot = element('span', 'dot ' + row.health)
      dot.setAttribute('role', 'img')
      dot.setAttribute('aria-label', row.health)
      td.title = row.health
      td.append(dot)
      break
    }
    case 'port': {
      const scope = element('small', row.exposed ? 'exposed' : '', row.exposed ? 'Network' : 'Local')
      scope.prepend(icon(row.exposed ? 'network' : 'screen'))
      const label = element('strong', '', ':' + port)
      if (c) label.append(element('span', 'target', ' → ' + c.port))
      td.append(label, scope)
      td.title = row.address + (c ? ` · Host ${port} → container ${c.port}` : '')
      break
    }
    case 'process': {
      const name = c?.name || row.process
      const meta = element('small', c ? 'container-runtime' : '', c?.runtime || (pid ? 'PID ' + pid : 'Unknown PID'))
      if (c) meta.prepend(icon('cube'))
      td.append(element('b', 'clip', name), meta)
      td.title = [name, meta.textContent, c?.image || row.path].filter(Boolean).join(' · ')
      break
    }
    case 'runtime': {
      const label = element('span', c ? 'container-runtime' : '', runtime(row))
      label.prepend(icon(c ? 'cube' : 'screen'))
      td.append(label)
      break
    }
    case 'project':
      td.title = c?.image || row.path || row.project || ''
      td.append(element('span', 'clip', c?.image || row.project || '—'))
      break
    case 'type':
      td.textContent = row.framework && row.framework !== 'Unknown' ? row.framework : c ? 'Container' : 'TCP service'
      break
    case 'uptime': td.textContent = c && !row.uptime ? '—' : duration(row.uptime); break
    case 'cpu':
    case 'memory':
    case 'memoryPercent': {
      const cpu = key === 'cpu'
      const value = cpu ? row.cpu : row.memory_percent
      td.textContent = key === 'memory' ? memory(row.rss_kb) : percent(value)
      if (value != null) {
        const bar = element('progress', '')
        bar.setAttribute('aria-hidden', 'true')
        bar.max = 100
        bar.value = Math.min(value, 100)
        if (value >= (cpu ? 85 : 15)) bar.className = 'high'
        else if (value >= (cpu ? 50 : 5)) bar.className = 'medium'
        td.append(bar)
      }
      break
    }
    case 'pid': td.textContent = pid ?? '—'; break
    case 'tools': {
      const actions = element('div', 'actions')
      if (row.web) actions.append(button('open', `Open :${port} in browser`, () => command('open_port', { port, target: c?.port })))
      actions.append(button('copy', `Copy :${port}`, () => command('copy_port', { port }, `Copied :${port}`)))
      if (c?.id || (row.can_stop && pid && !c)) {
        actions.append(button('stop', `Stop ${row.container?.name || row.process} on :${port}`, () => confirmStop(row)))
      } else {
        actions.append(button('stop', 'Protected listener. Manage this port through its owning service or runtime.'))
      }
      td.append(actions)
    }
  }
  return td
}

function render() {
  $('table').classList.toggle('show-runtime', loadedMode === 'all' && settings.columns.includes('runtime'))
  const body = $('tbody')
  const existing = new Map([...body.rows].map(tr => [tr.key, tr]))
  let index = 0
  for (const group of groups(rows, $('#query').value, loadedMode === 'containers')) {
    for (const row of group) {
      const key = identity(row)
      const tr = existing.get(key) || document.createElement('tr')
      existing.delete(key)
      tr.key = key
      tr.classList.toggle('related', group.length > 1)
      tr.classList.toggle('first', group.length > 1 && row === group[0])
      tr.classList.toggle('last', group.length > 1 && row === group.at(-1))
      // Leave action buttons and keyboard focus intact on watch ticks.
      const snapshot = JSON.stringify([row.process, row.can_stop, row.web, row.container?.port, row.container?.id, row.project, settings.columns])
      if (tr.snapshot !== snapshot) {
        tr.replaceChildren(...settings.columns.map(key => cell(key, row)))
        tr.snapshot = snapshot
      } else {
        settings.columns.forEach((key, i) => {
          if (key !== 'tools') tr.cells[i].replaceWith(cell(key, row))
        })
      }
      if (body.rows[index] !== tr) body.insertBefore(tr, body.rows[index] || null)
      index++
    }
  }
  for (const tr of existing.values()) tr.remove()
  $('#count').textContent = index
  $('#empty').hidden = index > 0
  const containers = new Set(rows.filter(r => r.container).map(r => r.container.runtime + '/' + r.container.name)).size
  $('#summary').textContent = `${containers} container${containers === 1 ? '' : 's'}`
  if (!index) {
    const filtered = $('#query').value.trim() || loadedMode !== 'all'
    $('#empty h2').textContent = filtered ? 'No matching ports' : 'No listening ports'
    $('#empty p').textContent = $('#query').value.trim() ? 'Try another port, process or image.'
      : loadedMode === 'containers' ? 'Check Docker or Podman for published TCP ports.'
      : loadedMode === 'filtered' ? 'Select All to include system processes.' : 'Start a local service and refresh.'
  }
}

function countBadge(count, bolt) {
  const canvas = document.createElement('canvas')
  const ctx = canvas.getContext('2d')
  const text = String(count)
  const font = 'bold 26px system-ui, sans-serif'
  ctx.font = font
  const digits = Math.ceil(ctx.measureText(text).width)
  const inset = bolt ? 30 : 10
  // Two pixels per point, including the vertical margins of the 22pt menu bar item.
  canvas.width = inset + digits + 10
  canvas.height = 44
  ctx.fillStyle = '#5241ae'
  ctx.roundRect(0, 4, canvas.width, 36, 10)
  ctx.fill()
  if (bolt) {
    ctx.save()
    ctx.translate(3, 6)
    ctx.scale(1.3, 1.3)
    ctx.fillStyle = '#ffce55'
    ctx.fill(new Path2D($('#bolt path').getAttribute('d')))
    ctx.restore()
  }
  ctx.font = font
  ctx.fillStyle = 'white'
  ctx.fillText(text, inset, 32)
  canvas.setAttribute('aria-label', (bolt ? 'Bolt and ' : '') + text + ' ports')
  return canvas
}

let lastTray
async function tray() {
  const display = trayDisplay(settings, rows.length)
  const { icon: selected, symbol, count } = display
  const custom = selected === 'custom'
  const state = JSON.stringify(display)
  if (state === lastTray) return
  lastTray = state
  $('#traySymbol').hidden = $('label[for=traySymbol]').hidden = !custom
  const preview = $('#trayPreview')
  const badge = selected === 'badge' || selected === 'boltBadge'
  $('#trayIcons').hidden = badge
  preview.classList.toggle('brand', selected === 'portbar')
  try {
    if (badge) {
      const canvas = countBadge(count, selected === 'boltBadge')
      preview.replaceChildren(canvas)
      const { data } = canvas.getContext('2d').getImageData(0, 0, canvas.width, canvas.height)
      await invoke('tray_icon', { icon: 'badge', symbol: '', count: null, pixels: Array.from(data) })
    } else {
      preview.replaceChildren(custom ? symbol : icon({ portbar: 'bolt', network: 'network', computer: 'screen' }[selected]))
      if (count !== null) preview.append(element('span', '', count))
      await invoke('tray_icon', display)
    }
    if (lastTray === state) $('#trayError').textContent = ''
  } catch (error) {
    if (lastTray !== state) return
    lastTray = null
    $('#trayError').textContent = 'Cannot update tray. ' + error
  }
}

async function refresh() {
  if (scanning) {
    queued = true
    return
  }
  scanning = true
  $('#refresh').disabled = true
  const requested = mode
  try {
    const next = await invoke('scan', { includeAll: requested !== 'filtered' })
    if (requested !== mode) return
    if (loadedMode === mode && settings.notifyOnNewPort) {
      const previous = new Set(rows.map(identity))
      const ports = next.filter(row => !previous.has(identity(row))).map(row => row.port)
      if (ports.length) command('notify_ports', { ports: [...new Set(ports)] })
    }
    loadedMode = mode
    if (rows.length !== next.length) {
      for (const count of document.querySelectorAll('.tray-styles strong')) count.textContent = next.length
    }
    rows = next
    $('#warning').hidden = $('#retry').hidden = true
    $('#timestamp').textContent = 'Updated ' + new Date().toLocaleTimeString()
    render()
    tray()
  } catch (error) {
    if (requested !== mode) return
    if (loadedMode) selectMode(loadedMode)
    $('#warning').textContent = 'Scan failed. ' + error
    $('#warning').hidden = false
    if (!loadedMode) {
      $('#empty h2').textContent = 'Cannot scan ports'
      $('#timestamp').textContent = 'Scan failed'
      $('#retry').hidden = false
    }
  } finally {
    scanning = false
    $('#refresh').disabled = false
    if (queued) {
      queued = false
      refresh()
    }
  }
}

function selectMode(value) {
  mode = value
  for (const btn of document.querySelectorAll('[data-mode]')) {
    btn.setAttribute('aria-pressed', btn.dataset.mode === value)
  }
}

function watch(value) {
  watching = value
  $('#watch').setAttribute('aria-pressed', value)
  $('#watch span').textContent = value ? 'Watching' : 'Paused'
  $('#watch use').setAttribute('href', value ? '#pulse' : '#pause')
  $('#watch').title = value ? 'Pause automatic refresh' : 'Refresh every 3 seconds'
  previewHeader()
  if (value && loadedMode) refresh()
}

function previewHeader() {
  const preview = $('#preview')
  const mark = $('#toolbar .mark').cloneNode(true)
  preview.replaceChildren(mark, element('strong', '', 'Listening ports'))
  for (const control of document.querySelectorAll('#toolbar button')) {
    const item = element('span', control.id === 'watch' ? 'line push' : 'line')
    item.append(...Array.from(control.children, child => child.cloneNode(true)))
    preview.append(item)
  }
}

function applyHeader() {
  const mark = $('#toolbar .mark')
  const hidden = settings.headerIcon === 'hidden'
  mark.toggleAttribute('hidden', hidden)
  if (!hidden) mark.querySelector('use').setAttribute('href', '#' + settings.headerIcon)
  $('#watch span').hidden = settings.toolbarStyle === 'icons'
  $('#refresh span').hidden = $('#settings span').hidden = settings.toolbarStyle !== 'labels'
  $('#toolbar').dataset.style = settings.toolbarStyle
  previewHeader()
}

function initHeader(saved) {
  const mac = navigator.platform.startsWith('Mac')
  if (navigator.platform.startsWith('Win')) $('#inlineLabel').textContent = 'Tooltip count'
  $('#customOption').hidden = !mac
  if (!mac) $('[aria-controls=menuBar]').textContent = 'Tray'
  const field = $('#traySymbol')
  settings.traySymbol = typeof saved?.traySymbol === 'string' ? saved.traySymbol.slice(0, field.maxLength) : ''
  field.value = settings.traySymbol
  field.oninput = () => {
    settings.traySymbol = field.value
    tray()
    save()
  }
  for (const name of ['headerIcon', 'toolbarStyle', 'trayIcon', 'trayStyle']) {
    const options = [...document.querySelectorAll(`input[name="${name}"]`)]
    const value = saved?.[name] ?? (name === 'trayStyle' && saved?.showCount === true ? 'inline' : '')
    const selected = options.find(input => !input.parentElement.hidden && input.value === value) || options[0]
    selected.checked = true
    settings[name] = selected.value
    for (const input of options) {
      input.onchange = () => {
        settings[name] = input.value
        if (name === 'trayIcon' || name === 'trayStyle') tray()
        else applyHeader()
        save()
      }
    }
  }
  applyHeader()
  tray()
}

function initSettings() {
  const dialog = $('#preferences')
  const tabs = dialog.querySelectorAll('button[aria-controls]')
  for (const tab of tabs) {
    tab.onclick = () => {
      for (const button of tabs) {
        button.setAttribute('aria-pressed', button === tab)
        document.getElementById(button.getAttribute('aria-controls')).hidden = button !== tab
      }
    }
  }
  // WebKit versions without light dismiss deliver backdrop clicks to the dialog.
  dialog.onclick = event => {
    if (event.target !== dialog) return
    const box = dialog.getBoundingClientRect()
    if (event.clientX < box.left || event.clientX >= box.right ||
        event.clientY < box.top || event.clientY >= box.bottom) dialog.close()
  }
  $('#settings').onclick = openSettings
  $('#done').onclick = () => dialog.close()
  $('#reset').onclick = () => updateColumns([...defaults])
}

function initScrolling() {
  const list = $('main')
  function sync() {
    const range = list.scrollWidth - list.clientWidth
    $('#scrollControls').hidden = range <= 1
    list.classList.toggle('wide', range > 1)
    $('#left').disabled = list.scrollLeft <= 1
    $('#right').disabled = list.scrollLeft >= range - 1
  }
  const resize = new ResizeObserver(sync)
  resize.observe(list)
  resize.observe($('table'))
  list.addEventListener('scroll', sync)
  $('#left').onclick = () => list.scrollBy(-list.clientWidth * 0.7, 0)
  $('#right').onclick = () => list.scrollBy(list.clientWidth * 0.7, 0)
  list.onpointerdown = event => {
    if (event.pointerType !== 'mouse' || event.button !== 0 || !list.classList.contains('wide') ||
        !event.target.closest('table') || event.target.closest('button') ||
        (settings.editColumns && event.target.closest('th'))) return
    const origin = list.scrollLeft + event.clientX
    list.setPointerCapture(event.pointerId)
    list.onpointermove = move => { list.scrollLeft = origin - move.clientX }
    list.onlostpointercapture = () => { list.onpointermove = null }
  }
  list.addEventListener('wheel', event => {
    if (!event.shiftKey || event.deltaX || list.scrollWidth <= list.clientWidth) return
    event.preventDefault()
    list.scrollLeft += event.deltaY
  }, { passive: false })
}

function openSettings() {
  if (!document.querySelector('dialog[open]')) $('#preferences').showModal()
}

function trayAction({ payload }) {
  switch (payload) {
    case 'watch': watch(!watching); break
    case 'show':
    case 'refresh': refresh(); break
    case 'settings': openSettings(); break
  }
}

function save() {
  try {
    localStorage.setItem(prefKey, JSON.stringify(settings))
  } catch {
    message('Cannot save settings on this device.')
  }
}

function updateColumns(columns, focus, direction) {
  settings.columns = columns
  settings.layoutVersion = 2
  save()
  const headers = columns.map(key => {
    const th = element('th', key, titles[key])
    th.scope = 'col'
    th.dataset.column = key
    th.tabIndex = settings.editColumns ? 0 : -1
    th.title = settings.editColumns ? titles[key] + ' · Drag to move, or use Alt + Left / Right' : titles[key]
    const moveTo = target => {
      if (!target || target === th) return
      const order = columns.filter(column => column !== key)
      order.splice(columns.indexOf(target.dataset.column), 0, key)
      updateColumns(order)
      $('thead th[data-column="' + key + '"]').focus()
    }
    th.onpointerdown = event => {
      if (settings.editColumns && event.target.closest('button') == null && event.button === 0 && event.isPrimary) th.setPointerCapture(event.pointerId)
    }
    th.onpointerup = event => {
      if (!th.hasPointerCapture(event.pointerId)) return
      moveTo(document.elementFromPoint(event.clientX, event.clientY)?.closest('thead th'))
    }
    th.onkeydown = event => {
      if (!settings.editColumns || !event.altKey || !['ArrowLeft', 'ArrowRight'].includes(event.key)) return
      event.preventDefault()
      const visible = [...th.parentElement.cells].filter(cell => cell.offsetWidth)
      moveTo(visible[visible.indexOf(th) + (event.key === 'ArrowLeft' ? -1 : 1)])
    }
    if (key === 'health') {
      th.setAttribute('aria-label', titles[key])
      th.replaceChildren(icon('pulse'))
    }
    if (settings.editColumns) {
      th.prepend(element('span', 'grip', '⠿ '))
      if (!locked.includes(key)) {
        const hide = element('button', 'hide-column', '×')
        hide.title = 'Hide ' + titles[key]
        hide.setAttribute('aria-label', hide.title)
        hide.onclick = () => updateColumns(columns.filter(column => column !== key))
        th.append(hide)
      }
    }
    return th
  })
  $('thead tr').replaceChildren(...headers)
  $('#columnCount').textContent = columns.length
  $('#availableColumns').replaceChildren()
  if (columns.length === Object.keys(titles).length)
    $('#availableColumns').append(element('p', '', 'All columns are in the table.'))
  $('#columns').replaceChildren()
  for (const key of new Set([...columns, ...Object.keys(titles)])) {
    const line = element('div', 'line')
    const label = element('label', '', key === 'runtime' ? 'Runtime (All)' : titles[key])
    const input = document.createElement('input')
    input.type = 'checkbox'
    input.checked = columns.includes(key)
    input.disabled = locked.includes(key)
    input.onchange = () => updateColumns(input.checked ? [...columns, key] : columns.filter(k => k !== key), key)
    label.prepend(input)
    if (input.disabled) label.append(element('small', '', 'Required'))
    line.append(label)
    if (input.checked) {
      const i = columns.indexOf(key)
      function move(delta) {
        const order = [...columns]
        order.splice(i, 1)
        order.splice(i + delta, 0, key)
        updateColumns(order, key, delta < 0 ? 'up' : 'down')
      }
      line.append(button('up', 'Move ' + titles[key] + ' up', i > 0 && (() => move(-1))),
        button('down', 'Move ' + titles[key] + ' down', i < columns.length - 1 && (() => move(1))))
    }
    $(input.checked ? '#columns' : '#availableColumns').append(line)
    if (key === focus) {
      const control = direction && line.querySelector('.' + direction + ':enabled')
      const next = control || (input.disabled ? line.querySelector('button:enabled') : input)
      next.focus()
    }
  }
  if (loadedMode) render()
}

async function checkUpdate(manual) {
  if ($('#update').disabled) return
  $('#update').disabled = true
  $('#updateStatus').textContent = manual ? 'Checking for updates…' : ''
  try {
    const version = await invoke('check_update')
    if (version) {
      $('#settings').classList.add('available')
      $('#update').textContent = 'View release ' + version
      const managed = await invoke('brew_available')
      $('#upgrade').hidden = !managed
      $('#update').onclick = async () => {
        try {
          await invoke('open_release')
          if (!managed) {
            $('#restart').hidden = false
            $('#updateStatus').textContent = 'Install the release, then restart PortBar if it is still open.'
          }
        } catch (error) {
          $('#updateStatus').textContent = 'Cannot open release. ' + error
        }
      }
      if (localStorage.getItem('portbar.notifiedRelease') !== version) {
        await invoke('notify_update', { version })
        localStorage.setItem('portbar.notifiedRelease', version)
      }
    } else if (manual) $('#updateStatus').textContent = 'PortBar is up to date.'
  } catch (error) {
    if (manual) $('#updateStatus').textContent = 'Update check failed. ' + error
  } finally {
    $('#update').disabled = false
  }
}

async function upgrade() {
  if ($('#upgrade').disabled) return
  $('#upgrade').disabled = $('#update').disabled = true
  $('#updateStatus').textContent = 'Homebrew is updating PortBar. The app will restart automatically.'
  try {
    await invoke('upgrade')
  } catch (error) {
    $('#updateStatus').textContent = 'Upgrade failed. ' + error
    $('#upgrade').disabled = $('#update').disabled = false
  }
}

function initTheme(preference) {
  const system = window.matchMedia('(prefers-color-scheme: dark)')
  const options = document.querySelectorAll('input[name=theme]')
  function renderTheme() {
    document.documentElement.dataset.theme = settings.theme === 'system'
      ? (system.matches ? 'dark' : 'light') : settings.theme
  }
  async function applyTheme(theme) {
    settings.theme = theme
    renderTheme()
    try {
      await window.__TAURI__.app?.setTheme?.(theme === 'system' ? null : theme)
    } catch (error) {
      message('Cannot update window theme. ' + error)
    }
  }
  for (const option of options) {
    if (option.value === preference) option.checked = true
    option.onchange = () => {
      applyTheme(option.value)
      save()
    }
  }
  system.addEventListener('change', renderTheme)
  applyTheme($('input[name=theme]:checked').value)
}

async function start() {
  let saved
  try {
    saved = JSON.parse(localStorage.getItem(prefKey)) || await invoke('legacy_preferences')
  } catch {
    message('Cannot load saved settings. Using defaults.')
  }
  for (const key of Object.keys(settings)) {
    const checkbox = $('#' + key)
    if (typeof saved?.[key] === 'boolean') settings[key] = saved[key]
    checkbox.checked = settings[key]
    checkbox.onchange = () => {
      settings[key] = checkbox.checked
      save()
    }
  }
  settings.editColumns = saved?.editColumns === true
  const edit = $('#editColumns')
  function syncEdit() {
    $('table').classList.toggle('editing', settings.editColumns)
    edit.setAttribute('aria-pressed', String(settings.editColumns))
    edit.textContent = settings.editColumns ? 'Done' : 'Edit columns'
  }
  edit.onclick = () => {
    settings.editColumns = !settings.editColumns
    syncEdit()
    updateColumns(settings.columns)
  }
  syncEdit()
  initHeader(saved)
  initTheme(saved?.theme)
  updateColumns(layout(saved?.columns, saved?.layoutVersion == null))
  watch(settings.autoWatch)
  selectMode(settings.defaultShowAll ? 'all' : 'filtered')
  for (const btn of document.querySelectorAll('[data-mode]')) {
    btn.onclick = () => {
      selectMode(btn.dataset.mode)
      refresh()
    }
  }
  refresh()
  setInterval(() => { if (watching && !scanning) refresh() }, 3000)
  $('#query').oninput = () => { if (loadedMode) render() }
  $('#watch').onclick = () => watch(!watching)
  $('#retry').onclick = $('#refresh').onclick = refresh
  initSettings()
  initScrolling()
  window.__TAURI__.event?.listen('tray-action', trayAction)?.catch(error => message(String(error)))
  $('#cancel').onclick = () => $('#confirm').close()
  $('#quit').onclick = () => command('quit')
  $('#update').onclick = () => checkUpdate(true)
  $('#restart').onclick = () => command('restart')
  $('#upgrade').onclick = upgrade
  document.addEventListener('keydown', event => {
    if ((event.metaKey || event.ctrlKey) && event.key === 'f' && !$('dialog[open]')) {
      event.preventDefault()
      $('#query').select()
      $('#query').focus()
    }
  })
  checkUpdate(false)
  setInterval(() => checkUpdate(false), 6 * 60 * 60 * 1000)
  $('#version').textContent = 'PortBar ' + await invoke('version')
}

start()
