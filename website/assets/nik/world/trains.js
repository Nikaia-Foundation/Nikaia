/* What runs on the rails: a small steam locomotive, the flat car it pushes in
   front of it for the values at hand, and the open wagons behind it, one for
   each name. Every form is put up once and stands wherever `put` sets it.
   In the frame of a car x runs along the track and y = 0 is the rail. */
import { SCALE } from './network.js'

const RED = [.62, .04, .03], TEAL = [.03, .32, .38], GREEN = [.02, .2, .12], INK = [.045, .045, .055], GLASS = [.35, .55, .62], PALE = [.95, .9, .75], COAL = [.02, .02, .025], ORANGE = [.9, .3, .05]
/** Middle to middle on the track, in the units of the world: value car to locomotive, and how far a car's floor lies above the rail. */
export const PUSH = .64, FLOOR = .13
const WHEEL = .125, DRIVER = .16, AXLES = { loco: [-.36, 0, .36], flat: [-.42, .42], wagon: [-.25, .25] }

export function trains(THREE, make, group) {
  const { STEEL, IRON, GOLD, PLANK, WOOD } = make.tones, M4 = THREE.Matrix4
  // A cylinder that lies along the track, from x on; and one across it.
  const along = (s, x, y, z, r, top, long, tone, sides = 18) => s.turned(new M4().makeTranslation(x, y, z).multiply(new M4().makeRotationZ(-Math.PI / 2)), (t) => t.post(0, 0, 0, r, top, long, tone, sides))
  const across = (s, x, y, z, r, long, tone, sides = 18) => s.turned(new M4().makeTranslation(x, y, z - long / 2).multiply(new M4().makeRotationX(Math.PI / 2)), (t) => t.post(0, 0, 0, r, r, long, tone, sides))
  // Buffers, hook and beam at both ends of a frame.
  const ends = (s, half, tone) => { for (const e of [-1, 1]) { s.box(e * half, .2, 0, .045, .13, .56, tone); for (const z of [-.18, .18]) { along(s, e > 0 ? half : -half - .055, .2, z, .022, .022, .055, IRON); along(s, e > 0 ? half + .05 : -half - .07, .2, z, .05, .05, .02, STEEL) } s.box(e * (half + .045), .19, 0, .08, .025, .025, IRON) } }
  const boxes = (s, axles, r) => { for (const x of axles) for (const z of [-1, 1]) { s.box(x, r + .02, z * .285, .09, .1, .03, IRON).box(x, r + .085, z * .285, .24, .018, .035, STEEL).box(x, r + .105, z * .285, .16, .018, .035, STEEL) } }

  const loco = (s) => {
    s.box(0, .23, 0, 1.06, .07, .44, INK); ends(s, .53, RED)
    s.box(0, .345, 0, 1.08, .025, .72, INK); for (const z of [-.36, .36]) s.box(0, .33, z, 1.08, .055, .015, RED)
    // boiler, its bands, the smoke box with its door
    along(s, -.16, .56, 0, .185, .185, .52, GREEN); along(s, .33, .56, 0, .195, .195, .17, INK); for (const x of [-.13, .02, .17, .31]) along(s, x, .56, 0, .191, .191, .018, GOLD)
    s.ball(.5, .56, 0, [.035, .155, .155], IRON); along(s, .5, .56, 0, .17, .165, .015, STEEL); along(s, .52, .56, 0, .025, .02, .035, GOLD, 10); s.box(.535, .56, 0, .012, .2, .02, STEEL)
    s.box(.38, .4, 0, .2, .1, .26, INK).box(-.02, .4, 0, .3, .08, .24, INK)
    // chimney, domes, whistle, the pipes along the side
    s.post(.415, .73, 0, .062, .05, .16, INK, 18).post(.415, .88, 0, .055, .08, .045, INK, 18).post(.415, .92, 0, .082, .082, .014, GOLD, 18)
    s.post(.2, .73, 0, .075, .07, .05, GOLD, 18).ball(.2, .78, 0, [.07, .065, .07], GOLD); s.post(.02, .73, 0, .07, .065, .04, GREEN, 18).ball(.02, .77, 0, [.065, .05, .065], GREEN)
    s.post(-.09, .73, .05, .012, .012, .09, GOLD, 10).ball(-.09, .83, .05, .02, GOLD)
    for (const z of [-1, 1]) { along(s, -.16, .64, z * .19, .009, .009, .6, GOLD, 8); for (const x of [-.02, .2, .4]) s.ball(x, .64, z * .19, .014, GOLD); s.box(.2, .43, z * .27, .3, .13, .13, GREEN).box(.2, .5, z * .27, .31, .014, .14, GOLD).post(.2, .5, z * .27, .025, .025, .025, GOLD, 10) }
    // cylinders and steps
    for (const z of [-1, 1]) { along(s, .36, .2, z * .34, .062, .062, .16, RED); for (const x of [.35, .515]) along(s, x, .2, z * .34, .067, .067, .012, STEEL); s.box(-.44, .2, z * .37, .1, .016, .06, IRON).box(-.44, .27, z * .355, .1, .14, .012, INK) }
    // lamp at the front
    s.box(.52, .39, 0, .03, .08, .03, IRON); along(s, .5, .445, 0, .045, .05, .06, GOLD); s.ball(.562, .445, 0, [.012, .038, .038], PALE)
    // the cab: low walls, posts, panes, a bent roof; the coal behind it
    for (const z of [-1, 1]) { s.box(-.35, .47, z * .3, .36, .24, .025, GREEN).box(-.35, .6, z * .3, .38, .02, .04, GOLD); for (const x of [-.52, -.18]) s.box(x, .72, z * .3, .03, .26, .03, GREEN); s.box(-.35, .83, z * .3, .36, .04, .03, GREEN); s.box(-.35, .47, z * .316, .2, .12, .004, GOLD).box(-.35, .47, z * .319, .18, .1, .004, RED) }
    s.box(-.17, .47, 0, .025, .24, .6, GREEN).box(-.17, .83, 0, .025, .05, .6, GREEN).box(-.17, .7, 0, .025, .24, .05, GREEN); for (const z of [-.15, .15]) s.box(-.17, .7, z, .01, .2, .2, GLASS)
    s.box(-.53, .5, 0, .03, .3, .6, GREEN).box(-.19, .5, 0, .02, .1, .14, ORANGE).box(-.35, .36, 0, .36, .02, .58, WOOD)
    s.sheet((u, v) => [-.58 + u * .46, .85 + .075 * Math.sin(v * Math.PI), .37 - v * .74], 1, 12, INK, .022)
    for (const [x, y, z, r] of [[-.46, .52, -.16, .07], [-.45, .54, 0, .08], [-.46, .52, .15, .07], [-.41, .47, .08, .06], [-.41, .47, -.09, .06]]) s.ball(x, y, z, [r, r * .7, r], COAL)
    s.box(-.56, .5, 0, .012, .1, .2, GOLD).box(-.568, .5, 0, .012, .08, .18, RED)
  }
  const planks = (s, long) => { const n = Math.round(long / .1); for (let i = 0; i < n; i++) s.box(-long / 2 + (i + .5) * long / n, .245, 0, long / n - .008, .03, .62, i % 3 ? PLANK : WOOD) }
  const flat = (s) => {
    s.box(0, .2, 0, 1.2, .06, .4, IRON); for (const z of [-.3, .3]) s.box(0, .2, z, 1.22, .075, .035, ORANGE); ends(s, .62, ORANGE); planks(s, 1.22); boxes(s, AXLES.flat, WHEEL)
    // iron along the edge and short stakes at the corners hold what lies on it
    for (const z of [-1, 1]) { s.box(0, .275, z * .315, 1.22, .035, .02, STEEL); for (const x of [-.58, -.2, .2, .58]) s.box(x, .31, z * .325, .035, .12, .02, IRON) }
    for (const x of [-.6, .6]) s.box(x, .285, 0, .02, .05, .6, STEEL)
    for (const z of [-.26, .26]) along(s, -.28, .13, z, .018, .018, .56, STEEL, 8)
  }
  const wagon = (s) => {
    s.box(0, .2, 0, .8, .06, .4, IRON); ends(s, .42, INK); planks(s, .82); boxes(s, AXLES.wagon, WHEEL)
    for (const z of [-1, 1]) { s.box(0, .345, z * .325, .84, .19, .025, TEAL).box(0, .445, z * .325, .86, .018, .04, GOLD); for (const x of [-.41, .41]) s.box(x, .34, z * .34, .035, .21, .02, IRON) }
    for (const x of [-.41, .41]) { s.box(x, .33, 0, .025, .15, .64, TEAL).box(x, .412, 0, .035, .018, .64, GOLD); for (const z of [-.12, .12]) s.box(x * 1.04, .33, z, .012, .15, .03, IRON) }
  }
  // Two wheels on an axle: the tyre, the flange inside of it, spokes and hub.
  const wheels = (s) => {
    across(s, 0, 0, 0, .025, .6, IRON, 10)
    for (const e of [-1, 1]) {
      s.turned(new M4().makeTranslation(0, 0, e * .315), (t) => {
        across(t, 0, 0, -e * .022, 1.1 * WHEEL, .012, STEEL); across(t, 0, 0, 0, WHEEL, .034, STEEL); across(t, 0, 0, e * .003, WHEEL * .8, .034, INK); across(t, 0, 0, e * .01, WHEEL * .28, .044, RED, 12)
        for (let i = 0; i < 8; i++) { const a = i * Math.PI / 4; t.box(-Math.sin(a) * WHEEL * .5, Math.cos(a) * WHEEL * .5, e * .02, .016, WHEEL * .7, .014, RED, undefined, undefined, a) }
      })
    }
  }
  // The rod that joins the drivers, with the piston rod in front of it.
  const rods = (s) => { for (const z of [-1, 1]) { s.box(0, 0, z * .36, .78, .035, .018, STEEL); for (const x of AXLES.loco) { across(s, x, 0, z * .355, .03, .035, GOLD, 10) } s.box(.42, .012, z * .378, .2, .018, .016, IRON) } }

  const heap = (build, most) => { const mesh = make.many(build, Array.from({ length: most }, () => new M4())); mesh.count = 0; mesh.frustumCulled = false; group.add(mesh); return mesh }
  const forms = { loco: heap(loco, 24), flat: heap(flat, 24), wagon: heap(wagon, 72), wheels: heap(wheels, 264), rods: heap(rods, 24) }
  const place = new M4(), part = new M4(), spin = new M4(), size = new THREE.Vector3()
  const add = (mesh, m) => { if (mesh.count < mesh.instanceMatrix.count) mesh.setMatrixAt(mesh.count++, m) }
  return {
    start() { for (const k in forms) forms[k].count = 0 },
    /** A car at a point of the track, turned with it; `s` is how far it has come, for the wheels. */
    put(kind, p, turn, s, k = 1, lean = 0) {
      place.makeRotationY(turn).multiply(part.makeRotationZ(lean)).scale(size.setScalar(SCALE * k)).setPosition(p.x, p.y, p.z); add(forms[kind], place)
      const r = kind === 'loco' ? DRIVER : WHEEL, a = -s / SCALE / r
      for (const x of AXLES[kind]) add(forms.wheels, part.copy(place).multiply(spin.makeRotationZ(a).scale(size.setScalar(r / WHEEL)).scale(size.set(1, 1, WHEEL / r)).setPosition(x, r, 0)))
      if (kind === 'loco') add(forms.rods, part.copy(place).multiply(spin.makeTranslation(-Math.sin(a) * r * .55, r + Math.cos(a) * r * .55, 0)))
    },
    done() { for (const k in forms) forms[k].instanceMatrix.needsUpdate = true },
  }
}
