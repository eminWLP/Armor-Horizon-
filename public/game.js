import * as THREE from "https://unpkg.com/three@0.170.0/build/three.module.js";
import { escapeHtml } from "./text_guard.js";
import { initBallisticsWasm } from "./wasm_bridge.js";

initBallisticsWasm();

const SPEED_OF_SOUND = 343.0;

// --- Merkezi İstemci Hata Yakalayıcı (Global Error Handler) ---
let clientErrorReports = 0;
function reportClientError(message, source = "browser", line = 0) {
  if (clientErrorReports >= 5) return;
  clientErrorReports += 1;
  fetch("/api/client-error", {
    method: "POST",
    headers: { "content-type": "application/json", "X-Armor-Client": "armor-horizon-web" },
    body: JSON.stringify({ message: String(message).slice(0, 250), source: String(source).slice(0, 120), line }),
    keepalive: true
  }).catch(err => console.warn("[CLIENT_ERR_REPORT]", err?.message ?? err));
}
window.addEventListener("error", ev => {
  reportClientError(ev.message || "Uncaught UI error", ev.filename || "game.js", ev.lineno || 0);
});
window.addEventListener("unhandledrejection", ev => {
  const msg = ev.reason instanceof Error ? ev.reason.message : String(ev.reason ?? "Unhandled promise rejection");
  reportClientError(msg, "promise", 0);
});

// --- Fiziksel Akustik Ses Motoru (Anayasa §6.3) ---
class TacticalAudio {
  constructor() {
    this.ctx = null;
    this.volumes = { master: 0.8, weapons: 0.85, radio: 0.75 };
    this.engineOsc = null;
    this.engineGain = null;
  }

  unlock() {
    if (!this.ctx) {
      const AudioCtx = window.AudioContext || window.webkitAudioContext;
      if (AudioCtx) this.ctx = new AudioCtx();
    }
    if (this.ctx?.state === "suspended") {
      this.ctx.resume();
    }
    if (this.ctx && !this.engineOsc) {
      const osc = this.ctx.createOscillator();
      const filter = this.ctx.createBiquadFilter();
      const gain = this.ctx.createGain();
      osc.type = "sawtooth";
      osc.frequency.value = 36;
      filter.type = "lowpass";
      filter.frequency.value = 140;
      gain.gain.value = 0;
      osc.connect(filter).connect(gain).connect(this.ctx.destination);
      osc.start();
      this.engineOsc = osc;
      this.engineGain = gain;
    }
  }

  updateEngine(speedMps, alive) {
    if (!this.ctx || !this.engineOsc || !this.engineGain) return;
    const t = this.ctx.currentTime;
    const targetGain = alive ? (0.035 + Math.min(0.04, Math.abs(speedMps) * 0.0025)) * this.volumes.master : 0;
    const targetFreq = 34 + Math.min(48, Math.abs(speedMps) * 2.4);
    this.engineOsc.frequency.setTargetAtTime(targetFreq, t, 0.08);
    this.engineGain.gain.setTargetAtTime(targetGain, t, 0.08);
  }

  playDelayed(distanceMeters, fn) {
    if (!this.ctx) return;
    const delay = Math.min(4.0, Math.max(0, distanceMeters / SPEED_OF_SOUND));
    const gainScale = (1 / (1 + distanceMeters * 0.015)) * this.volumes.master * this.volumes.weapons;
    fn(this.ctx, this.ctx.currentTime + delay, gainScale);
  }

  playRadioPing() {
    if (!this.ctx) return;
    const t = this.ctx.currentTime;
    const osc = this.ctx.createOscillator();
    const gain = this.ctx.createGain();
    osc.type = "sine";
    osc.frequency.setValueAtTime(880, t);
    osc.frequency.setValueAtTime(1180, t + 0.07);
    gain.gain.setValueAtTime(0.14 * this.volumes.master * this.volumes.radio, t);
    gain.gain.exponentialRampToValueAtTime(0.001, t + 0.16);
    osc.connect(gain).connect(this.ctx.destination);
    osc.start(t);
    osc.stop(t + 0.18);
  }

  playMachCrack() {
    if (!this.ctx) return;
    const t = this.ctx.currentTime;
    const osc = this.ctx.createOscillator();
    const gain = this.ctx.createGain();
    osc.type = "sawtooth";
    osc.frequency.setValueAtTime(2400, t);
    osc.frequency.exponentialRampToValueAtTime(180, t + 0.06);
    gain.gain.setValueAtTime(0.26 * this.volumes.master * this.volumes.weapons, t);
    gain.gain.exponentialRampToValueAtTime(0.001, t + 0.07);
    osc.connect(gain).connect(this.ctx.destination);
    osc.start(t);
    osc.stop(t + 0.08);
  }

  playCannon(distance = 0) {
    this.playDelayed(distance, (ctx, t, gScale) => {
      const osc = ctx.createOscillator();
      const gain = ctx.createGain();
      osc.type = "sawtooth";
      osc.frequency.setValueAtTime(115, t);
      osc.frequency.exponentialRampToValueAtTime(28, t + 0.32);

      gain.gain.setValueAtTime(0.35 * gScale, t);
      gain.gain.exponentialRampToValueAtTime(0.001, t + 0.36);

      osc.connect(gain).connect(ctx.destination);
      osc.start(t);
      osc.stop(t + 0.38);
    });
  }

  playImpact(distance, penetrated, ricochet) {
    this.playDelayed(distance, (ctx, t, gScale) => {
      const osc = ctx.createOscillator();
      const gain = ctx.createGain();
      if (ricochet) {
        osc.type = "triangle";
        osc.frequency.setValueAtTime(1750, t);
        osc.frequency.exponentialRampToValueAtTime(520, t + 0.24);
        gain.gain.setValueAtTime(0.24 * gScale, t);
        gain.gain.exponentialRampToValueAtTime(0.001, t + 0.26);
      } else if (penetrated) {
        osc.type = "square";
        osc.frequency.setValueAtTime(180, t);
        osc.frequency.exponentialRampToValueAtTime(42, t + 0.22);
        gain.gain.setValueAtTime(0.28 * gScale, t);
        gain.gain.exponentialRampToValueAtTime(0.001, t + 0.25);
      } else {
        osc.type = "sine";
        osc.frequency.setValueAtTime(260, t);
        osc.frequency.exponentialRampToValueAtTime(90, t + 0.14);
        gain.gain.setValueAtTime(0.18 * gScale, t);
        gain.gain.exponentialRampToValueAtTime(0.001, t + 0.16);
      }
      osc.connect(gain).connect(ctx.destination);
      osc.start(t);
      osc.stop(t + 0.28);
    });
  }
}

// --- Uygulama Durumu ---
const state = {
  ws: null,
  playerId: null,
  selectedTeam: "allies",
  selectedEra: "WWII",
  selectedVehicleId: null,
  catalog: { vehicles: [], ammunition: [], map: null },
  snapshot: null,
  opticActive: false,
  binocularsActive: false,
  droneCamActive: false,
  launchDroneQueued: false,
  smokeBarrageQueued: false,
  binoYaw: 0,
  binoPitch: 0.02,
  flirActive: false,
  lrfRangeMeters: null,
  aimYaw: 0,
  aimPitch: 0.015,
  recoilKick: 0,
  keys: new Set(),
  mouseDown: false,
  selectedAmmoIndex: 0,
  particles: [],
  shockwaves: [],
  tankMeshes: new Map(),
  projMeshes: new Map(),
  smokeMeshes: new Map(),
  craterMeshes: new Map(),
  droneMeshes: new Map(),
  pingMeshes: new Map(),
  zoneRings: new Map(),
  crackedProjectiles: new Set(),
  worldGroup: new THREE.Group(),
  poligonStep: 0,
  worldBuilt: false
};
scene.add(state.worldGroup);

const audio = new TacticalAudio();
let browserWasm = null;
WebAssembly.instantiateStreaming(fetch("/ballistics.wasm"), {})
  .then(res => { browserWasm = res.instance.exports; })
  .catch(() => { browserWasm = null; });

// --- Three.js Sahne Kurulumu ---
const canvas = document.getElementById("battlefield");
const renderer = new THREE.WebGLRenderer({ canvas, antialias: true, powerPreference: "high-performance" });
renderer.setPixelRatio(Math.min(window.devicePixelRatio, 1.5));
renderer.setSize(window.innerWidth, window.innerHeight);
renderer.shadowMap.enabled = true;
renderer.shadowMap.type = THREE.PCFSoftShadowMap;

const scene = new THREE.Scene();
scene.background = new THREE.Color(0x6e859c);
scene.fog = new THREE.FogExp2(0x6e859c, 0.0022);

const camera = new THREE.PerspectiveCamera(62, window.innerWidth / window.innerHeight, 0.2, 1200);
camera.position.set(-140, 14, 0);

const hemiLight = new THREE.HemisphereLight(0xcfe0f5, 0x3b4232, 0.75);
scene.add(hemiLight);

const sunLight = new THREE.DirectionalLight(0xfff4e0, 1.35);
sunLight.position.set(120, 180, 90);
sunLight.castShadow = true;
sunLight.shadow.mapSize.set(1024, 1024);
sunLight.shadow.camera.near = 10;
sunLight.shadow.camera.far = 500;
const d = 220;
sunLight.shadow.camera.left = -d;
sunLight.shadow.camera.right = d;
sunLight.shadow.camera.top = d;
sunLight.shadow.camera.bottom = -d;
scene.add(sunLight);

// --- Prosedürel Dünya ve Tank Oluşturucu ---
function buildBattlefield(mapData) {
  if (!mapData) return;
  while (state.worldGroup.children.length > 0) {
    state.worldGroup.remove(state.worldGroup.children[0]);
  }
  state.zoneRings.clear();
  state.worldBuilt = true;

  const w = mapData.size?.width ?? 600;
  const depth = mapData.size?.depth ?? 600;

  // Çağ/harita atmosferi (WWII ılıman, ColdWar Sinai çölü, Modern Fulda şafak)
  const isDesert = mapData.period === "ColdWar";
  const isModern = mapData.period === "Modern";
  const skyHex = isDesert ? 0xc9b08a : isModern ? 0x5c728a : 0x6e859c;
  const groundHex = isDesert ? 0x9c8459 : isModern ? 0x354434 : 0x3f4c38;
  scene.background.setHex(skyHex);
  scene.fog.color.setHex(skyHex);

  const groundGeo = new THREE.PlaneGeometry(w, depth, 24, 24);
  groundGeo.rotateX(-Math.PI / 2);
  const groundMat = new THREE.MeshStandardMaterial({ color: groundHex, roughness: 0.92, metalness: 0.04 });
  const ground = new THREE.Mesh(groundGeo, groundMat);
  ground.receiveShadow = true;
  state.worldGroup.add(ground);

  const grid = new THREE.GridHelper(w, 40, 0x2b3326, 0x313b2b);
  grid.position.y = 0.03;
  state.worldGroup.add(grid);

  const obsMaterials = {
    bunker: new THREE.MeshStandardMaterial({ color: 0x5c6066, roughness: 0.85 }),
    ridge: new THREE.MeshStandardMaterial({ color: 0x4b473d, roughness: 0.95 }),
    ruin: new THREE.MeshStandardMaterial({ color: 0x6b5344, roughness: 0.9 }),
    wall: new THREE.MeshStandardMaterial({ color: 0x585c5e, roughness: 0.88 }),
    crate: new THREE.MeshStandardMaterial({ color: 0x69593e, roughness: 0.85 })
  };

  for (const obs of mapData.obstacles ?? []) {
    const geo = new THREE.BoxGeometry(obs.size.x, obs.size.y, obs.size.z);
    const mesh = new THREE.Mesh(geo, obsMaterials[obs.type] ?? obsMaterials.bunker);
    mesh.position.set(obs.position.x, obs.position.y + obs.size.y * 0.5, obs.position.z);
    mesh.castShadow = true;
    mesh.receiveShadow = true;
    state.worldGroup.add(mesh);
  }

  for (const cp of mapData.capturePoints ?? []) {
    const ringGeo = new THREE.RingGeometry(cp.radius - 0.8, cp.radius, 48);
    ringGeo.rotateX(-Math.PI / 2);
    const ringMat = new THREE.MeshBasicMaterial({ color: 0xf5b041, side: THREE.DoubleSide, transparent: true, opacity: 0.65 });
    const ring = new THREE.Mesh(ringGeo, ringMat);
    ring.position.set(cp.position.x, 0.08, cp.position.z);
    state.worldGroup.add(ring);

    const beaconGeo = new THREE.CylinderGeometry(0.45, 0.45, 22, 8);
    const beaconMat = new THREE.MeshBasicMaterial({ color: 0xf5b041, transparent: true, opacity: 0.22 });
    const beacon = new THREE.Mesh(beaconGeo, beaconMat);
    beacon.position.set(cp.position.x, 11, cp.position.z);
    state.worldGroup.add(beacon);

    state.zoneRings.set(cp.id, { ring, beacon });
  }
}

function createTankMesh(v) {
  const root = new THREE.Group();
  const dim = v.dimensions ?? { hullLength: 5.8, hullWidth: 2.8, hullHeight: 1.6, turretRadius: 1.15, turretHeight: 0.9, barrelLength: 3.2 };
  const baseColor = v.team === "allies" ? 0x4b5d44 : 0x56544e;

  const hullMat = new THREE.MeshStandardMaterial({ color: baseColor, roughness: 0.72, metalness: 0.25 });
  const trackMat = new THREE.MeshStandardMaterial({ color: 0x222428, roughness: 0.9 });

  const hull = new THREE.Mesh(new THREE.BoxGeometry(dim.hullLength, dim.hullHeight * 0.75, dim.hullWidth * 0.86), hullMat);
  hull.position.y = dim.hullHeight * 0.52;
  hull.castShadow = true;
  hull.receiveShadow = true;
  root.add(hull);

  // Paletler
  for (const side of [-1, 1]) {
    const track = new THREE.Mesh(new THREE.BoxGeometry(dim.hullLength * 1.02, dim.hullHeight * 0.45, dim.hullWidth * 0.18), trackMat);
    track.position.set(0, dim.hullHeight * 0.24, side * dim.hullWidth * 0.44);
    track.castShadow = true;
    root.add(track);
  }

  // Taret grubu
  const turretPivot = new THREE.Group();
  turretPivot.position.y = dim.hullHeight * 0.95;

  const turretGeo = (v.class === "mbt" || v.class === "heavy-tank" || v.class === "spg")
    ? new THREE.BoxGeometry(dim.turretRadius * 1.9, dim.turretHeight, dim.turretRadius * 1.75)
    : new THREE.CylinderGeometry(dim.turretRadius * 0.88, dim.turretRadius, dim.turretHeight, 12);
  const turret = new THREE.Mesh(turretGeo, hullMat);
  turret.position.y = dim.turretHeight * 0.45;
  turret.castShadow = true;
  turretPivot.add(turret);

  // Komutan kupolası / Sınıf detayı ve takım şeridi
  const cupola = new THREE.Mesh(new THREE.CylinderGeometry(0.32, 0.36, 0.25, 8), hullMat);
  cupola.position.set(-0.3, dim.turretHeight + 0.1, -0.35);
  turretPivot.add(cupola);

  const teamTrim = new THREE.Mesh(
    new THREE.BoxGeometry(0.24, 0.08, dim.turretRadius * 1.4),
    new THREE.MeshBasicMaterial({ color: v.team === "allies" ? 0x3b9eff : 0xff574d })
  );
  teamTrim.position.set(0, dim.turretHeight + 0.04, 0);
  turretPivot.add(teamTrim);

  if (v.class === "ifv") {
    const pod = new THREE.Mesh(new THREE.BoxGeometry(0.65, 0.42, 0.38), trackMat);
    pod.position.set(0, dim.turretHeight * 0.55, dim.turretRadius * 0.95);
    turretPivot.add(pod);
  }

  const gunPivot = new THREE.Group();
  gunPivot.position.set(dim.turretRadius * 0.7, dim.turretHeight * 0.45, 0);

  const barrelRadius = v.class === "spaag" ? 0.06 : v.class === "spg" ? 0.18 : 0.11;
  const barrel = new THREE.Mesh(new THREE.CylinderGeometry(barrelRadius, barrelRadius * 1.25, dim.barrelLength, 8), hullMat);
  barrel.rotation.z = -Math.PI / 2;
  barrel.position.x = dim.barrelLength * 0.5;
  barrel.castShadow = true;
  gunPivot.add(barrel);

  if (v.class === "spaag") {
    const barrel2 = new THREE.Mesh(new THREE.CylinderGeometry(barrelRadius, barrelRadius * 1.25, dim.barrelLength, 8), hullMat);
    barrel2.rotation.z = -Math.PI / 2;
    barrel2.position.set(dim.barrelLength * 0.5, 0, 0.28);
    gunPivot.add(barrel2);
  }

  turretPivot.add(gunPivot);
  root.add(turretPivot);

  scene.add(root);
  return { root, turretPivot, gunPivot, barrel, barrelRestX: dim.barrelLength * 0.5, recoilOffset: 0, hullMat, baseColor };
}

function spawnShockwave(pos, colorHex = 0xffaa33, maxRadius = 10) {
  const geo = new THREE.RingGeometry(0.4, 0.85, 24);
  geo.rotateX(-Math.PI / 2);
  const mat = new THREE.MeshBasicMaterial({ color: colorHex, side: THREE.DoubleSide, transparent: true, opacity: 0.85 });
  const mesh = new THREE.Mesh(geo, mat);
  mesh.position.set(pos.x, Math.max(0.15, pos.y ?? 0.15), pos.z);
  scene.add(mesh);
  state.shockwaves.push({ mesh, age: 0, maxAge: 0.45, maxRadius });
}

function spawnBurst(pos, colorHex, count = 12, speed = 12) {
  const mat = new THREE.MeshBasicMaterial({ color: colorHex });
  const geo = new THREE.SphereGeometry(0.22, 6, 6);
  for (let i = 0; i < count; i += 1) {
    const mesh = new THREE.Mesh(geo, mat);
    mesh.position.set(pos.x, pos.y, pos.z);
    scene.add(mesh);
    state.particles.push({
      mesh,
      vx: (Math.random() - 0.5) * speed,
      vy: Math.random() * speed * 0.7 + 2,
      vz: (Math.random() - 0.5) * speed,
      life: 0.45 + Math.random() * 0.35
    });
  }
}

// --- WebSocket ve Sunucu İletişimi ---
function connectWebSocket() {
  const proto = location.protocol === "https:" ? "wss:" : "ws:";
  const ws = new WebSocket(`${proto}//${location.host}/`);
  state.ws = ws;

  ws.addEventListener("message", ev => {
    const msg = JSON.parse(ev.data);
    if (msg.type === "catalog") {
      state.catalog = { vehicles: msg.vehicles, ammunition: msg.ammunition, map: msg.map };
      state.snapshot = msg.snapshot;
      buildBattlefield(msg.map);
      renderHangarCatalog();
      updateArmorLab();
    } else if (msg.type === "welcome") {
      state.playerId = msg.playerId;
      state.snapshot = msg.snapshot;
      if (msg.map && msg.map.id !== state.catalog.map?.id) {
        state.catalog.map = msg.map;
        buildBattlefield(msg.map);
      }
      const me = msg.snapshot.vehicles.find(v => v.id === msg.playerId);
      if (me) {
        state.aimYaw = me.turretYaw;
        state.aimPitch = me.gunPitch;
      }
    } else if (msg.type === "state") {
      state.snapshot = msg.snapshot;
      handleServerEvents(msg.snapshot.events ?? []);
    } else if (msg.type === "state_delta_compact" && state.snapshot && msg.delta) {
      applySnapshotDelta(state.snapshot, msg.delta);
      handleServerEvents(state.snapshot.events ?? []);
    } else if (msg.type === "state_delta" && state.snapshot && msg.delta) {
      applySnapshotDelta(state.snapshot, msg.delta);
      handleServerEvents(state.snapshot.events ?? []);
    } else if (msg.type === "radio") {
      const log = document.getElementById("radio-log");
      if (log) {
        const div = document.createElement("div");
        div.className = "radio-msg";
        const strong = document.createElement("strong");
        strong.className = msg.team === "axis" ? "axis-text" : "allies-text";
        strong.textContent = `${msg.senderName ?? "Bilinmeyen"}:`;
        div.appendChild(strong);
        div.appendChild(document.createTextNode(` ${msg.text ?? ""}`));
        log.prepend(div);
        while (log.children.length > 5) log.lastChild.remove();
      }
      audio.playRadioPing();
    }
  });

  ws.addEventListener("close", () => {
    document.getElementById("net-status").textContent = "RECONNECTING...";
    setTimeout(connectWebSocket, 1500);
  });
}

function applySnapshotDelta(snap, delta) {
  snap.tick = delta.tick;
  snap.matchTime = delta.matchTime;
  snap.finished = delta.finished;
  snap.winner = delta.winner ?? null;
  if (delta.tickets) snap.tickets = delta.tickets;
  if (delta.weather) snap.weather = delta.weather;
  if (delta.smokeClouds) snap.smokeClouds = delta.smokeClouds;
  if (delta.counterBattery) snap.counterBattery = delta.counterBattery;
  if (delta.drones) snap.drones = delta.drones;
  if (delta.hitMarkers) snap.hitMarkers = delta.hitMarkers;
  if (delta.capturePoints) snap.capturePoints = delta.capturePoints;
  const removed = new Set(delta.removedVehicleIds || []);
  const byId = new Map();
  for (const v of snap.vehicles || []) {
    if (!removed.has(v.id)) byId.set(v.id, v);
  }
  for (const m of delta.movedVehicles || []) {
    const cur = byId.get(m.id);
    if (cur) {
      cur.position = m.position;
      cur.yaw = m.yaw;
      cur.turretYaw = m.turretYaw;
      cur.gunPitch = m.gunPitch;
      cur.speed = m.speed;
      cur.reloadTimer = m.reloadTimer;
      cur.lastInputSeq = m.lastInputSeq;
    }
  }
  for (const u of delta.updatedVehicles || []) {
    byId.set(u.id, u);
  }
  snap.vehicles = Array.from(byId.values());
  snap.projectiles = delta.projectiles || [];
  snap.events = delta.events || [];
  snap.replayHead = delta.replayHead;
}

function handleServerEvents(events) {
  const me = state.snapshot?.vehicles?.find(v => v.id === state.playerId);
  const myPos = me?.position ?? { x: 0, y: 0, z: 0 };

  for (const ev of events) {
    if (ev.type === "fire") {
      const dist = Math.hypot(ev.position.x - myPos.x, ev.position.z - myPos.z);
      audio.playCannon(dist);
      spawnBurst(ev.position, 0xffaa33, 6, 8);
      if (ev.shooterId === state.playerId) {
        state.recoilKick = 1.0;
      }
      const shooterMesh = state.tankMeshes.get(ev.shooterId);
      if (shooterMesh) shooterMesh.recoilOffset = 0.65;
    } else if (ev.type === "impact") {
      const dist = Math.hypot(ev.position.x - myPos.x, ev.position.z - myPos.z);
      audio.playImpact(dist, ev.penetrated, ev.ricochet);
      spawnBurst(ev.position, ev.ricochet ? 0xfff0a0 : ev.penetrated ? 0xff4422 : 0xffaa33, ev.ricochet ? 20 : 14, ev.ricochet ? 20 : 14);
      if (ev.ricochet) spawnShockwave(ev.position, 0xfff0a0);

      if (ev.shooterId === state.playerId) {
        if (ev.ricochet) showHitBanner("RICOCHET", "warn");
        else if (ev.penetrated) showHitBanner(`PENETRATION (${ev.hitLocation}) +25`, "ok");
        else showHitBanner("NON-PENETRATION", "warn");
      } else if (ev.targetId === state.playerId && ev.shooterPosition) {
        showIncomingHitDirection(myPos, state.aimYaw, ev.shooterPosition);
      }
    } else if (ev.type === "mission_kill" && ev.shooterId === state.playerId) {
      showHitBanner(`MODÜL FELCİ (${ev.module.toUpperCase()}) +35`, "ok");
    } else if (ev.type === "armor_blocked" && ev.targetId === state.playerId) {
      showHitBanner("ZIRH DUVARI (BLOCKED) +15", "ok");
    } else if (ev.type === "capture_assist" && ev.vehicleId === state.playerId) {
      showHitBanner("BÖLGE ELE GEÇİRİLDİ +100", "ok");
    } else if (ev.type === "drone_launched" && (ev.ownerId === state.playerId || ev.vehicleId === state.playerId)) {
      showHitBanner("KEŞİF İHA FIRLATILDI [Y: KAMERA]", "ok");
    } else if (ev.type === "drone_jammed") {
      showHitBanner("İHA ECM TARAFINDAN KARIŞTIRILDI", "warn");
    } else if (ev.type === "drone_destroyed") {
      spawnBurst(ev.position, 0xffaa33, 14, 15);
      if (ev.shooterId === state.playerId) showHitBanner("DÜŞMAN İHA İMHA +50", "ok");
    } else if (ev.type === "terrain_hit") {
      spawnBurst(ev.position, 0x8b7d6b, 8, 9);
    } else if (ev.type === "smoke_barrage_deployed") {
      spawnBurst(ev.position, 0xd8e1ec, 22, 16);
      spawnShockwave(ev.position, 0xd8e1ec);
      if (ev.shooterId === state.playerId) showHitBanner("SİS TOPÇUSU KONUŞLANDIRILDI", "ok");
    } else if (ev.type === "cookoff_start" || ev.type === "cook_off_start") {
      spawnBurst(ev.position, 0xffaa00, 18, 16);
    } else if (ev.type === "cookoff_detonate" || ev.type === "cook_off_detonate") {
      const dist = Math.hypot(ev.position.x - myPos.x, ev.position.z - myPos.z);
      audio.playCannon(dist);
      spawnBurst(ev.position, 0xff3300, 28, 22);
    } else if (ev.type === "aps_intercept") {
      const dist = Math.hypot(ev.position.x - myPos.x, ev.position.z - myPos.z);
      audio.playImpact(dist, false, true);
      spawnBurst(ev.position, 0x66f0ff, 16, 18);
      if (ev.targetId === state.playerId) {
        showHitBanner("APS THREAT INTERCEPTED", "ok");
      }
    } else if (ev.type === "era_detonated") {
      const dist = Math.hypot(ev.position.x - myPos.x, ev.position.z - myPos.z);
      audio.playCannon(dist);
      spawnBurst(ev.position, 0xffcc44, 18, 16);
      if (ev.targetId === state.playerId) {
        showHitBanner(`ERA BLOĞU TETİKLENDİ (${ev.hitLocation})`, "ok");
      }
    } else if (ev.type === "spotter_assist" && ev.spotterId === state.playerId) {
      showHitBanner("GÖZCÜ KOORDİNASYON +40", "ok");
      audio.playRadioPing();
    } else if (ev.type === "kill" && ev.killerId === state.playerId) {
      showHitBanner(`TARGET DESTROYED: ${ev.targetName} +150`, "crit");
    }
  }
}

let hitBannerTimer = null;
function showHitBanner(text, tone) {
  const el = document.getElementById("hit-banner");
  el.textContent = text;
  el.className = `hit-banner ${tone}`;
  clearTimeout(hitBannerTimer);
  hitBannerTimer = setTimeout(() => el.classList.add("hidden"), 1800);
}

let hitArcTimer = null;
function showIncomingHitDirection(myPos, viewYaw, shooterPos) {
  const el = document.getElementById("hit-dir-arc");
  if (!el) return;
  const bearing = Math.atan2(shooterPos.z - myPos.z, shooterPos.x - myPos.x);
  const relDeg = ((bearing - viewYaw) * 180) / Math.PI;
  el.style.transform = `rotate(${relDeg.toFixed(1)}deg)`;
  el.classList.remove("hidden");
  clearTimeout(hitArcTimer);
  hitArcTimer = setTimeout(() => el.classList.add("hidden"), 1100);
}

// --- Hangar ve Zırh Koruma Analizörü ---
function renderHangarCatalog() {
  const list = document.getElementById("vehicle-list");
  const labAmmo = document.getElementById("lab-ammo");
  list.innerHTML = "";
  labAmmo.innerHTML = "";

  for (const ammo of state.catalog.ammunition) {
    const opt = document.createElement("option");
    opt.value = ammo.id;
    opt.textContent = ammo.name;
    labAmmo.appendChild(opt);
  }

  const filtered = state.catalog.vehicles.filter(v => (v.period ?? "WWII") === state.selectedEra);
  if (!filtered.some(v => v.id === state.selectedVehicleId) && filtered.length > 0) {
    state.selectedVehicleId = filtered[0].id;
  }

  for (const v of filtered) {
    const card = document.createElement("div");
    card.className = `veh-card ${v.id === state.selectedVehicleId ? "selected" : ""}`;
    const mainAmmo = state.catalog.ammunition.find(a => a.id === v.ammoLoadout?.[0]?.ammunitionId);
    const armorPct = Math.min(100, Math.round(((v.armor["hull-front"] ?? 40) / 450) * 100));
    const gunPct = Math.min(100, Math.round(((mainAmmo?.normalizedPenetration ?? 60) / 650) * 100));
    const mobPct = Math.min(100, Math.round(((v.mobility?.maxSpeed ?? 12) / 20) * 100));
    card.innerHTML = `
      <h3><span>${escapeHtml(v.name)}</span><span class="class-tag">BR ${Number(v.br ?? 3.7)} · ${escapeHtml(v.class ?? "tank")}</span></h3>
      <div class="veh-stats">
        <div>Front Armor<strong>${Number(v.armor["hull-front"] ?? 0)} mm</strong></div>
        <div>Main Gun<strong>${Number(mainAmmo?.caliber ?? 75)} mm</strong></div>
        <div>Reload<strong>${Number(v.mobility?.reloadSeconds ?? 5)} s</strong></div>
      </div>
      <div class="veh-bars">
        <div class="veh-bar-row"><span>ZIRH</span><div class="veh-bar-track"><div class="veh-bar-fill" style="width:${armorPct}%"></div></div></div>
        <div class="veh-bar-row"><span>ATEŞ</span><div class="veh-bar-track"><div class="veh-bar-fill" style="width:${gunPct}%"></div></div></div>
        <div class="veh-bar-row"><span>HIZ</span><div class="veh-bar-track"><div class="veh-bar-fill" style="width:${mobPct}%"></div></div></div>
      </div>
    `;
    card.addEventListener("click", () => {
      state.selectedVehicleId = v.id;
      renderHangarCatalog();
      updateArmorLab();
    });
    list.appendChild(card);
  }
}

async function updateArmorLab() {
  const vehicleId = state.selectedVehicleId;
  const ammoId = document.getElementById("lab-ammo").value;
  const plate = document.getElementById("lab-plate").value;
  const range = document.getElementById("lab-range").value;
  const angle = document.getElementById("lab-angle").value;
  document.getElementById("lab-range-val").textContent = range;
  document.getElementById("lab-angle-val").textContent = angle;
  if (!vehicleId || !ammoId) return;

  try {
    const res = await fetch(`/api/armor-analyze?vehicleId=${encodeURIComponent(vehicleId)}&ammoId=${encodeURIComponent(ammoId)}&plate=${encodeURIComponent(plate)}&range=${range}&angle=${angle}`);
    const data = await res.json();
    const out = document.getElementById("lab-result");
    const status = data.ricochet ? "SEKME (RICOCHET)" : data.penetrated ? "DELİŞ BAŞARILI" : "ZIRH DURDURDU";
    let wasmTag = "";
    if (browserWasm) {
      const aMeta = state.catalog.ammunition.find(a => a.id === ammoId);
      if (aMeta?.penetrator_type === "APFSDS" && aMeta.length_mm && aMeta.density_kgm3) {
        const wPen = browserWasm.lanz_odermatt_penetration(aMeta.length_mm, aMeta.diameter, aMeta.density_kgm3, data.impactSpeed, Number(angle), aMeta.material === "du" ? 1 : 0);
        wasmTag = ` [Wasm: ${wPen.toFixed(1)}mm]`;
      } else if (aMeta?.mass_kg) {
        const wPen = browserWasm.de_marre_penetration(aMeta.diameter, aMeta.mass_kg, data.impactSpeed, 2000);
        wasmTag = ` [Wasm: ${wPen.toFixed(1)}mm]`;
      }
    }
    out.textContent = `${status} | Deliş: ${data.effectivePenetration.toFixed(1)} mm${wasmTag} vs Eşdeğer Zırh: ${data.effectiveArmor.toFixed(1)} mm | Hız: ${data.impactSpeed} m/s (${data.timeOfFlight}s)`;
    out.style.color = data.penetrated ? "var(--ok)" : "var(--crit)";
  } catch {
    document.getElementById("lab-result").textContent = "Analiz alınamadı.";
  }
}

document.getElementById("lab-ammo").addEventListener("change", updateArmorLab);
document.getElementById("lab-plate").addEventListener("change", updateArmorLab);
document.getElementById("lab-range").addEventListener("input", updateArmorLab);
document.getElementById("lab-angle").addEventListener("input", updateArmorLab);
document.getElementById("toggle-colorblind").addEventListener("change", ev => {
  document.body.classList.toggle("colorblind", ev.target.checked);
});

document.querySelectorAll(".era-btn").forEach(btn => {
  btn.addEventListener("click", () => {
    document.querySelectorAll(".era-btn").forEach(b => b.classList.remove("active"));
    btn.classList.add("active");
    state.selectedEra = btn.dataset.era;
    renderHangarCatalog();
    updateArmorLab();
  });
});

document.querySelectorAll(".radio-opt").forEach(btn => {
  btn.addEventListener("click", () => {
    state.ws?.send(JSON.stringify({ type: "radio", text: btn.dataset.msg }));
    document.getElementById("radio-wheel").classList.add("hidden");
    canvas.requestPointerLock?.();
  });
});

document.querySelectorAll(".team-btn").forEach(btn => {
  btn.addEventListener("click", () => {
    document.querySelectorAll(".team-btn").forEach(b => b.classList.remove("active"));
    btn.classList.add("active");
    state.selectedTeam = btn.dataset.team;
  });
});

document.getElementById("btn-deploy").addEventListener("click", () => {
  state.poligonStep = 0;
  document.getElementById("poligon-banner").classList.add("hidden");
  deployToBattlefield();
});

document.getElementById("btn-poligon").addEventListener("click", () => {
  state.poligonStep = 1;
  updatePoligonBanner();
  deployToBattlefield();
});

function deployToBattlefield() {
  audio.unlock();
  const callsign = document.getElementById("input-callsign").value.trim() || "Commander";
  state.ws?.send(JSON.stringify({
    type: "join",
    era: state.selectedEra,
    vehicleTemplateId: state.selectedVehicleId,
    team: state.selectedTeam,
    playerName: callsign,
    squadId: document.getElementById("input-squad")?.value.trim() || null,
    camoHex: document.getElementById("select-camo")?.value || null,
    weather: document.getElementById("select-weather")?.value || "clear",
    protocolVersion: 3
  }));
  document.getElementById("hangar").classList.add("hidden");
  document.getElementById("hud").classList.remove("hidden");
  document.getElementById("reticle").classList.remove("hidden");
  canvas.requestPointerLock?.();
}

function updatePoligonBanner() {
  const el = document.getElementById("poligon-banner");
  const steps = {
    1: "POLİGON 1/4: [W/A/S/D] ile ilerleyin ve zırhınızı düşmana 35° açılı tutun.",
    2: "POLİGON 2/4: [RMB/Shift] Nişancı Optiği açın ve [Sol Tık] ile ateş edin.",
    3: "POLİGON 3/4: [Q] tuşu ile düşman birimini veya araziyi işaretleyin (Ping).",
    4: "POLİGON 4/4: [G] tuşu ile duman perdesi atarak görüş hattını kesin. Eğitim tamamlanıyor!"
  };
  if (state.poligonStep >= 1 && state.poligonStep <= 4) {
    el.textContent = steps[state.poligonStep];
    el.classList.remove("hidden");
  } else {
    el.classList.add("hidden");
  }
}

// AAA Ayarlar & VRAM Ölçekleme
function refreshVramEstimate() {
  const scale = Number(document.getElementById("set-scale").value);
  const shadows = document.getElementById("set-shadows").checked;
  const estMb = Math.round(240 + scale * scale * 220 + (shadows ? 140 : 0));
  document.getElementById("vram-val").textContent = `${estMb} MB / 1024 MB`;
  const bar = document.getElementById("vram-bar");
  bar.style.width = `${Math.min(100, (estMb / 1024) * 100)}%`;
  bar.style.background = estMb > 850 ? "var(--crit)" : "var(--ok)";
  renderer.setPixelRatio(Math.min(window.devicePixelRatio, 1.5) * scale);
  renderer.shadowMap.enabled = shadows;
}

function saveSettings() {
  try {
    localStorage.setItem("ah_settings", JSON.stringify({
      scale: document.getElementById("set-scale").value,
      shadows: document.getElementById("set-shadows").checked,
      master: document.getElementById("set-vol-master").value,
      weapons: document.getElementById("set-vol-weapons").value,
      radio: document.getElementById("set-vol-radio").value,
      colorblind: document.getElementById("toggle-colorblind").checked
    }));
  } catch {
    return;
  }
}

function loadSettings() {
  try {
    const raw = localStorage.getItem("ah_settings");
    if (!raw) return;
    const s = JSON.parse(raw);
    if (s.scale) document.getElementById("set-scale").value = s.scale;
    if (typeof s.shadows === "boolean") document.getElementById("set-shadows").checked = s.shadows;
    if (s.master) { document.getElementById("set-vol-master").value = s.master; audio.volumes.master = Number(s.master); }
    if (s.weapons) { document.getElementById("set-vol-weapons").value = s.weapons; audio.volumes.weapons = Number(s.weapons); }
    if (s.radio) { document.getElementById("set-vol-radio").value = s.radio; audio.volumes.radio = Number(s.radio); }
    if (typeof s.colorblind === "boolean") {
      document.getElementById("toggle-colorblind").checked = s.colorblind;
      document.body.classList.toggle("colorblind", s.colorblind);
    }
    refreshVramEstimate();
  } catch {
    return;
  }
}

document.getElementById("btn-settings-open").addEventListener("click", () => {
  document.getElementById("settings-modal").classList.remove("hidden");
  refreshVramEstimate();
});
document.getElementById("btn-settings-close").addEventListener("click", () => {
  document.getElementById("settings-modal").classList.add("hidden");
});
document.getElementById("set-scale").addEventListener("input", () => { refreshVramEstimate(); saveSettings(); });
document.getElementById("set-shadows").addEventListener("change", () => { refreshVramEstimate(); saveSettings(); });
document.getElementById("set-vol-master").addEventListener("input", ev => { audio.volumes.master = Number(ev.target.value); saveSettings(); });
document.getElementById("set-vol-weapons").addEventListener("input", ev => { audio.volumes.weapons = Number(ev.target.value); saveSettings(); });
document.getElementById("set-vol-radio").addEventListener("input", ev => { audio.volumes.radio = Number(ev.target.value); saveSettings(); });
document.getElementById("toggle-colorblind").addEventListener("change", saveSettings);
loadSettings();
function updateCareerRank(addScore = 0) {
  try {
    const prev = Number(localStorage.getItem("ah_career_score") ?? 0);
    const total = prev + addScore;
    if (addScore > 0) localStorage.setItem("ah_career_score", String(total));
    const title = total >= 2000 ? "Savaş Alanı Mareşali" : total >= 600 ? "Zırhlı Uzmanı" : total >= 150 ? "Kıdemli Nişancı" : "Acemi Komutan";
    const el = document.getElementById("career-rank");
    if (el) el.textContent = `Rütbe: ${title} (${total} Puan) · Zero Pay-to-Win Kozmetik İlerleme`;
  } catch {
    return;
  }
}
updateCareerRank(0);

document.getElementById("btn-play-again").addEventListener("click", () => {
  state.ws?.send(JSON.stringify({ type: "reset" }));
  document.getElementById("match-end").classList.add("hidden");
});

document.getElementById("btn-download-replay")?.addEventListener("click", async () => {
  try {
    const res = await fetch("/api/replay");
    const data = await res.json();
    const blob = new Blob([JSON.stringify(data, null, 2)], { type: "application/json" });
    const a = document.createElement("a");
    a.href = URL.createObjectURL(blob);
    a.download = `armor-horizon-replay-${Date.now()}.json`;
    a.click();
  } catch {
    showHitBanner("REPLAY İNDİRİLEMEDİ", "warn");
  }
});

// --- Girdi Kontrolleri ---
window.addEventListener("keydown", ev => {
  state.keys.add(ev.code);
  if (ev.code === "Digit1") state.selectedAmmoIndex = 0;
  if (ev.code === "Digit2") state.selectedAmmoIndex = 1;
  if (ev.code === "ShiftLeft" || ev.code === "ShiftRight") {
    state.opticActive = !state.opticActive;
    if (state.poligonStep === 2) { state.poligonStep = 3; updatePoligonBanner(); }
  }
  if (ev.code === "KeyO") {
    document.exitPointerLock?.();
    document.getElementById("settings-modal").classList.toggle("hidden");
    refreshVramEstimate();
  }
  if (ev.code === "KeyC") {
    const me = state.snapshot?.vehicles?.find(v => v.id === state.playerId);
    const hasFlir = me?.capabilities?.includes("FLIR_THERMAL");
    const opticsOk = me?.modules?.optics?.state !== "destroyed";
    if (hasFlir && opticsOk) {
      state.flirActive = !state.flirActive;
      canvas.classList.toggle("flir-mode", state.flirActive);
      showHitBanner(state.flirActive ? "FLIR THERMAL: ACTIVE" : "OPTIC: DAY CHANNEL", "ok");
    } else {
      showHitBanner("FLIR UNAVAILABLE", "warn");
    }
  }
  if (ev.code === "KeyV") {
    measureLaserRange();
  }
  if (ev.code === "KeyB" && state.playerId) {
    state.binocularsActive = !state.binocularsActive;
    if (state.binocularsActive) {
      state.opticActive = false;
      state.droneCamActive = false;
      state.binoYaw = state.aimYaw;
      state.binoPitch = state.aimPitch;
    }
    document.getElementById("optic-zoom").textContent = state.binocularsActive ? "BINO 6.0x" : "OPTIC 3.5x";
  }
  if (ev.code === "KeyU" && state.playerId) {
    state.launchDroneQueued = true;
  }
  if (ev.code === "KeyB" && state.playerId) {
    state.smokeBarrageQueued = true;
  }
  if (ev.code === "KeyY" && state.playerId) {
    state.droneCamActive = !state.droneCamActive;
    if (state.droneCamActive) {
      state.opticActive = false;
      state.binocularsActive = false;
    }
  }
  if (ev.code === "KeyT" && state.playerId) {
    document.exitPointerLock?.();
    document.getElementById("radio-wheel").classList.toggle("hidden");
  }
  if (ev.code === "KeyQ" && state.playerId) {
    sendContextualPing();
    if (state.poligonStep === 3) { state.poligonStep = 4; updatePoligonBanner(); }
  }
  if (ev.code === "KeyG" && state.poligonStep === 4) {
    state.poligonStep = 0;
    updatePoligonBanner();
    showHitBanner("POLİGON EĞİTİMİ TAMAMLANDI", "ok");
  }
  if ((ev.code === "KeyW" || ev.code === "KeyA" || ev.code === "KeyD") && state.poligonStep === 1) {
    state.poligonStep = 2;
    updatePoligonBanner();
  }
  if (ev.code === "Tab") {
    ev.preventDefault();
    document.getElementById("scoreboard").classList.remove("hidden");
  }
});

function measureLaserRange() {
  const me = state.snapshot?.vehicles?.find(v => v.id === state.playerId);
  if (!me) return;
  if (!me.capabilities?.includes("LRF") || me.modules?.optics?.state === "destroyed") {
    showHitBanner("LRF UNAVAILABLE — USE MIL-SCALE", "warn");
    return;
  }
  const dirX = Math.cos(state.aimYaw);
  const dirZ = Math.sin(state.aimYaw);
  let bestDist = 450;
  for (const v of state.snapshot.vehicles) {
    if (!v.alive || v.id === me.id) continue;
    const dx = v.position.x - me.position.x;
    const dz = v.position.z - me.position.z;
    const dist = Math.hypot(dx, dz);
    if (dist < 1) continue;
    if ((dx * dirX + dz * dirZ) / dist > 0.96 && dist < bestDist) {
      bestDist = dist;
    }
  }
  state.lrfRangeMeters = Math.round(bestDist);
  document.getElementById("optic-range").textContent = `LRF ${state.lrfRangeMeters}m`;
  const activeIdx = me.selectedAmmoIndex ?? state.selectedAmmoIndex ?? 0;
  const ammoId = getVehicleAmmoLoadout(me)[activeIdx]?.ammunitionId;
  const ammoMeta = state.catalog.ammunition.find(a => a.id === ammoId);
  const v0 = ammoMeta?.muzzleVelocity ?? 700;
  const dropPx = Math.min(180, (0.5 * 9.81 * Math.pow(state.lrfRangeMeters / v0, 2)) * 18);
  const pip = document.getElementById("optic-drop-pip");
  if (pip) {
    pip.classList.remove("hidden");
    pip.style.top = `calc(50% + ${dropPx.toFixed(1)}px)`;
  }
  audio.playRadioPing();
}

function formatTacticalGrid(x, z, mapW = 600) {
  const col = Math.max(0, Math.min(7, Math.floor((x / mapW + 0.5) * 8)));
  const row = Math.max(1, Math.min(8, Math.floor((z / mapW + 0.5) * 8) + 1));
  return `${"ABCDEFGH"[col]}${row}`;
}

function sendContextualPing() {
  const me = state.snapshot?.vehicles?.find(v => v.id === state.playerId);
  if (!me || !state.ws || state.ws.readyState !== WebSocket.OPEN) return;
  const dirX = Math.cos(state.aimYaw);
  const dirZ = Math.sin(state.aimYaw);
  let targetId = null;
  let kind = "waypoint";
  let pingPos = { x: me.position.x + dirX * 90, y: 0, z: me.position.z + dirZ * 90 };

  for (const v of state.snapshot.vehicles) {
    if (!v.alive || v.id === me.id) continue;
    const dx = v.position.x - me.position.x;
    const dz = v.position.z - me.position.z;
    const dist = Math.hypot(dx, dz);
    if (dist > 350 || dist < 1) continue;
    const dot = (dx * dirX + dz * dirZ) / dist;
    if (dot > 0.96) {
      targetId = v.id;
      kind = v.team !== me.team ? "enemy_armor" : "ally_support";
      pingPos = { x: v.position.x, y: 0, z: v.position.z };
      break;
    }
  }
  state.ws.send(JSON.stringify({ type: "ping", position: pingPos, kind, targetId }));
  const grid = formatTacticalGrid(pingPos.x, pingPos.z, state.catalog.map?.size?.width ?? 600);
  showHitBanner(`PİNG [${grid}]`, "ok");
  audio.playRadioPing();
}

window.addEventListener("keyup", ev => {
  state.keys.delete(ev.code);
  if (ev.code === "Tab") {
    document.getElementById("scoreboard").classList.add("hidden");
  }
});

window.addEventListener("mousedown", ev => {
  if (!state.playerId) return;
  if (document.pointerLockElement !== canvas && document.getElementById("hangar").classList.contains("hidden")) {
    canvas.requestPointerLock?.();
  }
  if (ev.button === 0) state.mouseDown = true;
  if (ev.button === 2) state.opticActive = !state.opticActive;
});

window.addEventListener("mouseup", ev => {
  if (ev.button === 0) state.mouseDown = false;
});

window.addEventListener("contextmenu", ev => ev.preventDefault());

window.addEventListener("mousemove", ev => {
  if (document.pointerLockElement !== canvas) return;
  const sens = (state.opticActive || state.binocularsActive) ? 0.0011 : 0.0024;
  if (state.binocularsActive) {
    state.binoYaw += ev.movementX * sens;
    state.binoPitch = Math.max(-0.22, Math.min(0.45, state.binoPitch - ev.movementY * sens));
  } else {
    state.aimYaw += ev.movementX * sens;
    state.aimPitch = Math.max(-0.18, Math.min(0.4, state.aimPitch - ev.movementY * sens));
  }
});

window.addEventListener("resize", () => {
  camera.aspect = window.innerWidth / window.innerHeight;
  camera.updateProjectionMatrix();
  renderer.setSize(window.innerWidth, window.innerHeight);
});

// 30Hz sunucuya kontrol gönderimi
setInterval(() => {
  if (!state.ws || state.ws.readyState !== WebSocket.OPEN || !state.playerId) return;
  const throttle = (state.keys.has("KeyW") ? 1 : 0) - (state.keys.has("KeyS") ? 1 : 0);
  const steer = (state.keys.has("KeyD") ? 1 : 0) - (state.keys.has("KeyA") ? 1 : 0);
  state.ws.send(JSON.stringify({
    type: "control",
    throttle,
    steer,
    aimYaw: state.aimYaw,
    aimPitch: state.aimPitch,
    fire: state.mouseDown || state.keys.has("Space"),
    ammoIndex: state.selectedAmmoIndex,
    repair: state.keys.has("KeyR"),
    extinguish: state.keys.has("KeyF"),
    recover: state.keys.has("KeyR"),
    smoke: state.keys.has("KeyG"),
    smokeBarrage: state.smokeBarrageQueued,
    coaxFire: state.keys.has("KeyE"),
    launchDrone: state.launchDroneQueued
  }));
  state.launchDroneQueued = false;
  state.smokeBarrageQueued = false;
}, 33);

// --- HUD, Mini Harita ve Render Döngüsü ---
function updateHUD(snap) {
  if (!snap) return;

  if (snap.weather) {
    scene.fog.density = snap.weather.fogDensity ?? 0.0022;
    const preset = snap.weather.preset ?? "clear";
    if (preset === "sandstorm") {
      scene.background.setHex(0xb89668);
      scene.fog.color.setHex(0xb89668);
      sunLight.intensity = 1.05;
      sunLight.color.setHex(0xffe0b2);
      hemiLight.intensity = 0.65;
      if (Math.random() < 0.7) {
        spawnBurst({
          x: camera.position.x + (Math.random() - 0.5) * 80,
          y: 2 + Math.random() * 6,
          z: camera.position.z + (Math.random() - 0.5) * 80
        }, 0xc8a46e, 2, 7);
      }
    } else if (preset === "night_combat") {
      scene.background.setHex(0x0b1220);
      scene.fog.color.setHex(0x0b1220);
      sunLight.intensity = 0.32;
      sunLight.color.setHex(0x88aadd);
      hemiLight.intensity = 0.28;
    } else if (preset === "heavy_fog") {
      scene.background.setHex(0x8c9aa8);
      scene.fog.color.setHex(0x8c9aa8);
      sunLight.intensity = 0.85;
      sunLight.color.setHex(0xe6eef5);
      hemiLight.intensity = 0.7;
    } else {
      scene.background.setHex(0x6e859c);
      scene.fog.color.setHex(0x6e859c);
      sunLight.intensity = 1.35;
      sunLight.color.setHex(0xfff4e0);
      hemiLight.intensity = 0.75;
    }
    const wEl = document.getElementById("wind-readout");
    if (wEl) wEl.textContent = `WIND ${snap.weather.windSpeedMps}m/s · ${snap.weather.visibilityM}m`;
  }

  const maxTickets = state.catalog.map?.matchRules?.maxTickets ?? 1000;
  document.getElementById("tickets-allies-val").textContent = snap.tickets.allies;
  document.getElementById("tickets-axis-val").textContent = snap.tickets.axis;
  document.getElementById("tickets-allies-bar").style.width = `${(snap.tickets.allies / maxTickets) * 100}%`;
  document.getElementById("tickets-axis-bar").style.width = `${(snap.tickets.axis / maxTickets) * 100}%`;

  const remainingSec = Math.max(0, (state.catalog.map?.matchRules?.maxMatchSeconds ?? 600) - snap.matchTime);
  const mins = String(Math.floor(remainingSec / 60)).padStart(2, "0");
  const secs = String(Math.floor(remainingSec % 60)).padStart(2, "0");
  document.getElementById("match-timer").textContent = `${mins}:${secs}`;

  const zonesEl = document.getElementById("zones-strip");
  zonesEl.innerHTML = "";
  for (const cp of snap.capturePoints ?? []) {
    const b = document.createElement("div");
    b.className = `zone-badge ${cp.owner ?? ""}`;
    b.textContent = cp.label ?? "Z";
    zonesEl.appendChild(b);

    const zoneObj = state.zoneRings.get(cp.id);
    if (zoneObj) {
      const hex = cp.owner === "allies" ? 0x3b9eff : cp.owner === "axis" ? 0xff574d : 0xf5b041;
      zoneObj.ring.material.color.setHex(hex);
      zoneObj.beacon.material.color.setHex(hex);
    }
  }

  const kf = document.getElementById("kill-feed");
  kf.replaceChildren();
  for (const item of (snap.killFeed ?? []).slice(0, 5)) {
    const row = document.createElement("div");
    row.className = "kill-item";
    const kSpan = document.createElement("span");
    kSpan.className = item.killerTeam === "axis" ? "axis-text" : "allies-text";
    kSpan.textContent = item.killerName ?? "";
    const wSpan = document.createElement("span");
    wSpan.textContent = `[${item.weapon ?? ""}]`;
    const tSpan = document.createElement("span");
    tSpan.className = item.targetTeam === "axis" ? "axis-text" : "allies-text";
    tSpan.textContent = item.targetName ?? "";
    row.append(kSpan, wSpan, tSpan);
    kf.appendChild(row);
  }

  const me = snap.vehicles.find(v => v.id === state.playerId);
  if (me) {
    const compEl = document.getElementById("compass-heading");
    if (compEl) {
      let deg = Math.round(((me.turretYaw * 180) / Math.PI) % 360);
      if (deg < 0) deg += 360;
      const dirs = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"];
      const cardinal = dirs[Math.round(deg / 45) % 8];
      compEl.textContent = `HDG ${String(deg).padStart(3, "0")}° ${cardinal}`;
    }
    audio.updateEngine(me.speed ?? 0, me.alive);
    document.getElementById("hud-speed").textContent = Math.round(Math.abs(me.speed) * 3.6);
    document.getElementById("hud-vehicle-name").textContent = `${me.name} [${me.recoveryState ?? "OPERATIONAL"}]`;

    // Zırh Açılandırma (Side-Scraping / Diamond Angle) Göstergesi (PE §4)
    const angleEl = document.getElementById("angle-gauge");
    if (angleEl) {
      let relAngle = Math.abs((me.turretYaw - me.yaw) * 180 / Math.PI) % 360;
      if (relAngle > 180) relAngle = 360 - relAngle;
      if (relAngle > 90) relAngle = 180 - relAngle;
      const tpl = state.catalog.vehicles.find(v => v.name === me.name);
      const baseFront = tpl?.armor?.["hull-front"] ?? 60;
      const effFront = Math.round(baseFront / Math.max(0.25, Math.cos(relAngle * Math.PI / 180)));
      const optimal = relAngle >= 25 && relAngle <= 48;
      angleEl.textContent = `AÇI: ${Math.round(relAngle)}° · ÖN ZIRH: ~${effFront} mm${optimal ? " [OPTİMAL]" : ""}`;
      angleEl.className = `angle-gauge ${optimal ? "optimal" : ""}`;
    }
    const wasHidden = document.getElementById("respawn-overlay").classList.contains("hidden");
    document.getElementById("respawn-overlay").classList.toggle("hidden", me.alive);
    document.getElementById("respawn-timer").textContent = me.respawnTimer.toFixed(1);
    if (!me.alive && wasHidden) {
      document.exitPointerLock?.();
      const lineupEl = document.getElementById("respawn-lineup");
      if (lineupEl) {
        const eraVehicles = state.catalog.vehicles.filter(v => (v.period ?? "WWII") === state.selectedEra);
        lineupEl.innerHTML = "";
        for (const v of eraVehicles) {
          const btn = document.createElement("button");
          btn.type = "button";
          btn.className = `lineup-btn ${v.name === me.name ? "selected" : ""}`;
          btn.textContent = v.name;
          btn.addEventListener("click", () => {
            lineupEl.querySelectorAll(".lineup-btn").forEach(b => b.classList.remove("selected"));
            btn.classList.add("selected");
            state.ws?.send(JSON.stringify({ type: "select_respawn", vehicleTemplateId: v.id }));
          });
          lineupEl.appendChild(btn);
        }
      }
    }
    const aarEl = document.getElementById("aar-xray");
    if (!me.alive && aarEl) {
      aarEl.replaceChildren();
      const history = me.hitHistory ?? [];
      if (history.length === 0) {
        const emptyRow = document.createElement("div");
        emptyRow.className = "aar-row";
        emptyRow.textContent = "İsabet kaydı yok.";
        aarEl.appendChild(emptyRow);
      } else {
        for (const h of history) {
          const row = document.createElement("div");
          row.className = "aar-row";
          const outcome = h.penetrated ? "DELİŞ" : h.ricochet ? "SEKME" : "DURDURULDU";
          row.textContent = `${h.shooterName ?? ""} [${h.ammoName ?? ""}] -> ${h.hitLocation ?? ""} (${h.impactAngle ?? 0}°) | ${outcome} (${h.effectivePenetration ?? 0}mm vs ${h.effectiveArmor ?? 0}mm)`;
          aarEl.appendChild(row);
        }
      }
    }

    const reloadPct = me.reloadSeconds > 0 ? Math.max(0, Math.min(100, (1 - me.reloadTimer / me.reloadSeconds) * 100)) : 100;
    document.getElementById("reload-fill").style.width = `${reloadPct}%`;
    const retRel = document.getElementById("reticle-reload");
    retRel.textContent = me.reloadTimer > 0 ? `${me.reloadTimer.toFixed(1)}s` : "READY";
    retRel.style.color = me.reloadTimer > 0 ? "var(--amber)" : "var(--ok)";
    updateReticlePenetration(me, snap);

    const modGrid = document.getElementById("module-grid");
    modGrid.innerHTML = "";
    for (const [k, mod] of Object.entries(me.modules ?? {})) {
      const chip = document.createElement("div");
      chip.className = `mod-chip ${mod.state}`;
      chip.textContent = k.replace("hull-", "H:").replace("turret-", "T:").replace("crew_", "C:");
      modGrid.appendChild(chip);
    }

    const capStrip = document.getElementById("capability-strip");
    if (capStrip) {
      const caps = me.capabilities ?? [];
      const opticsDestroyed = me.modules?.optics?.state === "destroyed";
      const slots = [
        { key: "STAB_2AXIS", label: "STAB" },
        { key: "LRF", label: opticsDestroyed ? "LRF:DMG" : "LRF", damaged: opticsDestroyed },
        { key: "FLIR_THERMAL", label: opticsDestroyed ? "FLIR:DMG" : "FLIR [C]", damaged: opticsDestroyed, active: state.flirActive },
        { key: "APS_HARD", label: `APS:${me.apsReadyCharges ?? 0}` }
      ];
      capStrip.innerHTML = slots.map(s => {
        const has = caps.includes(s.key)
          || (s.key === "APS_HARD" && caps.includes("APS_HARDKILL"))
          || (s.key === "FLIR_THERMAL" && caps.includes("OPTICS_THERMAL"));
        const cls = !has ? "unavailable" : s.damaged ? "damaged" : s.active ? "active" : "";
        return `<div class="cap-slot ${cls}">${s.label}</div>`;
      }).join("");
    }

    const ammoSlots = document.getElementById("ammo-slots");
    ammoSlots.replaceChildren();
    const activeAmmoIdx = me.selectedAmmoIndex ?? state.selectedAmmoIndex ?? 0;
    getVehicleAmmoLoadout(me).forEach((slot, idx) => {
      const ammoMeta = state.catalog.ammunition.find(a => a.id === slot.ammunitionId);
      const div = document.createElement("div");
      div.className = `ammo-slot ${idx === activeAmmoIdx ? "active" : ""}`;
      const labelSpan = document.createElement("span");
      const kbd = document.createElement("kbd");
      kbd.textContent = String(idx + 1);
      labelSpan.append(kbd, document.createTextNode(ammoMeta?.name ?? slot.ammunitionId ?? ""));
      const countStrong = document.createElement("strong");
      countStrong.textContent = String(me.ammoCounts?.[slot.ammunitionId] ?? 0);
      div.append(labelSpan, countStrong);
      ammoSlots.appendChild(div);
    });

    const alerts = document.getElementById("action-alerts");
    alerts.replaceChildren();
    const pushAlert = (text, borderColor = "", textColor = "") => {
      const pill = document.createElement("div");
      pill.className = "alert-pill";
      if (borderColor) pill.style.borderColor = borderColor;
      if (textColor) pill.style.color = textColor;
      pill.textContent = text;
      alerts.appendChild(pill);
    };
    if (me.fireTicks > 0) {
      pushAlert(`YANGIN! [F] SÖNDÜR (${me.extinguisherCharges})`);
    }
    if (me.hullDown) {
      pushAlert("GÖVDE SİPERİ (+%20 KULE)", "var(--ok)", "#a7f3d0");
    }
    if (me.class === "spg" && (me.smokeBarrageCharges ?? 0) > 0) {
      pushAlert(`[B] SİS TOPÇUSU (${me.smokeBarrageCharges})`, "#56B4E9", "#d4ebff");
    }
    if (me.spawnProtectionTimer > 0) {
      pushAlert(`DOĞUŞ KORUMASI (${me.spawnProtectionTimer}s)`, "var(--allies)", "#d4ebff");
    }
    if (me.cookOffTimer > 0) {
      pushAlert("MÜHİMMAT PİŞMESİ!");
    }
    if (me.lwrWarning) {
      pushAlert("LWR: İHA İŞARETLEMESİ!");
    }
    if (me.recoveryState === "CRITICAL_DISABLED") {
      pushAlert("KRİTİK FELÇ! [R] KURTARMA BAŞLAT");
    } else if (me.recoveryState === "RECOVERY_IN_PROGRESS") {
      pushAlert("KURTARMA SÜRÜYOR...");
    }
  }

  if (snap.matchState === "finished") {
    document.exitPointerLock?.();
    const endEl = document.getElementById("match-end");
    endEl.classList.remove("hidden");
    document.getElementById("match-end-title").textContent =
      snap.winner === me?.team ? "ZAFER (VICTORY)" : snap.winner === "draw" ? "BERABERE" : "YENİLGİ (DEFEAT)";
    document.getElementById("match-end-sub").textContent = `Allies ${snap.tickets.allies} — Axis ${snap.tickets.axis}`;
    const statsEl = document.getElementById("match-end-stats");
    if (statsEl && me?.stats) {
      const st = me.stats;
      const acc = st.shotsFired > 0 ? Math.round((st.hits / st.shotsFired) * 100) : 0;
      const penPct = st.hits > 0 ? Math.round((st.penetrations / st.hits) * 100) : 0;
      const mvp = [...(snap.vehicles ?? [])].sort((a, b) => (b.score ?? 0) - (a.score ?? 0))[0];
      statsEl.replaceChildren();
      const boxes = [
        ["İsabet", `${acc}% (${st.hits}/${st.shotsFired})`],
        ["Deliş", `${penPct}% (${st.penetrations})`],
        ["Zırh Duvarı", String(st.armorBlocked)],
        ["K/D", `${me.kills}/${me.deaths}`],
        ["Puan", String(me.score)],
        ["MVP", mvp?.playerName ?? "-"]
      ];
      for (const [label, val] of boxes) {
        const box = document.createElement("div");
        box.className = "stat-box";
        const sp = document.createElement("span");
        sp.textContent = label;
        const stEl = document.createElement("strong");
        stEl.textContent = val;
        box.append(sp, stEl);
        statsEl.appendChild(box);
      }
    }
    const hashEl = document.getElementById("match-end-hash");
    if (hashEl) hashEl.textContent = `SHA-256 Chain: ${snap.replayHash ?? "verified"}`;
  }

  renderMinimap(snap, me);
  renderScoreboard(snap);
}

function getVehicleAmmoLoadout(v) {
  if (Array.isArray(v?.ammoLoadout) && v.ammoLoadout.length > 0) return v.ammoLoadout;
  const tpl = state.catalog?.vehicles?.find(t => t.id === v?.templateId || t.name === v?.name);
  if (Array.isArray(tpl?.ammoLoadout) && tpl.ammoLoadout.length > 0) return tpl.ammoLoadout;
  return Object.keys(v?.ammoCounts ?? {}).map(id => ({ ammunitionId: id, count: v.ammoCounts[id] }));
}

function updateReticlePenetration(me, snap) {
  const penEl = document.getElementById("reticle-pen");
  if (!penEl) return;
  const dirX = Math.cos(state.aimYaw);
  const dirZ = Math.sin(state.aimYaw);
  let best = null;
  let bestDist = Infinity;
  for (const v of snap.vehicles ?? []) {
    if (!v.alive || v.team === me.team) continue;
    const dx = v.position.x - me.position.x;
    const dz = v.position.z - me.position.z;
    const dist = Math.hypot(dx, dz);
    if (dist > 800 || dist < 1) continue;
    const dot = (dx * dirX + dz * dirZ) / dist;
    if (dot > 0.94 && dist < bestDist) {
      bestDist = dist;
      best = v;
    }
  }
  if (!best) {
    penEl.textContent = "";
    return;
  }
  const activeAmmoIdx = me.selectedAmmoIndex ?? state.selectedAmmoIndex ?? 0;
  const slot = getVehicleAmmoLoadout(me)[activeAmmoIdx];
  const ammo = state.catalog.ammunition.find(a => a.id === slot?.ammunitionId);
  if (!ammo) {
    penEl.textContent = "";
    return;
  }
  const speed = Math.max(120, (ammo.muzzleVelocity ?? 800) * Math.exp(-0.00045 * bestDist));
  let penMm = ammo.normalizedPenetration ?? 100;
  if (browserWasm) {
    if (ammo.penetrator_type === "APFSDS" && ammo.length_mm && ammo.diameter) {
      penMm = browserWasm.lanz_odermatt_penetration(ammo.length_mm, ammo.diameter, ammo.density_kgm3 ?? 17500, speed, 0, ammo.material === "du" ? 1 : 0);
    } else if (ammo.diameter && ammo.mass_kg) {
      penMm = browserWasm.de_marre_penetration(ammo.diameter, ammo.mass_kg, speed, 2000);
    }
  }
  const tpl = state.catalog.vehicles.find(t => t.id === best.id || best.name === t.name);
  const armorMm = tpl?.armor?.["hull-front"] ?? 100;
  const ratio = penMm / Math.max(1, armorMm);
  if (ratio >= 1.15) {
    penEl.textContent = `DELER ${Math.round(penMm)}mm / ${armorMm}mm`;
    penEl.style.color = "var(--ok)";
  } else if (ratio >= 0.85) {
    penEl.textContent = `RİSKLİ ${Math.round(penMm)}mm / ${armorMm}mm`;
    penEl.style.color = "var(--amber)";
  } else {
    penEl.textContent = `ZIRH ${Math.round(penMm)}mm / ${armorMm}mm`;
    penEl.style.color = "#ef4444";
  }
}

function renderMinimap(snap, me) {
  const mm = document.getElementById("minimap");
  const ctx = mm.getContext("2d");
  const size = mm.width;
  const mapW = state.catalog.map?.size?.width ?? 600;
  const toCanvas = (x, z) => ({
    x: (x / mapW + 0.5) * size,
    y: (z / mapW + 0.5) * size
  });

  ctx.clearRect(0, 0, size, size);
  ctx.fillStyle = "#10161f";
  ctx.fillRect(0, 0, size, size);

  // 8x8 Taktik Izgara (A1-H8)
  const cell = size / 8;
  ctx.strokeStyle = "rgba(255, 255, 255, 0.08)";
  ctx.lineWidth = 1;
  ctx.font = "9px monospace";
  ctx.fillStyle = "rgba(216, 225, 236, 0.45)";
  for (let i = 0; i < 8; i++) {
    const pos = i * cell;
    if (i > 0) {
      ctx.beginPath();
      ctx.moveTo(pos, 0);
      ctx.lineTo(pos, size);
      ctx.moveTo(0, pos);
      ctx.lineTo(size, pos);
      ctx.stroke();
    }
    ctx.fillText("ABCDEFGH"[i], pos + 3, 10);
    if (i > 0) ctx.fillText(String(i + 1), 2, pos + 10);
  }
  ctx.fillText("1", 2, 18);

  if (me?.alive) {
    const mp = toCanvas(me.position.x, me.position.z);
    const yaw = me.turretYaw ?? 0;
    ctx.fillStyle = "rgba(245, 176, 65, 0.16)";
    ctx.beginPath();
    ctx.moveTo(mp.x, mp.y);
    ctx.arc(mp.x, mp.y, Math.max(18, size * 0.22), yaw - 0.28, yaw + 0.28);
    ctx.closePath();
    ctx.fill();
  }

  ctx.fillStyle = "#333d4b";
  for (const obs of state.catalog.map?.obstacles ?? []) {
    const p = toCanvas(obs.position.x, obs.position.z);
    const w = Math.max(3, (obs.size.x / mapW) * size);
    const h = Math.max(3, (obs.size.z / mapW) * size);
    ctx.fillRect(p.x - w * 0.5, p.y - h * 0.5, w, h);
  }

  for (const cp of snap.capturePoints ?? []) {
    const p = toCanvas(cp.position.x, cp.position.z);
    ctx.strokeStyle = cp.owner === "allies" ? "#3b9eff" : cp.owner === "axis" ? "#ff574d" : "#f5b041";
    ctx.lineWidth = 1.5;
    ctx.beginPath();
    ctx.arc(p.x, p.y, Math.max(6, (cp.radius / mapW) * size), 0, Math.PI * 2);
    ctx.stroke();
  }

  for (const v of snap.vehicles ?? []) {
    if (!v.alive) continue;
    const p = toCanvas(v.position.x, v.position.z);
    const isSquadmate = me?.squadId && v.squadId === me.squadId && v.id !== me.id;
    ctx.fillStyle = v.id === me?.id ? "#f5b041" : isSquadmate ? "#E69F00" : v.team === "allies" ? "#3b9eff" : "#ff574d";
    ctx.beginPath();
    ctx.arc(p.x, p.y, v.id === me?.id ? 4 : 3, 0, Math.PI * 2);
    ctx.fill();
  }

  for (const ping of snap.pings ?? []) {
    const p = toCanvas(ping.position.x, ping.position.z);
    ctx.strokeStyle = ping.kind === "enemy_armor" ? "#ff574d" : "#f0e442";
    ctx.lineWidth = 1.5;
    ctx.beginPath();
    ctx.arc(p.x, p.y, 5, 0, Math.PI * 2);
    ctx.stroke();
  }

  for (const cb of snap.counterBattery ?? []) {
    const p = toCanvas(cb.position.x, cb.position.z);
    ctx.strokeStyle = "#cc79a7";
    ctx.lineWidth = 1.2;
    ctx.beginPath();
    ctx.arc(p.x, p.y, Math.max(4, (cb.radius / mapW) * size), 0, Math.PI * 2);
    ctx.stroke();
  }

  for (const d of snap.drones ?? []) {
    const p = toCanvas(d.position.x, d.position.z);
    ctx.fillStyle = d.jammed ? "#8b9bb0" : d.team === "allies" ? "#56B4E9" : "#D55E00";
    ctx.fillRect(p.x - 2, p.y - 2, 4, 4);
  }
}

function renderScoreboard(snap) {
  const alliesTbl = document.getElementById("score-allies");
  const axisTbl = document.getElementById("score-axis");
  const buildHeader = () => {
    const tr = document.createElement("tr");
    for (const h of ["Komutan", "Araç", "K", "D", "Puan"]) {
      const th = document.createElement("th");
      th.textContent = h;
      tr.appendChild(th);
    }
    return tr;
  };
  alliesTbl.replaceChildren(buildHeader());
  axisTbl.replaceChildren(buildHeader());

  for (const v of [...(snap.vehicles ?? [])].sort((a, b) => b.score - a.score)) {
    const tr = document.createElement("tr");
    for (const cell of [v.playerName ?? "", v.name ?? "", String(v.kills ?? 0), String(v.deaths ?? 0), String(v.score ?? 0)]) {
      const td = document.createElement("td");
      td.textContent = cell;
      tr.appendChild(td);
    }
    if (v.team === "allies") alliesTbl.appendChild(tr);
    else axisTbl.appendChild(tr);
  }
}

document.getElementById("minimap")?.addEventListener("click", ev => {
  const me = state.snapshot?.vehicles?.find(v => v.id === state.playerId);
  if (!me) return;
  const rect = ev.currentTarget.getBoundingClientRect();
  const mapW = state.catalog.map?.size?.width ?? 600;
  const worldX = ((ev.clientX - rect.left) / rect.width - 0.5) * mapW;
  const worldZ = ((ev.clientY - rect.top) / rect.height - 0.5) * mapW;
  if (me.class === "spg") {
    const dx = worldX - me.position.x;
    const dz = worldZ - me.position.z;
    const dist = Math.hypot(dx, dz);
    state.aimYaw = Math.atan2(dz, dx);
    const v0 = 472;
    const ratio = Math.min(0.95, (9.81 * dist) / (v0 * v0));
    state.aimPitch = Math.min(0.75, 0.5 * Math.asin(ratio) + 0.36);
    showHitBanner(`SPG ÇÖZÜMÜ: ${Math.round(dist)}m`, "ok");
  } else {
    state.ws?.send(JSON.stringify({ type: "ping", position: { x: worldX, y: 0, z: worldZ }, kind: "waypoint" }));
    audio.playRadioPing();
  }
});

let lastFrame = performance.now();
let fpsFrames = 0;
let fpsLastTime = performance.now();
function animate(now) {
  requestAnimationFrame(animate);
  const dt = Math.min(0.05, (now - lastFrame) / 1000);
  lastFrame = now;

  fpsFrames += 1;
  if (now - fpsLastTime >= 1000) {
    const fps = Math.round((fpsFrames * 1000) / (now - fpsLastTime));
    const netEl = document.getElementById("net-status");
    if (netEl) netEl.textContent = `${fps} FPS · 30Hz AUTH`;
    fpsFrames = 0;
    fpsLastTime = now;
  }

  const snap = state.snapshot;
  if (snap) {
    const activeIds = new Set();
    for (const v of snap.vehicles) {
      activeIds.add(v.id);
      let entry = state.tankMeshes.get(v.id);
      if (!entry) {
        entry = createTankMesh(v);
        state.tankMeshes.set(v.id, entry);
      }
      entry.root.visible = true;
      entry.root.position.set(v.position.x, v.position.y ?? 0, v.position.z);
      entry.root.rotation.y = -v.yaw;
      // Süspansiyon ve hızlanma eğimi (pitch bounce)
      const targetPitch = Math.max(-0.04, Math.min(0.04, (v.speed ?? 0) * -0.002));
      entry.root.rotation.z += (targetPitch - entry.root.rotation.z) * 0.15;
      entry.turretPivot.rotation.y = -(v.turretYaw - v.yaw);
      entry.gunPivot.rotation.z = v.gunPitch;
      if (entry.recoilOffset > 0) {
        entry.recoilOffset = Math.max(0, entry.recoilOffset - dt * 2.4);
        entry.barrel.position.x = entry.barrelRestX - entry.recoilOffset;
      }
      if (!v.alive) {
        entry.hullMat.color.setHex(0x1f1d1b);
        entry.hullMat.emissive.setHex(0x000000);
        entry.hullMat.emissiveIntensity = 0;
        if (Math.random() < 0.2) {
          spawnBurst({ x: v.position.x, y: 1.6, z: v.position.z }, 0x2b2927, 1, 3.0);
        }
      } else {
        const stdCamo = document.getElementById("set-std-camo")?.checked;
    const desiredHex = (!stdCamo && v.camoHex) ? Number.parseInt(v.camoHex.slice(1), 16) : entry.baseColor;
    entry.hullMat.color.setHex(desiredHex);
        if (Math.abs(v.speed ?? 0) > 4.5 && Math.random() < 0.25) {
          spawnBurst({ x: v.position.x, y: 0.2, z: v.position.z }, 0x6f6759, 1, 2.5);
        }
        if ((v.fireTicks ?? 0) > 0) {
          if (Math.random() < 0.65) {
            spawnBurst({ x: v.position.x, y: 1.45, z: v.position.z }, Math.random() < 0.5 ? 0xff5511 : 0xffaa22, 2, 5.5);
          }
          if (Math.random() < 0.35) {
            spawnBurst({ x: v.position.x, y: 1.85, z: v.position.z }, 0x262422, 1, 3.2);
          }
        }
        if (state.flirActive) {
          entry.hullMat.emissive.setHex(0xddeeff);
          entry.hullMat.emissiveIntensity = 0.75;
        } else if ((v.fireTicks ?? 0) > 0) {
          entry.hullMat.emissive.setHex(0xff4400);
          entry.hullMat.emissiveIntensity = 0.25 + Math.sin(performance.now() * 0.02) * 0.15;
        } else {
          entry.hullMat.emissive.setHex(0x000000);
          entry.hullMat.emissiveIntensity = 0;
        }
      }
    }
    for (const [id, entry] of state.tankMeshes.entries()) {
      if (!activeIds.has(id)) {
        scene.remove(entry.root);
        state.tankMeshes.delete(id);
      }
    }

    const activeProj = new Set();
    for (const p of snap.projectiles ?? []) {
      activeProj.add(p.id);
      let mesh = state.projMeshes.get(p.id);
      if (!mesh) {
        const streakGeo = new THREE.CylinderGeometry(0.08, 0.08, 3.2, 6);
        streakGeo.rotateX(Math.PI / 2);
        mesh = new THREE.Mesh(
          streakGeo,
          new THREE.MeshBasicMaterial({ color: p.tracerColor ?? "#ffaa33" })
        );
        scene.add(mesh);
        state.projMeshes.set(p.id, mesh);
      }
      mesh.position.set(p.position.x, p.position.y, p.position.z);
      mesh.lookAt(p.position.x + p.velocity.x, p.position.y + p.velocity.y, p.position.z + p.velocity.z);
      if (p.shooterId !== state.playerId && !state.crackedProjectiles.has(p.id)) {
        const pSpeed = Math.hypot(p.velocity.x, p.velocity.y, p.velocity.z);
        const camDist = Math.hypot(p.position.x - camera.position.x, p.position.z - camera.position.z);
        if (pSpeed > SPEED_OF_SOUND && camDist < 22) {
          state.crackedProjectiles.add(p.id);
          audio.playMachCrack();
        }
      }
    }
    for (const [id, mesh] of state.projMeshes.entries()) {
      if (!activeProj.has(id)) {
        scene.remove(mesh);
        state.projMeshes.delete(id);
      }
    }

    const activeSmoke = new Set();
    for (const s of snap.smokeClouds ?? []) {
      activeSmoke.add(s.id);
      let mesh = state.smokeMeshes.get(s.id);
      if (!mesh) {
        mesh = new THREE.Mesh(
          new THREE.SphereGeometry(s.radius, 12, 10),
          new THREE.MeshStandardMaterial({ color: 0xc8d0d8, transparent: true, opacity: 0.65, roughness: 1 })
        );
        scene.add(mesh);
        state.smokeMeshes.set(s.id, mesh);
      }
      mesh.position.set(s.position.x, 3.0, s.position.z);
    }
    for (const [id, mesh] of state.smokeMeshes.entries()) {
      if (!activeSmoke.has(id)) {
        scene.remove(mesh);
        state.smokeMeshes.delete(id);
      }
    }

    // KMT/SPG 3B balistik atış yayı önizlemesi
    if (!state.spgArcLine) {
      const arcGeo = new THREE.BufferGeometry();
      arcGeo.setAttribute("position", new THREE.BufferAttribute(new Float32Array(24 * 3), 3));
      state.spgArcLine = new THREE.Line(
        arcGeo,
        new THREE.LineBasicMaterial({ color: 0x56b4e9, transparent: true, opacity: 0.72 })
      );
      state.spgArcLine.frustumCulled = false;
      scene.add(state.spgArcLine);
    }
    if (me?.alive && me.class === "spg") {
      const activeAmmoIdx = me.selectedAmmoIndex ?? state.selectedAmmoIndex ?? 0;
      const slot = getVehicleAmmoLoadout(me)[activeAmmoIdx];
      const ammo = state.catalog.ammunition.find(a => a.id === slot?.ammunitionId);
      const v0 = ammo?.muzzleVelocity ?? 420;
      const cosP = Math.cos(me.gunPitch ?? 0.2);
      const sinP = Math.sin(me.gunPitch ?? 0.2);
      const vx = Math.cos(me.turretYaw ?? 0) * cosP * v0;
      const vy = sinP * v0;
      const vz = Math.sin(me.turretYaw ?? 0) * cosP * v0;
      const posAttr = state.spgArcLine.geometry.getAttribute("position");
      const totalT = Math.max(0.6, Math.min(5.0, (vy + Math.sqrt(Math.max(0, vy * vy + 2 * 9.81 * 2.2))) / 9.81));
      for (let i = 0; i < 24; i++) {
        const t = (i / 23) * totalT;
        posAttr.setXYZ(i, me.position.x + vx * t, Math.max(0.1, 2.2 + vy * t - 0.5 * 9.81 * t * t), me.position.z + vz * t);
      }
      posAttr.needsUpdate = true;
      state.spgArcLine.visible = true;
    } else {
      state.spgArcLine.visible = false;
    }

    const activePings = new Set();
    for (const ping of snap.pings ?? []) {
      activePings.add(ping.id);
      let mesh = state.pingMeshes.get(ping.id);
      if (!mesh) {
        mesh = new THREE.Mesh(
          new THREE.ConeGeometry(0.9, 3.2, 6),
          new THREE.MeshBasicMaterial({ color: ping.kind === "enemy_armor" ? 0xff574d : 0xf0e442 })
        );
        mesh.rotation.x = Math.PI;
        scene.add(mesh);
        state.pingMeshes.set(ping.id, mesh);
      }
      mesh.position.set(ping.position.x, 6.5 + Math.sin(now * 0.006) * 0.8, ping.position.z);
    }
    for (const [id, mesh] of state.pingMeshes.entries()) {
      if (!activePings.has(id)) {
        scene.remove(mesh);
        state.pingMeshes.delete(id);
      }
    }

    const activeCraters = new Set();
    for (const c of snap.craters ?? []) {
      activeCraters.add(c.id);
      if (!state.craterMeshes.has(c.id)) {
        const ringGeo = new THREE.CircleGeometry(c.radius, 12);
        ringGeo.rotateX(-Math.PI / 2);
        const mesh = new THREE.Mesh(
          ringGeo,
          new THREE.MeshBasicMaterial({ color: 0x1e1a16, transparent: true, opacity: 0.78 })
        );
        mesh.position.set(c.position.x, 0.04, c.position.z);
        scene.add(mesh);
        state.craterMeshes.set(c.id, mesh);
      }
    }
    for (const [id, mesh] of state.craterMeshes.entries()) {
      if (!activeCraters.has(id)) {
        scene.remove(mesh);
        state.craterMeshes.delete(id);
      }
    }

    const activeDrones = new Set();
    for (const d of snap.drones ?? []) {
      activeDrones.add(d.id);
      let mesh = state.droneMeshes.get(d.id);
      if (!mesh) {
        mesh = new THREE.Mesh(
          new THREE.BoxGeometry(1.8, 0.35, 1.8),
          new THREE.MeshBasicMaterial({ color: d.team === "allies" ? 0x56b4e9 : 0xff574d })
        );
        scene.add(mesh);
        state.droneMeshes.set(d.id, mesh);
      }
      mesh.position.set(d.position.x, d.position.y, d.position.z);
      mesh.rotation.y = -d.yaw;
    }
    for (const [id, mesh] of state.droneMeshes.entries()) {
      if (!activeDrones.has(id)) {
        scene.remove(mesh);
        state.droneMeshes.delete(id);
      }
    }

    const me = snap.vehicles.find(v => v.id === state.playerId);
    if (me) {
      const zoomEl = document.getElementById("optic-zoom");
      if (zoomEl) {
        const hasStab = me.capabilities?.includes("STAB_2AXIS");
        const stabText = hasStab ? "STAB: ON" : Math.abs(me.speed ?? 0) > 2.5 ? "UNSTAB: MOVE" : "STAB: NONE";
        zoomEl.textContent = `${state.binocularsActive ? "BINO 6.0x" : "OPTIC 3.5x"} · ${stabText}`;
      }
      const showOverlay = state.opticActive || state.binocularsActive;
      document.getElementById("optic-overlay").classList.toggle("hidden", !showOverlay);
      document.getElementById("reticle").classList.toggle("hidden", showOverlay);

      state.recoilKick = Math.max(0, state.recoilKick - dt * 5.0);
      const targetFov = state.binocularsActive ? 16 : state.opticActive ? 22 : 62;
      camera.fov += (targetFov - camera.fov) * 0.2;
      camera.updateProjectionMatrix();

      const viewYaw = state.binocularsActive ? state.binoYaw : state.aimYaw;
      const viewPitch = state.binocularsActive ? state.binoPitch : state.aimPitch;
      const lookDir = new THREE.Vector3(
        Math.cos(viewYaw) * Math.cos(viewPitch),
        Math.sin(viewPitch),
        Math.sin(viewYaw) * Math.cos(viewPitch)
      );

      const myDrone = state.droneCamActive
        ? (snap.drones ?? []).find(d => d.ownerId === me.id && !d.jammed)
        : null;
      if (myDrone) {
        const droneYaw = Number.isFinite(myDrone.yaw) ? myDrone.yaw : (me.turretYaw ?? 0);
        camera.position.set(myDrone.position.x, myDrone.position.y - 1.5, myDrone.position.z);
        camera.lookAt(
          myDrone.position.x + Math.cos(droneYaw) * 45,
          0,
          myDrone.position.z + Math.sin(droneYaw) * 45
        );
      } else if (state.binocularsActive) {
        const cupolaPos = new THREE.Vector3(me.position.x, (me.position.y ?? 0) + 3.6, me.position.z);
        camera.position.copy(cupolaPos);
        camera.lookAt(cupolaPos.clone().addScaledVector(lookDir, 60));
      } else if (state.opticActive) {
        const gunPos = new THREE.Vector3(me.position.x, (me.position.y ?? 0) + 2.5, me.position.z);
        gunPos.addScaledVector(lookDir, 2.2 - state.recoilKick * 0.25);
        camera.position.copy(gunPos);
        camera.lookAt(gunPos.clone().addScaledVector(lookDir, 60));
      } else {
        const camPos = new THREE.Vector3(me.position.x, (me.position.y ?? 0) + 5.2, me.position.z);
        camPos.addScaledVector(lookDir, -13.5 - state.recoilKick * 0.5);
        camera.position.lerp(camPos, 0.25);
        const target = new THREE.Vector3(me.position.x, (me.position.y ?? 0) + 2.4, me.position.z).addScaledVector(lookDir, 30);
        camera.lookAt(target);
      }
    }

    updateHUD(snap);
  }

  for (let i = state.particles.length - 1; i >= 0; i -= 1) {
    const pt = state.particles[i];
    pt.life -= dt;
    pt.vy -= 9.8 * dt;
    pt.mesh.position.x += pt.vx * dt;
    pt.mesh.position.y = Math.max(0, pt.mesh.position.y + pt.vy * dt);
    pt.mesh.position.z += pt.vz * dt;
    if (pt.life <= 0) {
      scene.remove(pt.mesh);
      state.particles.splice(i, 1);
    }
  }

  for (let i = state.shockwaves.length - 1; i >= 0; i -= 1) {
    const sw = state.shockwaves[i];
    sw.age += dt;
    const t = Math.min(1, sw.age / sw.maxAge);
    const scale = 1 + t * sw.maxRadius;
    sw.mesh.scale.set(scale, scale, 1);
    sw.mesh.material.opacity = 0.85 * (1 - t);
    if (sw.age >= sw.maxAge) {
      scene.remove(sw.mesh);
      state.shockwaves.splice(i, 1);
    }
  }

  // Rüzgâr yönüne göre hafif ortam toz parçacıkları
  if (state.snapshot?.weather && state.particles.length < 70 && Math.random() < 0.35) {
    const w = state.snapshot.weather;
    const rad = ((w.windBearingDeg ?? 0) * Math.PI) / 180;
    const wx = Math.cos(rad) * (w.windSpeedMps ?? 2) * 0.4;
    const wz = Math.sin(rad) * (w.windSpeedMps ?? 2) * 0.4;
    const geo = new THREE.SphereGeometry(0.1, 4, 4);
    const mat = new THREE.MeshBasicMaterial({ color: 0xb0a999, transparent: true, opacity: 0.45 });
    const mesh = new THREE.Mesh(geo, mat);
    mesh.position.set(camera.position.x + (Math.random() - 0.5) * 70, 1 + Math.random() * 6, camera.position.z + (Math.random() - 0.5) * 70);
    scene.add(mesh);
    state.particles.push({ mesh, vx: wx, vy: 9.8 * 0.9, vz: wz, life: 1.2 });
  }

  renderer.render(scene, camera);
}

connectWebSocket();
requestAnimationFrame(animate);
