import * as T from "three";
import { real } from "./models.js";
import { studio } from "./env.js";

export interface Face { icon: string; gauge?: number }
export interface LiveDeck {
  setFaces(faces: Face[]): void;
  press(index: number): void;
  hover(index: number): void;
  setNight(on: boolean): void;
  dispose(): void;
}
interface Options { base: (icon: string) => string; onPress: (i: number) => void; onReady: () => void; reduced: boolean }

const PX = 256;

/** Vrai FIFINE AmpliGame D6 dont les quinze touches s'enfoncent. */
export function createLiveDeck(canvas: HTMLCanvasElement, o: Options): LiveDeck {
  const renderer = new T.WebGLRenderer({ canvas, alpha: true, antialias: true });
  renderer.toneMapping = T.NeutralToneMapping;
  const scene = new T.Scene();
  scene.environment = studio(renderer);
  scene.environmentRotation.set(0.5, -0.35, 0);
  const camera = new T.PerspectiveCamera(24, 1, 1, 40);

  const faces = Array.from({ length: 15 }, () => {
    const c = document.createElement("canvas");
    c.width = c.height = PX;
    const map = new T.CanvasTexture(c);
    map.colorSpace = T.SRGBColorSpace;
    map.anisotropy = 8;
    const mat = new T.MeshPhysicalMaterial({ color: 0x020304, roughness: 0.22, emissive: 0xffffff, emissiveMap: map, envMapIntensity: 0.55 });
    return { c, map, mat, src: "", gauge: -1 };
  });
  const model = real("d6", null, 0, { own: (i: number) => faces[i].mat });
  scene.add(model.g);
  const hit = model.keys.map((k: any, i: number) => {
    const m = new T.Mesh(new T.PlaneGeometry(0.98, 0.98), new T.MeshBasicMaterial({ visible: false }));
    m.position.set(k.x, k.y, 0.09);
    m.userData.i = i;
    model.g.add(m);
    return m;
  });

  const images = new Map<string, Promise<HTMLImageElement>>();
  const load = (src: string) => {
    let p = images.get(src);
    if (!p) images.set(src, (p = new Promise((res, rej) => { const i = new Image(); i.onload = () => res(i); i.onerror = rej; i.src = src; })));
    return p;
  };
  const paint = async (i: number, f: Face) => {
    const face = faces[i], src = o.base(f.icon), gauge = f.gauge ?? -1;
    if (face.src === src && face.gauge === gauge) return;
    face.src = src; face.gauge = gauge;
    const img = await load(src);
    if (face.src !== src || face.gauge !== gauge) return;
    const x = face.c.getContext("2d")!;
    x.fillStyle = "#000"; x.fillRect(0, 0, PX, PX); x.imageSmoothingQuality = "high"; x.drawImage(img, 0, 0, PX, PX);
    if (gauge >= 0) { x.fillStyle = "rgba(255,255,255,.35)"; x.fillRect(56, 206, 144, 10); x.fillStyle = "#fff"; x.fillRect(56, 206, 1.44 * gauge, 10); }
    face.map.needsUpdate = true; dirty = true;
  };

  const st = Array.from({ length: 15 }, () => ({ z: 0, v: 0, down: 0 }));
  let dirty = true, seen = true, raf = 0, last = 0, night = 0, nightTo = 0, over = -1, ready = false;
  const aim = { x: 0, y: 0 }, cur = { x: 0, y: 0 };
  const narrow = () => canvas.clientWidth < 620;

  const resize = () => {
    const w = canvas.clientWidth, h = canvas.clientHeight;
    if (!w || !h) return;
    renderer.setPixelRatio(Math.min(devicePixelRatio, 2));
    renderer.setSize(w, h, false);
    camera.aspect = w / h;
    // le deck garde la même largeur relative quel que soit le cadre
    const need = (narrow() ? 7.6 : 9.2) / (2 * Math.tan((camera.fov * Math.PI) / 360)) / Math.min(camera.aspect, 1.62);
    camera.position.set(0, 0, need);
    camera.updateProjectionMatrix();
    dirty = true;
  };
  const frame = (now: number) => {
    raf = 0;
    if (!seen) return;
    const dt = Math.min(0.033, (now - last) / 1000 || 0.016); last = now;
    let busy = !o.reduced || dirty;
    cur.x += (aim.x - cur.x) * Math.min(1, dt * 6); cur.y += (aim.y - cur.y) * Math.min(1, dt * 6);
    night += (nightTo - night) * (o.reduced ? 1 : Math.min(1, dt * 5));
    st.forEach((s, i) => {
      const to = s.down > now ? -0.1 : i === over ? -0.02 : 0;
      if (o.reduced) s.z = to; else { s.v += ((to - s.z) * 900 - s.v * 26) * dt; s.z += s.v * dt; }
      if (s.down > now || Math.abs(s.v) > 0.001) busy = true;
      model.keys[i].k.position.z = s.z;
      const glow = Math.max(0, (s.down - now) / 180);
      model.keys[i].rm.material.color.setRGB(0.1 * glow * 6, 0.3 * glow * 6, glow * 6);
    });
    const t = o.reduced ? 3.1 : now / 1000;
    model.tick(t, 1 + 0.5 * night);
    scene.environmentIntensity = 2.3 - 1.7 * night;
    model.g.rotation.set(-0.6 + cur.y * 0.12, (narrow() ? 0.1 : -0.2) + cur.x * 0.16, narrow() ? 0.05 : 0.13);
    model.g.position.x = narrow() ? 0 : 0.75;
    model.g.position.y = (narrow() ? 0.75 : 0) + (o.reduced ? 0 : 0.05 * Math.sin(t * 1.1));
    renderer.render(scene, camera);
    dirty = false;
    if (!ready) { ready = true; o.onReady(); }
    if (busy) raf = requestAnimationFrame(frame);
  };
  const wake = () => { dirty = true; if (!raf && seen) raf = requestAnimationFrame(frame); };

  const ray = new T.Raycaster(), p = new T.Vector2();
  const pick = (e: PointerEvent) => {
    const r = canvas.getBoundingClientRect();
    p.set(((e.clientX - r.left) / r.width) * 2 - 1, 1 - ((e.clientY - r.top) / r.height) * 2);
    ray.setFromCamera(p, camera);
    const h = ray.intersectObjects(hit, false)[0];
    return h ? (h.object.userData.i as number) : -1;
  };
  const press = (i: number) => { st[i].down = performance.now() + 150; wake(); if (o.reduced) setTimeout(wake, 170); };
  const onMove = (e: PointerEvent) => {
    if (e.pointerType !== "mouse") return;
    aim.x = e.clientX / innerWidth - 0.5; aim.y = e.clientY / innerHeight - 0.5;
    over = e.target === canvas ? pick(e) : -1;
    canvas.style.cursor = over >= 0 ? "pointer" : "";
    if (o.reduced) { aim.x = aim.y = 0; } wake();
  };
  let at: [number, number, number] | null = null;
  const onDown = (e: PointerEvent) => { at = [pick(e), e.clientX, e.clientY]; if (e.pointerType === "mouse" && at[0] >= 0) press(at[0]); };
  const onUp = (e: PointerEvent) => {
    if (!at) return;
    const [i, x, y] = at; at = null;
    if (i >= 0 && Math.hypot(e.clientX - x, e.clientY - y) < 12) { press(i); o.onPress(i); }
  };
  addEventListener("pointermove", onMove, { passive: true });
  canvas.addEventListener("pointerdown", onDown);
  canvas.addEventListener("pointerup", onUp);
  const ro = new ResizeObserver(() => { resize(); wake(); });
  ro.observe(canvas);
  const io = new IntersectionObserver(([e]) => { seen = e.isIntersecting; if (seen) wake(); });
  io.observe(canvas);
  resize();

  return {
    setFaces(list) { Promise.all(list.map((f, i) => paint(i, f))).then(wake, () => {}); },
    press,
    hover(i) { over = i; wake(); },
    setNight(on) { nightTo = on ? 1 : 0; wake(); },
    dispose() {
      cancelAnimationFrame(raf); ro.disconnect(); io.disconnect();
      removeEventListener("pointermove", onMove);
      canvas.removeEventListener("pointerdown", onDown); canvas.removeEventListener("pointerup", onUp);
      scene.traverse((n: any) => { n.geometry?.dispose(); });
      renderer.dispose();
    },
  };
}
