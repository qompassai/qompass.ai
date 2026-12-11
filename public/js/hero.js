// deno-lint-ignore-file
// Browser module (Three.js hero scene). Deno lint rules target the Deno runtime and do not apply here.
// Qompass hero: the fleet factory. A production line of MCP servers —
// real members of the fleet — works a glowing artefact down the line:
// phlow routes the job, each station adds its layer, agent-to-agent
// (A2A) pulses confer above the line, two stations open their MCP App
// surfaces, and at the end of the line the artefact is sealed with a
// hybrid post-quantum signature (Ed25519 + ML-DSA-65) and shipped with
// its receipt. One 26-second lap, seamless: every motion is a pure
// function of the lap clock. Reduced motion: one settled frame of the
// line at work, drawn once; nothing moves.
// Three.js is vendored locally (no CDN): /js/vendor/three.module.min.js
import * as THREE from "/js/vendor/three.module.min.js";

const canvas = document.getElementById("qompass-hero");
if (canvas) {
  const BRASS = new THREE.Color(0xc9a227);
  const CHERENKOV = new THREE.Color(0x5b8cff);
  const VIOLET = new THREE.Color(0x7c5cff);
  const OFFWHITE = new THREE.Color(0xf2f0e9);

  // The stations are real fleet members (the published registry set).
  const STATIONS = ["phlow", "fathom", "gunsmith", "bloch", "spina", "seahawk", "meister"];
  const LOOP = 26; // seconds per lap
  const LINE_T0 = 1.0; // the line starts after intake
  const SLOT = 1.9; // per-station slot: travel 0.55 + work 1.35
  const WORK = 1.35;
  const LINE_Z = 0.62; // conveyor line, front half of the floor
  const RIDE_Y = 1.0; // workpiece centre height on the line (clears the caps)
  const GATE = new THREE.Vector3(2.62, 1.0, LINE_Z);

  const stationX = (i) => -2.3 + i * 0.72;

  // Seeded scatter (dust, sparkles): constants after init, so the lap
  // is a pure function of its clock.
  let seed = 0x9e3779b9;
  const rnd = () => {
    seed |= 0; seed = (seed + 0x6d2b79f5) | 0;
    let t = Math.imul(seed ^ (seed >>> 15), 1 | seed);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };

  const renderer = new THREE.WebGLRenderer({ canvas, alpha: true, antialias: true });
  renderer.setPixelRatio(Math.min(window.devicePixelRatio, 2));
  const scene = new THREE.Scene();
  const camera = new THREE.PerspectiveCamera(42, 2, 0.1, 100);
  camera.position.set(0, 3.2, 6.6);
  camera.lookAt(0, 0.05, 0);
  scene.add(new THREE.AmbientLight(0x8899bb, 0.55));
  const key = new THREE.DirectionalLight(0xfff2d8, 1.6);
  key.position.set(3.5, 6, 4.5);
  scene.add(key);
  const rim = new THREE.PointLight(0x5b8cff, 12, 20);
  rim.position.set(-4, 2.2, -2.5);
  scene.add(rim);

  const factory = new THREE.Group();
  scene.add(factory);

  const std = (color, rough, metal, extra = {}) =>
    new THREE.MeshStandardMaterial({ color, roughness: rough, metalness: metal, ...extra });

  // ---- Canvas-texture helpers -------------------------------------------
  function makeTex(w, h, draw) {
    const c = document.createElement("canvas");
    c.width = w; c.height = h;
    draw(c.getContext("2d"), w, h);
    const tex = new THREE.CanvasTexture(c);
    tex.anisotropy = 4;
    return { c, tex };
  }
  const MONO = "ui-monospace, Menlo, Consolas, monospace";

  // A soft round sprite so points read as light, not squares.
  const dotTex = makeTex(32, 32, (g) => {
    const glow = g.createRadialGradient(16, 16, 0, 16, 16, 16);
    glow.addColorStop(0, "rgba(255,255,255,1)");
    glow.addColorStop(0.45, "rgba(255,255,255,0.55)");
    glow.addColorStop(1, "rgba(255,255,255,0)");
    g.fillStyle = glow;
    g.fillRect(0, 0, 32, 32);
  }).tex;

  // ---- The plinth: layered slab, glass factory floor, brass rim ---------
  const plinth = new THREE.Group();
  factory.add(plinth);
  const base = new THREE.Mesh(new THREE.BoxGeometry(5.9, 0.42, 3.3), std(0x14161d, 0.38, 0.65));
  base.position.y = 0.0;
  plinth.add(base);
  const mid = new THREE.Mesh(new THREE.BoxGeometry(5.7, 0.14, 3.1), std(0x1d212c, 0.3, 0.7));
  mid.position.y = 0.28;
  plinth.add(mid);

  // Floor plate with circuit traces drawn once (brass/cherenkov on glass).
  const floorTex = makeTex(1024, 544, (g, w, h) => {
    g.fillStyle = "#0a0c13";
    g.fillRect(0, 0, w, h);
    g.strokeStyle = "rgba(201,162,39,0.30)";
    g.lineWidth = 2;
    for (let i = 0; i < 26; i++) {
      const x = rnd() * w, y = rnd() * h, len = 60 + rnd() * 200;
      g.beginPath();
      g.moveTo(x, y);
      g.lineTo(x + len, y);
      g.lineTo(x + len, y + (rnd() - 0.5) * 90);
      g.stroke();
      g.fillStyle = "rgba(91,140,255,0.35)";
      g.fillRect(x + len - 3, y + (rnd() - 0.5) * 90 - 3, 6, 6);
    }
    g.strokeStyle = "rgba(91,140,255,0.20)";
    for (let i = 0; i < 12; i++) {
      const x = rnd() * w, y = rnd() * h;
      g.strokeRect(x, y, 26 + rnd() * 40, 18 + rnd() * 26);
    }
  }).tex;
  const floor = new THREE.Mesh(
    new THREE.BoxGeometry(5.6, 0.1, 3.0),
    std(0xffffff, 0.32, 0.45, { map: floorTex, emissive: 0x555555, emissiveMap: floorTex }),
  );
  floor.position.y = 0.4;
  plinth.add(floor);
  // Brass rim light around the floor edge.
  const rimMat = new THREE.MeshBasicMaterial({ color: BRASS });
  for (const [w, d, x, z] of [[5.64, 0.045, 0, 1.51], [5.64, 0.045, 0, -1.51], [0.045, 3.0, 2.81, 0], [0.045, 3.0, -2.81, 0]]) {
    const strip = new THREE.Mesh(new THREE.BoxGeometry(w, 0.03, d), rimMat);
    strip.position.set(x, 0.44, z);
    plinth.add(strip);
  }

  // ---- The ticker: a dot-matrix band on the plinth's front face ---------
  const TICKER_TEXT =
    "46 MCP SERVERS ON THE FLOOR — AGENT CARDS VERIFIED — A2A IN FLIGHT — " +
    "EVERY ARTEFACT HYBRID-SIGNED: ED25519 + ML-DSA-65 — REGISTRY PUBLISHED — ";
  const ticker = makeTex(2048, 128, () => {});
  const tickerPlane = new THREE.Mesh(
    new THREE.PlaneGeometry(5.5, 0.34),
    new THREE.MeshBasicMaterial({ map: ticker.tex, transparent: true }),
  );
  tickerPlane.position.set(0, 0.0, 1.66);
  plinth.add(tickerPlane);
  function drawTicker(scroll) {
    const g = ticker.c.getContext("2d");
    g.fillStyle = "#070503";
    g.fillRect(0, 0, 2048, 128);
    g.font = `700 48px ${MONO}`;
    g.textBaseline = "middle";
    const unit = g.measureText(TICKER_TEXT).width;
    g.fillStyle = "#e8b64c";
    for (let x = -scroll % unit - unit; x < 2048; x += unit) g.fillText(TICKER_TEXT, x, 68);
    // LED matrix segmentation: a punched dot grid over the glyphs.
    g.fillStyle = "rgba(7,5,3,0.55)";
    for (let y = 4; y < 128; y += 8) for (let x = 4; x < 2048; x += 8) g.fillRect(x, y, 2.4, 2.4);
    ticker.tex.needsUpdate = true;
  }
  drawTicker(0);

  // ---- The process tag (the reference's floating process label) ---------
  const TAG_TEXTS = [
    "Routing the job · phlow",
    "The fleet at work",
    "Agents conferring · A2A",
    "Sealing · Ed25519 + ML-DSA-65",
    "Shipped · receipt verified",
  ];
  const tagTex = makeTex(1024, 150, () => {});
  function drawTag(text) {
    const g = tagTex.c.getContext("2d");
    g.clearRect(0, 0, 1024, 150);
    g.fillStyle = "rgba(5,7,12,0.92)";
    g.beginPath();
    g.roundRect(6, 6, 1012, 138, 26);
    g.fill();
    g.strokeStyle = "rgba(201,162,39,0.85)";
    g.lineWidth = 3;
    g.stroke();
    g.font = `600 54px ${MONO}`;
    g.fillStyle = "#f2f0e9";
    g.textBaseline = "middle";
    g.fillText(text, 44, 78);
    tagTex.tex.needsUpdate = true;
  }
  drawTag(TAG_TEXTS[0]);
  const tag = new THREE.Mesh(
    new THREE.PlaneGeometry(2.3, 0.3),
    new THREE.MeshBasicMaterial({ map: tagTex.tex, transparent: true }),
  );
  tag.position.set(-0.95, 1.68, -0.95);
  tag.rotation.x = -0.35;
  factory.add(tag);
  const tagDots = [];
  for (let i = 0; i < 3; i++) {
    const dot = new THREE.Mesh(
      new THREE.SphereGeometry(0.032, 10, 10),
      new THREE.MeshBasicMaterial({ color: BRASS }),
    );
    dot.position.set(-0.1 + i * 0.11, 1.68, -0.93);
    factory.add(dot);
    tagDots.push(dot);
  }

  // ---- Stations ----------------------------------------------------------
  const stations = [];
  const conveyor = new THREE.Mesh(
    new THREE.BoxGeometry(5.3, 0.02, 0.3),
    new THREE.MeshBasicMaterial({ color: CHERENKOV, transparent: true, opacity: 0.30 }),
  );
  conveyor.position.set(-0.14, 0.46, LINE_Z);
  factory.add(conveyor);

  function nameplate(name) {
    return makeTex(256, 76, (g, w, h) => {
      g.clearRect(0, 0, w, h);
      g.fillStyle = "#c9a227";
      g.beginPath();
      g.arc(20, h / 2, 8, 0, Math.PI * 2);
      g.fill();
      g.font = `700 40px ${MONO}`;
      g.fillStyle = "#f2f0e9";
      g.textBaseline = "middle";
      g.fillText(name, 42, h / 2 + 2);
    }).tex;
  }

  for (let i = 0; i < STATIONS.length; i++) {
    const grp = new THREE.Group();
    grp.position.set(stationX(i), 0.45, LINE_Z);
    const body = new THREE.Mesh(new THREE.BoxGeometry(0.5, 0.3, 0.5), std(0x181c26, 0.35, 0.6));
    body.position.y = 0.15;
    grp.add(body);
    const capMat = new THREE.MeshStandardMaterial({
      color: 0x11131c, roughness: 0.4, metalness: 0.3,
      emissive: VIOLET, emissiveIntensity: 0.35,
    });
    const cap = new THREE.Mesh(new THREE.BoxGeometry(0.4, 0.07, 0.4), capMat);
    cap.position.y = 0.33;
    grp.add(cap);
    const plate = new THREE.Mesh(
      new THREE.PlaneGeometry(0.6, 0.18),
      new THREE.MeshBasicMaterial({ map: nameplate(STATIONS[i]), transparent: true }),
    );
    plate.position.set(0, 0.2, 0.26);
    plate.rotation.x = -0.3;
    grp.add(plate);
    // The work beam: a shaft of light from the cap while the station works.
    const beamMat = new THREE.MeshBasicMaterial({
      color: CHERENKOV, transparent: true, opacity: 0,
      blending: THREE.AdditiveBlending, depthWrite: false,
    });
    const beam = new THREE.Mesh(new THREE.CylinderGeometry(0.02, 0.05, 0.4, 8, 1, true), beamMat);
    beam.position.y = 0.48;
    grp.add(beam);
    factory.add(grp);
    stations.push({ grp, capMat, beamMat });
  }

  // ---- MCP App surfaces ---------------------------------------------------
  function appPanel(title, rows) {
    return makeTex(512, 340, (g, w, h) => {
      g.fillStyle = "rgba(7,10,18,0.96)";
      g.beginPath();
      g.roundRect(4, 4, w - 8, h - 8, 18);
      g.fill();
      g.strokeStyle = "rgba(91,140,255,0.7)";
      g.lineWidth = 3;
      g.stroke();
      for (let i = 0; i < 3; i++) {
        g.fillStyle = ["#c9a227", "#5b8cff", "#7c5cff"][i];
        g.beginPath();
        g.arc(36 + i * 30, 34, 8, 0, Math.PI * 2);
        g.fill();
      }
      g.font = `600 27px ${MONO}`;
      g.fillStyle = "#f2f0e9";
      g.fillText(title, 130, 43);
      const cols = [BRASS, CHERENKOV, VIOLET];
      rows.forEach((r, j) => {
        const y = 92 + j * 46;
        g.fillStyle = "rgba(242,240,233,0.75)";
        g.font = `24px ${MONO}`;
        g.fillText(r[0], 28, y + 8);
        g.fillStyle = "rgba(255,255,255,0.14)";
        g.fillRect(190, y - 9, 290, 17);
        g.fillStyle = `#${cols[j % 3].getHexString()}`;
        g.fillRect(190, y - 9, 290 * r[1], 17);
      });
    }).tex;
  }
  const panels = [];
  for (const [idx, title] of [[2, "gunsmith · census"], [5, "seahawk · routes"]]) {
    const tex = appPanel(title, idx === 2
      ? [["members", 0.92], ["cards ok", 0.86], ["drift", 0.12], ["skills", 0.64]]
      : [["routes", 0.78], ["healthy", 0.95], ["queued", 0.3], ["signed", 0.88]]);
    const mat = new THREE.MeshBasicMaterial({ map: tex, transparent: true, opacity: 0, side: THREE.DoubleSide });
    const panel = new THREE.Mesh(new THREE.PlaneGeometry(1.0, 0.66), mat);
    panel.position.set(stationX(idx), 0.62, LINE_Z - 0.52);
    factory.add(panel);
    panels.push({ idx, panel, mat });
  }

  // ---- A2A arcs + pulses ---------------------------------------------------
  const arcPairs = [];
  for (let i = 0; i < STATIONS.length - 1; i++) arcPairs.push([i, i + 1, 0.5]);
  arcPairs.push([0, 6, 1.15], [2, 5, 0.85]);
  const arcs = arcPairs.map(([a, b, peak]) => {
    const p0 = new THREE.Vector3(stationX(a), 1.12, LINE_Z);
    const p2 = new THREE.Vector3(stationX(b), 1.12, LINE_Z);
    const p1 = p0.clone().add(p2).multiplyScalar(0.5); p1.y += peak;
    const curve = new THREE.QuadraticBezierCurve3(p0, p1, p2);
    const geo = new THREE.BufferGeometry().setFromPoints(curve.getPoints(40));
    const line = new THREE.Line(geo, new THREE.LineBasicMaterial({
      color: BRASS, transparent: true, opacity: 0.28,
      blending: THREE.AdditiveBlending, depthWrite: false,
    }));
    factory.add(line);
    return { curve, a, b, line };
  });
  const PULSES = 56;
  const pulsePos = new Float32Array(PULSES * 3);
  const pulseCol = new Float32Array(PULSES * 3);
  const pulseSeed = [];
  for (let p = 0; p < PULSES; p++) {
    pulseSeed.push({ arc: Math.floor(rnd() * arcs.length), off: rnd(), speed: 0.05 + rnd() * 0.08 });
  }
  const pulseGeo = new THREE.BufferGeometry();
  pulseGeo.setAttribute("position", new THREE.BufferAttribute(pulsePos, 3));
  pulseGeo.setAttribute("color", new THREE.BufferAttribute(pulseCol, 3));
  const pulses = new THREE.Points(pulseGeo, new THREE.PointsMaterial({
    size: 0.085, map: dotTex, vertexColors: true, transparent: true,
    depthWrite: false, blending: THREE.AdditiveBlending,
  }));
  factory.add(pulses);

  // ---- Sparkles: a per-station burst pool, periodic in the lap ----------
  const SPARKS = 30 * STATIONS.length;
  const sparkPos = new Float32Array(SPARKS * 3);
  const sparkCol = new Float32Array(SPARKS * 3);
  const sparkSeed = [];
  for (let s = 0; s < SPARKS; s++) {
    sparkSeed.push({ st: Math.floor(s / 30), a: rnd() * Math.PI * 2, r: 0.1 + rnd() * 0.3, h: 0.3 + rnd() * 0.75, ph: rnd() });
  }
  const sparkGeo = new THREE.BufferGeometry();
  sparkGeo.setAttribute("position", new THREE.BufferAttribute(sparkPos, 3));
  sparkGeo.setAttribute("color", new THREE.BufferAttribute(sparkCol, 3));
  const sparks = new THREE.Points(sparkGeo, new THREE.PointsMaterial({
    size: 0.07, map: dotTex, vertexColors: true, transparent: true,
    depthWrite: false, blending: THREE.AdditiveBlending,
  }));
  factory.add(sparks);

  // ---- Ambient dust -------------------------------------------------------
  const DUST = 380;
  const dustPos = new Float32Array(DUST * 3);
  for (let p = 0; p < DUST; p++) {
    const u = rnd() * 2 - 1, a = rnd() * Math.PI * 2, r = 3.2 + rnd() * 2.4;
    const s = Math.sqrt(1 - u * u);
    dustPos[p * 3] = r * s * Math.cos(a);
    dustPos[p * 3 + 1] = r * u * 0.6 + 0.6;
    dustPos[p * 3 + 2] = r * s * Math.sin(a);
  }
  const dustGeo = new THREE.BufferGeometry();
  dustGeo.setAttribute("position", new THREE.BufferAttribute(dustPos, 3));
  const dust = new THREE.Points(dustGeo, new THREE.PointsMaterial({
    size: 0.045, map: dotTex, color: 0x8fa3cc, transparent: true, opacity: 0.5,
    depthWrite: false, blending: THREE.AdditiveBlending,
  }));
  factory.add(dust);

  // ---- The workpiece ------------------------------------------------------
  function makeWorkpiece() {
    const grp = new THREE.Group();
    const mat = new THREE.MeshStandardMaterial({
      color: 0x232838, roughness: 0.3, metalness: 0.5,
      emissive: VIOLET, emissiveIntensity: 0.55, transparent: true,
    });
    const cube = new THREE.Mesh(new THREE.BoxGeometry(0.3, 0.3, 0.3), mat);
    grp.add(cube);
    const coreMat = new THREE.MeshStandardMaterial({
      color: 0x10131c, roughness: 0.25, metalness: 0.4,
      emissive: CHERENKOV, emissiveIntensity: 1.4, transparent: true,
    });
    const core = new THREE.Mesh(new THREE.OctahedronGeometry(0.13), coreMat);
    grp.add(core);
    const frame = new THREE.LineSegments(
      new THREE.EdgesGeometry(new THREE.BoxGeometry(0.37, 0.37, 0.37)),
      new THREE.LineBasicMaterial({ color: BRASS, transparent: true, opacity: 0 }),
    );
    grp.add(frame);
    const receiptMat = new THREE.MeshStandardMaterial({
      color: 0x2a2110, roughness: 0.3, metalness: 0.6,
      emissive: BRASS, emissiveIntensity: 1.2, transparent: true, opacity: 0,
    });
    const receipt = new THREE.Mesh(new THREE.OctahedronGeometry(0.085), receiptMat);
    receipt.position.y = 0.24;
    grp.add(receipt);
    factory.add(grp);
    return { grp, mat, core, coreMat, frame, receipt, receiptMat };
  }
  const cubeA = makeWorkpiece(); // this lap's artefact
  const cubeB = makeWorkpiece(); // next lap's, enters during the settle
  cubeB.grp.visible = false;

  // ---- The sealing gate: a classical ring + a lattice ring ---------------
  const gateGrp = new THREE.Group();
  gateGrp.position.copy(GATE);
  factory.add(gateGrp);
  const ringEd = new THREE.Mesh(
    new THREE.TorusGeometry(0.44, 0.028, 10, 48),
    new THREE.MeshStandardMaterial({ color: 0x2a2110, roughness: 0.3, metalness: 0.7, emissive: BRASS, emissiveIntensity: 0.7 }),
  );
  ringEd.rotation.y = Math.PI / 2;
  gateGrp.add(ringEd);
  const lattice = new THREE.Group();
  const latMat = new THREE.MeshStandardMaterial({
    color: 0x1a1430, roughness: 0.35, metalness: 0.5, emissive: VIOLET, emissiveIntensity: 0.9,
  });
  for (let i = 0; i < 14; i++) {
    const a = (i / 14) * Math.PI * 2;
    const cell = new THREE.Mesh(new THREE.BoxGeometry(0.075, 0.075, 0.075), latMat);
    cell.position.set(0, Math.cos(a) * 0.56, Math.sin(a) * 0.56);
    lattice.add(cell);
  }
  gateGrp.add(lattice);
  const shimmerMat = new THREE.MeshBasicMaterial({
    color: BRASS, transparent: true, opacity: 0,
    blending: THREE.AdditiveBlending, depthWrite: false, side: THREE.FrontSide,
  });
  const shimmer = new THREE.Mesh(new THREE.SphereGeometry(0.4, 24, 16), shimmerMat);
  gateGrp.add(shimmer);
  // Gate pylons flanking the line.
  for (const dz of [-0.66, 0.66]) {
    const pylon = new THREE.Mesh(new THREE.BoxGeometry(0.1, 0.55, 0.1), std(0x181c26, 0.35, 0.6));
    pylon.position.set(GATE.x, 0.72, LINE_Z + dz);
    factory.add(pylon);
  }

  // ---- Motion: everything is a function of the lap clock ------------------
  const easeInOut = (t) => (t < 0.5 ? 4 * t * t * t : 1 - Math.pow(-2 * t + 2, 3) / 2);
  const easeOut = (t) => 1 - Math.pow(1 - t, 3);
  const clamp01 = (v) => Math.max(0, Math.min(1, v));
  const seg = (lt, a, b) => clamp01((lt - a) / (b - a));
  const tmp = new THREE.Color();

  function tagPhase(lt) {
    if (lt < 2.9) return 0;
    if (lt < 9.5) return 1;
    if (lt < 13.75) return 2;
    if (lt < 18.75) return 3;
    return 4;
  }

  // Workpiece state at lap time lt. `next` renders the incoming raw cube.
  function poseWorkpiece(w, lt, next) {
    const g = w.grp;
    if (next) {
      // Visible only in the settle: slides in and waits at station 0.
      const vis = lt >= 21.75;
      g.visible = vis;
      if (!vis) return;
      const e = easeOut(seg(lt, 21.75, 23.5));
      g.position.set(-3.3 + (stationX(0) + 3.3) * e, RIDE_Y, LINE_Z);
      g.rotation.set(0, 0, 0);
      w.mat.emissive.copy(VIOLET);
      w.mat.emissiveIntensity = 0.55;
      w.mat.opacity = 1;
      w.core.visible = false;
      w.frame.material.opacity = 0;
      w.receiptMat.opacity = 0;
      return;
    }
    g.visible = true;
    let x, y = RIDE_Y, rotY = 0, progress = 0;
    if (lt < LINE_T0) {
      const e = easeOut(seg(lt, 0, LINE_T0));
      x = -3.3 + (stationX(0) + 3.3) * e;
    } else if (lt < 13.75) {
      const rel = lt - LINE_T0;
      const i = Math.min(STATIONS.length - 1, Math.floor(rel / SLOT));
      const local = rel - i * SLOT;
      progress = (i + Math.min(local, WORK) / WORK) / STATIONS.length;
      if (local < WORK || i === STATIONS.length - 1) {
        x = stationX(i);
        rotY = Math.sin(lt * 2.2) * 0.06;
        if (local < WORK) y = RIDE_Y + Math.sin((local / WORK) * Math.PI) * 0.05;
      } else {
        const e = easeInOut((local - WORK) / (SLOT - WORK));
        x = stationX(i) + (stationX(i + 1) - stationX(i)) * e;
      }
    } else if (lt < 14.75) {
      const e = easeInOut(seg(lt, 13.75, 14.75));
      x = stationX(6) + (GATE.x - stationX(6)) * e;
      y = RIDE_Y + (GATE.y - RIDE_Y) * e;
      progress = 1;
    } else if (lt < 18.75) {
      x = GATE.x; y = GATE.y;
      rotY = seg(lt, 14.75, 18.75) * Math.PI * 2;
      progress = 1;
    } else if (lt < 21.75) {
      const e = easeInOut(seg(lt, 18.75, 21.75));
      x = GATE.x + 1.15 * e;
      y = GATE.y + 1.25 * e;
      rotY = Math.PI * 2 + e * 1.2;
      progress = 1;
      w.mat.opacity = 1 - seg(lt, 20.75, 21.75);
      w.receiptMat.opacity = w.mat.opacity;
      w.coreMat.opacity = w.mat.opacity;
      g.scale.setScalar(1 - 0.45 * e);
    }
    if (lt < 18.75) {
      w.mat.opacity = 1;
      w.coreMat.opacity = 1;
      g.scale.setScalar(1);
    }
    g.position.set(x, y, LINE_Z);
    g.rotation.set(0, rotY, 0);
    // Colour journey: violet raw -> cherenkov in work -> brass sealed.
    if (lt < 14.75) {
      tmp.copy(VIOLET).lerp(CHERENKOV, clamp01(progress * 1.6));
      w.mat.emissive.copy(tmp);
      w.mat.emissiveIntensity = 0.55 + progress * 0.5;
    } else {
      const seal = seg(lt, 16.25, 17.6);
      tmp.copy(CHERENKOV).lerp(BRASS, seal);
      w.mat.emissive.copy(tmp);
      w.mat.emissiveIntensity = 1.05 + seal * 0.9;
    }
    // Growth: the core appears at station 3, the brass frame at station 5.
    const coreIn = seg(lt, LINE_T0 + 3 * SLOT, LINE_T0 + 3 * SLOT + WORK);
    w.core.visible = coreIn > 0 && lt < 21.75;
    w.core.scale.setScalar(Math.max(0.001, coreIn));
    w.core.rotation.y = lt * 1.4;
    w.frame.material.opacity = 0.9 * seg(lt, LINE_T0 + 5 * SLOT, LINE_T0 + 5 * SLOT + WORK) * (lt < 18.75 ? 1 : w.mat.opacity);
    // The receipt stamps on at the seal moment and rides the artefact out.
    const stamp = seg(lt, 17.25, 17.7);
    w.receiptMat.opacity = stamp * (lt < 18.75 ? 1 : w.mat.opacity);
    w.receipt.position.y = 0.24 + (1 - stamp) * 0.35;
    w.receipt.rotation.y = lt * 2.0;
  }

  let lastTag = -1;
  let lastTickerDraw = 0;
  let baseY = -0.1; // resize() sets the layout offset; pose() adds the sway
  function pose(lt, nowMs) {
    factory.rotation.y = Math.sin((lt / LOOP) * Math.PI * 2) * 0.045;
    factory.position.y = baseY + Math.sin((lt / LOOP) * Math.PI * 4) * 0.02;

    const tp = tagPhase(lt);
    if (tp !== lastTag) { drawTag(TAG_TEXTS[tp]); lastTag = tp; }
    const blink = Math.floor(lt * 2.4) % 3;
    tagDots.forEach((d, i) => d.material.color.copy(i === blink ? OFFWHITE : BRASS));
    if (nowMs - lastTickerDraw > 110) {
      drawTicker(nowMs * 0.055);
      lastTickerDraw = nowMs;
    }

    // Stations: caps, beams, panels.
    for (let i = 0; i < STATIONS.length; i++) {
      const arrive = LINE_T0 + i * SLOT;
      const working = lt >= arrive && lt < arrive + WORK;
      const done = lt >= arrive + WORK && lt < 21.75;
      const st = stations[i];
      if (working) {
        const pulse = 0.75 + Math.sin(lt * 9) * 0.25;
        st.capMat.emissive.copy(CHERENKOV);
        st.capMat.emissiveIntensity = 1.5 * pulse;
        st.beamMat.opacity = 0.35 + 0.3 * Math.sin(lt * 9);
      } else if (done) {
        st.capMat.emissive.copy(BRASS);
        st.capMat.emissiveIntensity = 0.8;
        st.beamMat.opacity = 0;
      } else {
        st.capMat.emissive.copy(VIOLET);
        st.capMat.emissiveIntensity = 0.35;
        st.beamMat.opacity = 0;
      }
    }
    for (const p of panels) {
      const arrive = LINE_T0 + p.idx * SLOT;
      const up = seg(lt, arrive, arrive + 0.5) * (1 - seg(lt, arrive + SLOT + 0.6, arrive + SLOT + 1.2));
      p.mat.opacity = up * 0.96;
      p.panel.visible = up > 0.01;
      p.panel.position.y = 0.62 + up * 0.55;
      p.panel.rotation.x = -0.32 - (1 - up) * 0.9;
    }

    // A2A pulses: continuous flow; arcs beside the working station flare.
    const workingIdx = lt >= LINE_T0 && lt < 13.75
      ? Math.min(6, Math.floor((lt - LINE_T0) / SLOT)) : -1;
    for (let p = 0; p < PULSES; p++) {
      const s = pulseSeed[p];
      const arc = arcs[s.arc];
      const u = (s.off + lt * s.speed) % 1;
      const pt = arc.curve.getPoint(u);
      pulsePos[p * 3] = pt.x; pulsePos[p * 3 + 1] = pt.y; pulsePos[p * 3 + 2] = pt.z;
      const flare = (arc.a === workingIdx || arc.b === workingIdx) ? 1 : 0.25;
      tmp.copy(BRASS).multiplyScalar(flare * (0.55 + 0.45 * Math.sin(u * Math.PI)));
      tmp.toArray(pulseCol, p * 3);
    }
    pulseGeo.attributes.position.needsUpdate = true;
    pulseGeo.attributes.color.needsUpdate = true;
    for (const arc of arcs) {
      arc.line.material.opacity = (arc.a === workingIdx || arc.b === workingIdx) ? 0.6 : 0.26;
    }

    // Sparkles ride the working station's beat.
    for (let s = 0; s < SPARKS; s++) {
      const sd = sparkSeed[s];
      const arrive = LINE_T0 + sd.st * SLOT;
      const local = (lt - arrive) / WORK;
      const on = local >= 0 && local <= 1;
      const cx = stationX(sd.st), cy = 1.18, cz = LINE_Z;
      if (on) {
        const rise = (local + sd.ph * 0.3) % 1;
        sparkPos[s * 3] = cx + Math.cos(sd.a) * sd.r * (1 - rise * 0.5);
        sparkPos[s * 3 + 1] = cy + rise * sd.h;
        sparkPos[s * 3 + 2] = cz + Math.sin(sd.a) * sd.r * (1 - rise * 0.5);
        tmp.copy(CHERENKOV).lerp(OFFWHITE, rise).multiplyScalar((1 - rise) * 0.9);
      } else {
        sparkPos[s * 3] = cx; sparkPos[s * 3 + 1] = -10; sparkPos[s * 3 + 2] = cz;
        tmp.setRGB(0, 0, 0);
      }
      tmp.toArray(sparkCol, s * 3);
    }
    sparkGeo.attributes.position.needsUpdate = true;
    sparkGeo.attributes.color.needsUpdate = true;

    // The gate: rings idle-slow, spin up for the seal, shimmer at the stamp.
    const sealing = lt >= 14.75 && lt < 18.75;
    const spin = sealing ? 0.9 + seg(lt, 14.75, 16.25) * 2.6 : 0.25;
    ringEd.rotation.x = lt * spin * 0.7;
    lattice.rotation.x = -lt * spin;
    const shimmerT = seg(lt, 17.0, 17.9);
    shimmerMat.opacity = sealing ? Math.sin(shimmerT * Math.PI) * 0.16 : 0;
    shimmer.scale.setScalar(0.6 + shimmerT * 0.75);
    latMat.emissiveIntensity = sealing ? 0.9 + Math.sin(lt * 7) * 0.35 : 0.9;
    ringEd.material.emissiveIntensity = sealing ? 0.7 + Math.sin(shimmerT * Math.PI) * 1.3 : 0.7;

    poseWorkpiece(cubeA, lt, false);
    poseWorkpiece(cubeB, lt, true);
    dust.rotation.y = Math.sin((lt / LOOP) * Math.PI * 2) * 0.05;
  }

  function resize() {
    const w = canvas.clientWidth || window.innerWidth;
    const h = canvas.clientHeight || 480;
    renderer.setSize(w, h, false);
    camera.aspect = w / h;
    camera.updateProjectionMatrix();
    if (w < 760) {
      // Cell: the canvas is a grid cell beside/below the copy
      // (style/main.css .hero); frame the whole line to fill it.
      factory.position.x = 0;
      baseY = 0.1;
      factory.scale.setScalar(0.92);
      camera.position.set(0, 3.6, 8.5);
    } else {
      // Wide: the scene sits in its own grid cell beside the copy
      // (style/main.css .hero), so no dodge offset is needed.
      factory.position.x = 0;
      baseY = -0.1;
      factory.scale.setScalar(0.95);
      camera.position.set(0, 3.2, 6.6);
    }
    camera.lookAt(0, 0.05, 0);
  }
  window.addEventListener("resize", resize);
  resize();

  const reduced = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  if (reduced) {
    // One settled frame: the line mid-work, a panel up, pulses frozen.
    pose(6.4, 0);
    renderer.render(scene, camera);
    window.addEventListener("resize", () => { pose(6.4, 0); renderer.render(scene, camera); });
  } else {
    const clock = new THREE.Clock();
    function tick() {
      const t = clock.getElapsedTime();
      pose(t % LOOP, performance.now());
      renderer.render(scene, camera);
      requestAnimationFrame(tick);
    }
    tick();
  }
}
