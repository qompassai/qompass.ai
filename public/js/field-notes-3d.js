// Field Notes 3D atlas. The page's interactive components — the notes
// index, the research, the TIA-598 trainer, Light Show, the timeline,
// the glossary — become six objects in one small scene, all collapsed
// at load.
// Selecting an object (tap, click, or its label chip) expands the real
// section in the page below the stage; the sections themselves never
// move and are never duplicated, so every link, anchor, the timeline's
// era tabs, and the glossary search keep working exactly as served.
//
// The island stands down silently when WebGL is unavailable: the stage
// stays hidden and the page remains the plain, fully expanded page.
// Reduced motion: the scene is drawn once, still; selection still
// works, expansion is instant, nothing animates.
//
// Three.js is vendored locally (no CDN): /js/vendor/three.module.min.js
import * as THREE from "/js/vendor/three.module.min.js";

const stage = document.getElementById("fn3d-stage");
const canvas = document.getElementById("fn3d-canvas");
const atlas = document.getElementById("fn-atlas");

if (stage && canvas && atlas) {
  const start = () => {
    if (stage.dataset.fn3dStarted) return;
    stage.dataset.fn3dStarted = "1";
    try {
      init();
    } catch {
      // Any failure: leave the page exactly as served.
      stage.hidden = true;
      atlas.classList.remove("fn3d-on");
    }
  };
  // The island mutates hydrated DOM (section visibility), so it waits
  // for the hydration contract in src/lib.rs.
  if (window.__qompassHydrated) start();
  else window.addEventListener("qompass:hydrated", start, { once: true });
}

function init() {
  const reduced = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  const BRASS = new THREE.Color(0xc9a227);
  const CHERENKOV = new THREE.Color(0x5b8cff);
  const VIOLET = new THREE.Color(0x7c5cff);
  const PAPER = new THREE.Color(0xd8dce8);

  const renderer = new THREE.WebGLRenderer({ canvas, alpha: true, antialias: true });
  const smallScreen = Math.min(window.innerWidth, window.innerHeight) < 700;
  renderer.setPixelRatio(Math.min(window.devicePixelRatio, smallScreen ? 1.5 : 2));

  const scene = new THREE.Scene();
  const camera = new THREE.PerspectiveCamera(42, 1, 0.1, 100);
  const CAM_HOME = new THREE.Vector3(0, 1.7, 8.4);
  const CAM_LOOK_HOME = new THREE.Vector3(0, 0.1, 0);
  // Portrait phones see a much narrower horizontal angle than the 42deg
  // vertical fov suggests; pull the camera back as the aspect narrows so
  // the whole ring (home) and the whole selected emblem (focus) fit.
  function frameScale() {
    return camera.aspect >= 1 ? 1 : Math.min(2.3, 1.3 / camera.aspect);
  }
  function homePos() {
    const f = frameScale();
    // Scale distance fully, height only partly, so the ring stays
    // centred in the frame instead of sinking as the camera pulls back.
    return new THREE.Vector3(CAM_HOME.x, CAM_HOME.y * (1 + (f - 1) * 0.45), CAM_HOME.z * f);
  }
  camera.position.copy(CAM_HOME);

  scene.add(new THREE.AmbientLight(0xffffff, 0.75));
  const key = new THREE.DirectionalLight(0xffffff, 1.6);
  key.position.set(3, 5, 4);
  scene.add(key);
  const rim = new THREE.PointLight(0x5b8cff, 30, 30);
  rim.position.set(-4, 2, -3);
  scene.add(rim);

  const std = (color, opts = {}) =>
    new THREE.MeshStandardMaterial({ color, roughness: 0.55, metalness: 0.25, ...opts });

  // A brass compass ring under the nodes, echoing the hero scene.
  const ringPts = [];
  for (let i = 0; i <= 96; i++) {
    const a = (i / 96) * Math.PI * 2;
    ringPts.push(new THREE.Vector3(Math.cos(a) * 3.4, -1.15, Math.sin(a) * 3.4));
  }
  const ring = new THREE.Line(
    new THREE.BufferGeometry().setFromPoints(ringPts),
    new THREE.LineBasicMaterial({ color: BRASS, transparent: true, opacity: 0.4 }),
  );
  scene.add(ring);

  // ---- Node builders: one small emblem per component ----------------
  function buildNotes() {
    const g = new THREE.Group();
    for (let i = 0; i < 3; i++) {
      const card = new THREE.Mesh(new THREE.BoxGeometry(1.15, 0.06, 0.8), std(PAPER));
      card.position.y = -0.14 + i * 0.15;
      card.rotation.y = (i - 1) * 0.22;
      g.add(card);
    }
    const band = new THREE.Mesh(new THREE.BoxGeometry(1.2, 0.05, 0.2), std(BRASS));
    band.position.set(0, 0.24, 0);
    g.add(band);
    return g;
  }

  function buildResearch() {
    // A lattice — the structure under the post-quantum key exchanges the
    // research benchmarks — as a tilted 3x3 grid of brass nodes on
    // Cherenkov struts, with one violet node raised off the plane: the
    // next point to explore.
    const g = new THREE.Group();
    const N = 3;
    const STEP = 0.42;
    const nodeGeo = new THREE.SphereGeometry(0.075, 12, 12);
    const pts = [];
    for (let i = 0; i < N; i++) {
      for (let j = 0; j < N; j++) {
        pts.push(new THREE.Vector3((i - 1) * STEP, 0, (j - 1) * STEP));
      }
    }
    pts.forEach((p) => {
      const n = new THREE.Mesh(nodeGeo, std(BRASS));
      n.position.copy(p);
      g.add(n);
    });
    const at = (i, j) => pts[i * N + j];
    const strutPts = [];
    for (let i = 0; i < N; i++) {
      for (let j = 0; j < N; j++) {
        if (i + 1 < N) strutPts.push(at(i, j), at(i + 1, j));
        if (j + 1 < N) strutPts.push(at(i, j), at(i, j + 1));
        if (i + 1 < N && j + 1 < N) strutPts.push(at(i, j), at(i + 1, j + 1));
      }
    }
    g.add(new THREE.LineSegments(
      new THREE.BufferGeometry().setFromPoints(strutPts),
      new THREE.LineBasicMaterial({ color: CHERENKOV, transparent: true, opacity: 0.85 }),
    ));
    const raised = new THREE.Mesh(
      new THREE.SphereGeometry(0.1, 12, 12),
      std(VIOLET, { emissive: VIOLET, emissiveIntensity: 0.45 }),
    );
    raised.position.set(STEP, 0.42, -STEP);
    g.add(raised);
    g.add(new THREE.Line(
      new THREE.BufferGeometry().setFromPoints([at(2, 0).clone(), raised.position.clone()]),
      new THREE.LineBasicMaterial({ color: VIOLET, transparent: true, opacity: 0.7 }),
    ));
    g.rotation.x = -0.5;
    g.rotation.y = 0.6;
    return g;
  }

  function buildTrainer() {
    // The twelve TIA-598 colours, in order, as a ring.
    const COLORS = [
      0x0057b8, 0xff6a13, 0x009639, 0x6f2c1f, 0x6c7a89, 0xf2f2f2,
      0xd22630, 0x1a1a1a, 0xffd100, 0x5f259f, 0xe58aa5, 0x00b2a9,
    ];
    const g = new THREE.Group();
    COLORS.forEach((c, i) => {
      const a = (i / COLORS.length) * Math.PI * 2;
      const seg = new THREE.Mesh(new THREE.BoxGeometry(0.16, 0.5, 0.16), std(c));
      seg.position.set(Math.cos(a) * 0.55, 0, Math.sin(a) * 0.55);
      seg.lookAt(0, 0, 0);
      g.add(seg);
    });
    return g;
  }

  function buildLightShow() {
    const g = new THREE.Group();
    const core = new THREE.Mesh(
      new THREE.IcosahedronGeometry(0.34, 1),
      std(CHERENKOV, { emissive: CHERENKOV, emissiveIntensity: 0.9 }),
    );
    g.add(core);
    for (let i = 0; i < 6; i++) {
      const a = (i / 6) * Math.PI * 2;
      const spark = new THREE.Mesh(new THREE.SphereGeometry(0.07, 10, 10), std(BRASS, { emissive: BRASS, emissiveIntensity: 0.5 }));
      spark.position.set(Math.cos(a) * 0.72, Math.sin(a * 2) * 0.18, Math.sin(a) * 0.72);
      g.add(spark);
    }
    return g;
  }

  function buildTimeline() {
    const g = new THREE.Group();
    const pts = [];
    for (let i = 0; i < 5; i++) {
      const x = -0.9 + i * 0.45;
      const y = Math.sin(i * 0.9) * 0.16;
      pts.push(new THREE.Vector3(x, y, 0));
      const bead = new THREE.Mesh(
        new THREE.SphereGeometry(0.11 + i * 0.012, 14, 14),
        std(i % 2 ? VIOLET : BRASS),
      );
      bead.position.set(x, y, 0);
      g.add(bead);
    }
    const line = new THREE.Line(
      new THREE.BufferGeometry().setFromPoints(pts),
      new THREE.LineBasicMaterial({ color: CHERENKOV, transparent: true, opacity: 0.8 }),
    );
    g.add(line);
    return g;
  }

  function buildGlossary() {
    const g = new THREE.Group();
    const cover = std(0x24304d, { roughness: 0.4, metalness: 0.35 });
    const pageL = new THREE.Mesh(new THREE.BoxGeometry(0.62, 0.05, 0.85), std(PAPER));
    pageL.position.set(-0.3, 0, 0);
    pageL.rotation.z = 0.16;
    const pageR = new THREE.Mesh(new THREE.BoxGeometry(0.62, 0.05, 0.85), std(PAPER));
    pageR.position.set(0.3, 0, 0);
    pageR.rotation.z = -0.16;
    const spine = new THREE.Mesh(new THREE.BoxGeometry(0.08, 0.09, 0.88), cover);
    spine.position.y = -0.03;
    g.add(pageL, pageR, spine);
    return g;
  }

  const BUILDERS = {
    notes: buildNotes,
    research: buildResearch,
    trainer: buildTrainer,
    "light-show": buildLightShow,
    timeline: buildTimeline,
    glossary: buildGlossary,
  };
  const ORDER = ["notes", "research", "trainer", "light-show", "timeline", "glossary"];

  const world = new THREE.Group();
  scene.add(world);
  const nodes = new Map();
  ORDER.forEach((name, i) => {
    const a = (i / ORDER.length) * Math.PI * 2 - Math.PI / 2;
    const holder = new THREE.Group();
    holder.position.set(Math.cos(a) * 3.0, Math.sin(i * 1.7) * 0.35, Math.sin(a) * 3.0);
    const emblem = BUILDERS[name]();
    emblem.traverse((o) => { o.userData.nodeKey = name; });
    holder.add(emblem);
    world.add(holder);
    nodes.set(name, { holder, emblem, baseScale: 1 });
  });

  // ---- DOM wiring ----------------------------------------------------
  const sections = new Map();
  atlas.querySelectorAll("section[data-fn3d-node]").forEach((s) => {
    sections.set(s.dataset.fn3dNode, s);
  });
  const chips = new Map();
  stage.querySelectorAll("[data-fn3d-select]").forEach((chip) => {
    chips.set(chip.dataset.fn3dSelect, chip);
    chip.addEventListener("click", () => select(chip.dataset.fn3dSelect, { scroll: true }));
  });
  const status = stage.querySelector(".fn3d-status");
  const collapseBtn = stage.querySelector("[data-fn3d-collapse]");
  collapseBtn?.addEventListener("click", () => collapseAll({ scroll: true }));

  let selected = null;
  let camAnim = null;

  function setStatus(text) {
    if (status) status.textContent = text;
  }

  function animateCam(toPos, toLook, dur = 0.9) {
    if (reduced) {
      camera.position.copy(toPos);
      camera.lookAt(toLook);
      camAnim = null;
      renderOnce();
      return;
    }
    camAnim = {
      t: 0,
      dur,
      fromPos: camera.position.clone(),
      toPos: toPos.clone(),
      fromLook: currentLook.clone(),
      toLook: toLook.clone(),
    };
    requestFrame();
  }
  const currentLook = CAM_LOOK_HOME.clone();

  function focusFor(name) {
    const n = nodes.get(name);
    const p = new THREE.Vector3();
    n.holder.getWorldPosition(p);
    const dir = p.clone().sub(new THREE.Vector3(0, p.y, 0)).normalize();
    if (dir.lengthSq() < 0.01) dir.set(0, 0, 1);
    const pos = p.clone().add(dir.multiplyScalar(3.1 * frameScale() * 1.15)).add(new THREE.Vector3(0, 0.7, 0));
    return { pos, look: p };
  }

  function select(name, { scroll = false, term = null } = {}) {
    if (!sections.has(name)) return;
    if (selected === name) {
      collapseAll({ scroll });
      return;
    }
    selected = name;
    sections.forEach((s, k) => s.classList.toggle("fn-open", k === name));
    chips.forEach((c, k) => {
      c.classList.toggle("fn3d-chip-on", k === name);
      c.setAttribute("aria-pressed", String(k === name));
    });
    nodes.forEach((n, k) => {
      n.targetScale = k === name ? 1.45 : 0.85;
    });
    const { pos, look } = focusFor(name);
    animateCam(pos, look);
    const label = chips.get(name)?.querySelector(".fn3d-chip-name")?.textContent ?? name;
    setStatus(`${label} — expanded below.`);
    history.replaceState(null, "", `#${sections.get(name).id}`);
    if (name === "glossary" && term) openTerm(term, true);
    if (scroll) {
      stage.scrollIntoView({ behavior: reduced ? "auto" : "smooth", block: "start" });
    }
    requestFrame();
  }

  function collapseAll({ scroll = false } = {}) {
    selected = null;
    sections.forEach((s) => s.classList.remove("fn-open"));
    chips.forEach((c) => {
      c.classList.remove("fn3d-chip-on");
      c.setAttribute("aria-pressed", "false");
    });
    nodes.forEach((n) => { n.targetScale = 1; });
    animateCam(homePos(), CAM_LOOK_HOME);
    setStatus("All components collapsed. Choose one to expand it.");
    if (scroll) stage.scrollIntoView({ behavior: reduced ? "auto" : "smooth", block: "start" });
    requestFrame();
  }

  // ---- Glossary depth: terms start folded; a term opens on demand ---
  const glossSection = sections.get("glossary");
  function openTerm(slug, scrollTo = false) {
    const el = document.getElementById(slug);
    if (!el || !glossSection?.contains(el)) return;
    const term = el.closest(".fn-term") ?? el;
    term.classList.add("fn-term-open");
    if (scrollTo) term.scrollIntoView({ behavior: reduced ? "auto" : "smooth", block: "start" });
  }
  if (glossSection) {
    glossSection.classList.add("fn3d-compact");
    glossSection.addEventListener("click", (ev) => {
      const term = ev.target.closest(".fn-term");
      if (term && ev.target.closest("a.fn-term-name, .fn-term-name")) {
        term.classList.toggle("fn-term-open");
      }
    });
    const q = glossSection.querySelector("#fn-gloss-q");
    q?.addEventListener("input", () => {
      glossSection.classList.toggle("fn-terms-full", q.value.trim().length > 0);
    });
  }

  // ---- Hash routing: existing anchors keep working ------------------
  function routeHash(allowScroll) {
    const hash = location.hash.replace(/^#/, "");
    if (!hash) return;
    for (const [name, s] of sections) {
      if (s.id === hash) {
        select(name);
        if (allowScroll) s.scrollIntoView();
        return;
      }
    }
    const el = document.getElementById(hash);
    if (el && glossSection?.contains(el)) {
      select("glossary", { term: hash });
    }
  }
  window.addEventListener("hashchange", () => routeHash(false));

  // ---- Pointer: tap selects, drag orbits ----------------------------
  const ray = new THREE.Raycaster();
  const ptr = new THREE.Vector2();
  let drag = null;
  canvas.addEventListener("pointerdown", (ev) => {
    drag = { x: ev.clientX, y: ev.clientY, t: performance.now(), yaw: world.rotation.y, pitch: world.rotation.x, moved: false };
    canvas.setPointerCapture(ev.pointerId);
  });
  canvas.addEventListener("pointermove", (ev) => {
    if (!drag) return;
    const dx = ev.clientX - drag.x;
    const dy = ev.clientY - drag.y;
    if (Math.abs(dx) + Math.abs(dy) > 6) drag.moved = true;
    if (drag.moved && !reduced) {
      world.rotation.y = drag.yaw + dx * 0.005;
      world.rotation.x = THREE.MathUtils.clamp(drag.pitch + dy * 0.003, -0.35, 0.35);
      requestFrame();
    }
  });
  canvas.addEventListener("pointerup", (ev) => {
    const wasDrag = drag?.moved;
    drag = null;
    if (wasDrag) return;
    const rect = canvas.getBoundingClientRect();
    ptr.x = ((ev.clientX - rect.left) / rect.width) * 2 - 1;
    ptr.y = -((ev.clientY - rect.top) / rect.height) * 2 + 1;
    ray.setFromCamera(ptr, camera);
    const hits = ray.intersectObjects(world.children, true);
    const key = hits[0]?.object?.userData?.nodeKey;
    if (key) select(key, { scroll: true });
  });

  document.addEventListener("keydown", (ev) => {
    if (ev.key === "Escape" && selected) collapseAll();
  });

  // ---- Render loop: only while something moves ----------------------
  let raf = 0;
  let idleAngle = 0;
  let lastInteraction = performance.now();
  let stageVisible = true;
  function requestFrame() {
    lastInteraction = performance.now();
    if (!raf) raf = requestAnimationFrame(tick);
  }
  function renderOnce() {
    renderer.render(scene, camera);
    positionChips();
  }
  function tick(now) {
    raf = 0;
    let busy = false;
    if (camAnim) {
      camAnim.t += 1 / 60 / camAnim.dur;
      const t = Math.min(camAnim.t, 1);
      const e = 1 - Math.pow(1 - t, 3);
      camera.position.lerpVectors(camAnim.fromPos, camAnim.toPos, e);
      currentLook.lerpVectors(camAnim.fromLook, camAnim.toLook, e);
      camera.lookAt(currentLook);
      if (t < 1) busy = true;
      else camAnim = null;
    } else {
      camera.lookAt(currentLook);
    }
    nodes.forEach((n) => {
      const target = n.targetScale ?? 1;
      const cur = n.holder.scale.x;
      if (Math.abs(cur - target) > 0.005) {
        const s = cur + (target - cur) * 0.16;
        n.holder.scale.setScalar(s);
        busy = true;
      }
      if (!reduced) {
        n.emblem.rotation.y += 0.0035;
        busy = busy || !selected;
      }
    });
    if (!reduced && !selected && stageVisible && now - lastInteraction > 2500) {
      idleAngle += 0.0016;
      world.rotation.y = idleAngle;
      busy = true;
    }
    renderer.render(scene, camera);
    positionChips();
    if (busy && stageVisible) raf = requestAnimationFrame(tick);
  }

  const chipPos = new THREE.Vector3();
  function positionChips() {
    const rect = stage.getBoundingClientRect();
    nodes.forEach((n, name) => {
      const chip = chips.get(name);
      if (!chip) return;
      n.holder.getWorldPosition(chipPos);
      chipPos.y += 0.85;
      chipPos.project(camera);
      const behind = chipPos.z > 1;
      const x = (chipPos.x * 0.5 + 0.5) * rect.width;
      const y = (-chipPos.y * 0.5 + 0.5) * rect.height;
      chip.style.transform = `translate(-50%, -100%) translate(${x.toFixed(1)}px, ${y.toFixed(1)}px)`;
      chip.style.opacity = behind ? "0" : "1";
      chip.style.pointerEvents = behind ? "none" : "auto";
    });
  }

  function resize() {
    const w = stage.clientWidth;
    const h = stage.clientHeight;
    if (!w || !h) return;
    renderer.setSize(w, h, false);
    camera.aspect = w / h;
    camera.updateProjectionMatrix();
    if (!camAnim) {
      if (selected) {
        const f = focusFor(selected);
        animateCam(f.pos, f.look, 0.01);
      } else {
        animateCam(homePos(), CAM_LOOK_HOME, 0.01);
      }
    }
    renderOnce();
  }
  new ResizeObserver(resize).observe(stage);
  new IntersectionObserver((entries) => {
    stageVisible = entries[0]?.isIntersecting ?? true;
    if (stageVisible) requestFrame();
  }).observe(stage);
  document.addEventListener("visibilitychange", () => {
    if (!document.hidden) requestFrame();
  });

  // ---- Go live --------------------------------------------------------
  stage.hidden = false;
  atlas.classList.add("fn3d-on");
  resize();
  routeHash(true);
  if (!selected) setStatus("All components collapsed. Choose one to expand it.");
  requestFrame();
}
