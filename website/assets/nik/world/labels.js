/* Everything that is written in the world, in one picture: signs, numbers,
   letters. A cell is twice as wide as high; a big cell holds a contract. */
const FONT = 'ui-monospace, Menlo, Consolas, monospace', PLAIN = 'system-ui, sans-serif'
export const STYLES = {
  sign: { paper: '#fbf3df', ink: '#2b2118', edge: '#6b4a2a' }, name: { paper: '#24505a', ink: '#ffffff', edge: '#e9d9a8' },
  hole: { paper: '#17252c', ink: '#ffe9a8', edge: '#f0a821' }, tile: { ink: '#ffffff' }, dark: { ink: '#1d1a17' },
  yes: { paper: '#1f7a45', ink: '#ffffff', edge: '#ffffff' }, no: { paper: '#a8321c', ink: '#ffffff', edge: '#ffffff' },
  word: { paper: '#fbf3df', ink: '#2b2118', edge: '#6b4a2a', plain: true }, home: { paper: '#f0b429', ink: '#2b2118', edge: '#6b4a2a', plain: true },
  crab: { mark: true }, contract: { big: true }, screen: { big: true, screen: true },
}
export function labels(THREE, W, H, big = 0) {
  const canvas = Object.assign(document.createElement('canvas'), { width: W, height: H }), pen = canvas.getContext('2d')
  const map = new THREE.CanvasTexture(canvas); map.colorSpace = 'srgb'; map.anisotropy = 8
  map.generateMipmaps = true; map.minFilter = THREE.LinearMipmapLinearFilter; map.magFilter = THREE.LinearFilter
  const cols = W / 128, rows = (H - big) / 64, cells = new Map(), used = [], bigs = new Map()
  let turn = 0
  const round = (x, y, w, h, r) => { pen.beginPath(); pen.roundRect(x, y, w, h, r) }
  const write = (text, x, y, w, size, style) => {
    let s = size
    do { pen.font = `700 ${s}px ${style.plain ? PLAIN : FONT}`; if (pen.measureText(text).width <= w) break; s -= 2 } while (s > 12)
    pen.fillText(text, x, y, w)
  }
  function draw(x, y, text, kind) {
    const style = STYLES[kind]
    pen.clearRect(x, y, 128, 64)
    pen.textAlign = 'center'; pen.textBaseline = 'middle'
    if (style.mark) return crab(x + 64, y + 34, 24)
    if (style.paper) { round(x + 3, y + 3, 122, 58, 9); pen.fillStyle = style.paper; pen.fill(); pen.lineWidth = 4; pen.strokeStyle = style.edge; pen.stroke() }
    pen.fillStyle = style.ink
    write(text, x + 64, y + 34, style.paper ? 108 : text.length > 1 ? 116 : 58, text.length < 2 && !style.plain ? 54 : 40, style)
  }
  function crab(x, y, r) {
    pen.save(); pen.translate(x, y); pen.scale(r / 24, r / 24)
    pen.strokeStyle = '#8e1f10'; pen.lineWidth = 4; pen.lineCap = 'round'
    for (const s of [-1, 1]) for (const k of [0, 1, 2]) { pen.beginPath(); pen.moveTo(s * 14, 6 + k * 3); pen.lineTo(s * (24 + k), 10 + k * 6 - 4); pen.lineTo(s * (27 - k * 2), 16 + k * 4); pen.stroke() }
    pen.fillStyle = '#d9401f'
    for (const s of [-1, 1]) { pen.beginPath(); pen.moveTo(s * 17, 0); pen.lineTo(s * 26, -10); pen.stroke(); pen.beginPath(); pen.arc(s * 28, -16, 8, s > 0 ? -1 : -1.2, s > 0 ? 4.4 : 4.2); pen.lineTo(s * 28, -16); pen.fill() }
    pen.beginPath(); pen.ellipse(0, 4, 21, 14, 0, 0, 7); pen.fill()
    pen.fillStyle = '#fff'; for (const s of [-1, 1]) { pen.beginPath(); pen.arc(s * 7, -8, 6, 0, 7); pen.fill() }
    pen.fillStyle = '#20130f'; for (const s of [-1, 1]) { pen.beginPath(); pen.arc(s * 6, -8, 3, 0, 7); pen.fill() }
    pen.restore()
  }
  /* where a text lies in the picture: [u0, v0, u1, v1]; `narrow` takes only the middle, for one letter on a block */
  function cell(text, kind = 'sign', keep = true, narrow = false) {
    const key = kind + '|' + text
    let c = cells.get(key)
    if (!c) {
      let i = used.length
      if (i < cols * rows) used.push(null)
      else { i = -1; let old = Infinity; used.forEach((u, k) => { if (!u.keep && u.turn < old) old = u.turn, i = k }); if (i < 0) i = 0; cells.delete(used[i].key) }
      c = used[i] = { key, x: (i % cols) * 128, y: ((i / cols) | 0) * 64, keep }
      cells.set(key, c); draw(c.x, c.y, text, kind); map.needsUpdate = true
    }
    c.turn = ++turn
    const a = narrow ? 32 : 0
    return [(c.x + a + .5) / W, 1 - (c.y + 63.5) / H, (c.x + 127.5 - a) / W, 1 - (c.y + .5) / H]
  }
  /* a contract: a name and up to four lines, each [sign, words] */
  function board(name, lines) {
    if (!bigs.has(name)) {
      const i = bigs.size, x = (i % (W / 512)) * 512, y = H - big + ((i / (W / 512)) | 0) * 256
      bigs.set(name, [x / W, 1 - (y + 256) / H, (x + 512) / W, 1 - y / H])
      round(x + 5, y + 5, 502, 246, 18); pen.fillStyle = '#fbf3df'; pen.fill(); pen.lineWidth = 8; pen.strokeStyle = '#a8321c'; pen.stroke()
      pen.textAlign = 'left'; pen.textBaseline = 'middle'; pen.fillStyle = '#2b2118'; pen.font = `700 46px ${FONT}`; pen.fillText(name, x + 26, y + 42, 350)
      crab(x + 440, y + 44, 30)
      lines.forEach(([head, words], k) => {
        const Y = y + 96 + k * 42
        pen.font = `600 26px ${PLAIN}`; pen.fillStyle = '#96301b'; pen.fillText(head, x + 26, Y, 120); pen.fillStyle = '#2b2118'
        let s = 30; do { pen.font = `600 ${s}px ${PLAIN}`; s -= 2 } while (pen.measureText(words).width > 340 && s > 18)
        pen.fillText(words, x + 142, Y, 346)
      })
      map.needsUpdate = true
    }
    return bigs.get(name)
  }
  function screen(text) { // the one screen of the world
    const x = W - 512, y = H - 256
    pen.fillStyle = '#10201a'; pen.fillRect(x, y, 512, 256); pen.fillStyle = '#9df5b8'; pen.textAlign = 'center'; pen.textBaseline = 'middle'
    if (text) write(text, x + 256, y + 128, 470, 64, {})
    map.needsUpdate = true
    return [x / W, 1 - (y + 256) / H, (x + 512) / W, 1 - y / H]
  }
  return { map, cell, board, screen }
}

/* Many flat rectangles in one mesh. `write` puts one: middle, half its width
   along `a`, half its height along `b`. */
export function sheetOf(THREE, material, count) {
  const g = new THREE.BufferGeometry(), at = new Float32Array(count * 12), uv = new Float32Array(count * 8), no = new Float32Array(count * 12), index = new Uint32Array(count * 6)
  for (let i = 0; i < count; i++) index.set([0, 1, 2, 0, 2, 3].map((k) => i * 4 + k), i * 6)
  g.setAttribute('position', new THREE.BufferAttribute(at, 3)); g.setAttribute('uv', new THREE.BufferAttribute(uv, 2)); g.setAttribute('normal', new THREE.BufferAttribute(no, 3)); g.setIndex(new THREE.BufferAttribute(index, 1))
  const mesh = new THREE.Mesh(g, material); mesh.frustumCulled = false
  let n = 0
  return {
    mesh, get n() { return n },
    start: () => { n = 0 },
    put(p, a, b, [u0, v0, u1, v1]) {
      if (n >= count) return
      const k = n * 12, nx = a[1] * b[2] - a[2] * b[1], ny = a[2] * b[0] - a[0] * b[2], nz = a[0] * b[1] - a[1] * b[0], l = Math.hypot(nx, ny, nz) || 1
      ;[[-1, -1], [1, -1], [1, 1], [-1, 1]].forEach(([s, t], c) => { for (let j = 0; j < 3; j++) at[k + c * 3 + j] = p[j] + s * a[j] + t * b[j]; no.set([nx / l, ny / l, nz / l], k + c * 3) })
      uv.set([u0, v0, u1, v0, u1, v1, u0, v1], n * 8); n++
    },
    done() { g.setDrawRange(0, n * 6); for (const k of ['position', 'uv', 'normal']) g.attributes[k].needsUpdate = true; return n },
  }
}
