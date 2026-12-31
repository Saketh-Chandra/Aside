import * as THREE from "three";
import { GLTFLoader, type GLTF } from "three/addons/loaders/GLTFLoader.js";
import { abortSignalForLoad, loadPackage } from "../character/loadPackage";
import { hideAppearanceProps } from "../three/prepareCharacter";

const CACHE_PREFIX = "aside.thumb.v2:";
const FULL_CACHE_PREFIX = "aside.thumb.full.v1:";
const FAILED_SENTINEL = "__failed__";
const THUMB_SIZE = 112;
const FULL_THUMB_SIZE = 224;
const TARGET_HEIGHT = 2.0;

export type ThumbnailVariant = "portrait" | "full";

export function thumbnailCacheKey(
  id: string,
  version: string | null | undefined,
  source: string,
  variant: ThumbnailVariant = "portrait",
): string {
  const prefix = variant === "full" ? FULL_CACHE_PREFIX : CACHE_PREFIX;
  return `${prefix}${id}:${version ?? "0"}:${source}`;
}

export function readCachedThumbnail(key: string): string | null {
  try {
    const value = window.localStorage.getItem(key);
    if (!value || value === FAILED_SENTINEL) {
      return null;
    }
    return value;
  } catch {
    return null;
  }
}

export function isThumbnailFailed(key: string): boolean {
  try {
    return window.localStorage.getItem(key) === FAILED_SENTINEL;
  } catch {
    return false;
  }
}

function writeCachedThumbnail(key: string, value: string): void {
  try {
    window.localStorage.setItem(key, value);
  } catch {
    // Storage full or restricted; fail silently and keep runtime fast.
  }
}

export function invalidateCharacterThumbnail(id: string): void {
  const prefixes = [`${CACHE_PREFIX}${id}:`, `${FULL_CACHE_PREFIX}${id}:`];
  try {
    const toRemove: string[] = [];
    for (let i = 0; i < window.localStorage.length; i += 1) {
      const key = window.localStorage.key(i);
      if (key && prefixes.some((prefix) => key.startsWith(prefix))) {
        toRemove.push(key);
      }
    }
    for (const key of toRemove) {
      window.localStorage.removeItem(key);
    }
  } catch {
    // Ignore storage errors.
  }
}

type QueueJob = {
  id: string;
  key: string;
  variant: ThumbnailVariant;
  listeners: Set<(url: string | null) => void>;
};

const jobs = new Map<string, QueueJob>();
let draining = false;

function scheduleIdle(fn: () => void): void {
  if (typeof globalThis !== "undefined" && "requestIdleCallback" in globalThis) {
    (
      globalThis as typeof globalThis & {
        requestIdleCallback: (cb: () => void, opts?: { timeout: number }) => number;
      }
    ).requestIdleCallback(fn, { timeout: 600 });
    return;
  }
  globalThis.setTimeout(fn, 60);
}

/**
 * Enqueues a single-frame offscreen thumbnail render for a Character.
 * Only one tiny WebGL context is created while the queue has work, and it is
 * immediately destroyed and released once the queue empties.
 */
export function requestCharacterThumbnail(
  id: string,
  version: string | null | undefined,
  source: string,
  onReady: (url: string | null) => void,
  variant: ThumbnailVariant = "portrait",
): () => void {
  const key = thumbnailCacheKey(id, version, source, variant);
  const cached = readCachedThumbnail(key);
  if (cached) {
    onReady(cached);
    return () => {};
  }
  if (isThumbnailFailed(key)) {
    onReady(null);
    return () => {};
  }

  let job = jobs.get(key);
  if (!job) {
    job = { id, key, variant, listeners: new Set() };
    jobs.set(key, job);
  }
  job.listeners.add(onReady);

  if (!draining) {
    draining = true;
    scheduleIdle(() => {
      void drainQueue();
    });
  }

  return () => {
    const active = jobs.get(key);
    if (!active) {
      return;
    }
    active.listeners.delete(onReady);
    if (active.listeners.size === 0) {
      jobs.delete(key);
    }
  };
}

async function drainQueue(): Promise<void> {
  if (jobs.size === 0) {
    draining = false;
    return;
  }

  let canvas: HTMLCanvasElement | null = null;
  let renderer: THREE.WebGLRenderer | null = null;

  try {
    canvas = document.createElement("canvas");
    canvas.width = THUMB_SIZE;
    canvas.height = THUMB_SIZE;
    renderer = new THREE.WebGLRenderer({
      canvas,
      alpha: true,
      antialias: true,
      preserveDrawingBuffer: true,
      powerPreference: "low-power",
    });
    renderer.setPixelRatio(1);
    renderer.setSize(THUMB_SIZE, THUMB_SIZE, false);
    renderer.outputColorSpace = THREE.SRGBColorSpace;
    renderer.setClearColor(0x000000, 0);

    const scene = new THREE.Scene();
    const camera = new THREE.PerspectiveCamera(28, 1, 0.1, 40);

    scene.add(new THREE.HemisphereLight(0xf6f8ff, 0x5c6478, 2.0));
    const keyLight = new THREE.DirectionalLight(0xffffff, 2.35);
    keyLight.position.set(2.5, 4.5, 3.8);
    scene.add(keyLight);
    const fillLight = new THREE.DirectionalLight(0xdce6ff, 0.95);
    fillLight.position.set(-2.5, 1.8, 3.2);
    scene.add(fillLight);
    const rimLight = new THREE.DirectionalLight(0x9cb4ff, 1.35);
    rimLight.position.set(-2.5, 2.2, -3);
    scene.add(rimLight);

    const loader = new GLTFLoader();

    while (jobs.size > 0) {
      const nextEntry = jobs.entries().next();
      if (nextEntry.done) {
        break;
      }
      const [key, job] = nextEntry.value;
      jobs.delete(key);

      let result: string | null = null;
      try {
        const size = job.variant === "full" ? FULL_THUMB_SIZE : THUMB_SIZE;
        if (canvas.width !== size || canvas.height !== size) {
          canvas.width = size;
          canvas.height = size;
          renderer.setSize(size, size, false);
        }
        result = await renderSingleThumbnail(
          renderer,
          scene,
          camera,
          loader,
          canvas,
          job.id,
          job.variant,
        );
        if (result) {
          writeCachedThumbnail(key, result);
        } else {
          writeCachedThumbnail(key, FAILED_SENTINEL);
        }
      } catch {
        writeCachedThumbnail(key, FAILED_SENTINEL);
      }

      for (const listener of job.listeners) {
        listener(result);
      }

      // Yield between models so UI scrolling and clicks stay completely responsive.
      if (jobs.size > 0) {
        await new Promise<void>((resolve) => {
          scheduleIdle(() => resolve());
        });
      }
    }
  } catch {
    // WebGL unavailable; notify waiting listeners cleanly.
    for (const [, job] of jobs) {
      for (const listener of job.listeners) {
        listener(null);
      }
    }
    jobs.clear();
  } finally {
    // Immediately release GPU context so idle Settings uses 0 WebGL memory.
    if (renderer) {
      renderer.forceContextLoss();
      renderer.dispose();
    }
    if (canvas) {
      canvas.width = 0;
      canvas.height = 0;
    }
    draining = false;
  }
}

async function renderSingleThumbnail(
  renderer: THREE.WebGLRenderer,
  scene: THREE.Scene,
  camera: THREE.PerspectiveCamera,
  loader: GLTFLoader,
  canvas: HTMLCanvasElement,
  characterId: string,
  variant: ThumbnailVariant,
): Promise<string | null> {
  const abort = new AbortController();
  const manifest = await loadPackage(characterId, abort.signal);
  const response = await fetch(manifest.modelUrl, {
    signal: abortSignalForLoad(abort.signal),
  });
  if (!response.ok) {
    return null;
  }

  const buffer = await response.arrayBuffer();
  const gltf = await new Promise<GLTF>((resolve, reject) => {
    loader.parse(buffer, "", resolve, reject);
  });

  const model = gltf.scene;
  try {
    hideAppearanceProps(model);
    if (manifest.presentation?.rotateZDeg) {
      model.rotation.z += THREE.MathUtils.degToRad(manifest.presentation.rotateZDeg);
    }
    model.updateMatrixWorld(true);

    const rawBounds = new THREE.Box3().setFromObject(model);
    const rawSize = rawBounds.getSize(new THREE.Vector3());
    const scale = TARGET_HEIGHT / Math.max(rawSize.y, 0.001);
    model.scale.setScalar(scale);
    model.updateMatrixWorld(true);

    const bounds = new THREE.Box3().setFromObject(model);
    const center = bounds.getCenter(new THREE.Vector3());
    const size = bounds.getSize(new THREE.Vector3());
    model.position.x -= center.x;
    model.position.y -= bounds.min.y;
    model.position.z -= center.z;
    model.rotation.y = Math.PI / 9;

    model.traverse((object) => {
      if (object instanceof THREE.SkinnedMesh) {
        object.frustumCulled = false;
      }
    });

    scene.add(model);

    // Pose frame 0 of idle clip so we avoid T-pose thumbnails.
    const idleClip =
      gltf.animations.find((clip) => clip.name === manifest.animations.idle) ??
      gltf.animations[0] ??
      null;
    let mixer: THREE.AnimationMixer | null = null;
    if (idleClip) {
      mixer = new THREE.AnimationMixer(model);
      const action = mixer.clipAction(idleClip);
      action.setLoop(THREE.LoopOnce, 1);
      action.clampWhenFinished = true;
      action.reset().play();
      action.paused = true;
      action.time = 0;
      mixer.update(0);
    }

    // Re-measure after pose so portrait and full-body snapshots frame cleanly.
    model.updateMatrixWorld(true);
    const posedBounds = new THREE.Box3().setFromObject(model);
    const posedSize = posedBounds.getSize(new THREE.Vector3());
    const posedCenter = posedBounds.getCenter(new THREE.Vector3());
    if (variant === "full") {
      const focusHeight = posedBounds.min.y + posedSize.y * 0.5;
      const span = Math.max(posedSize.y * 1.08, posedSize.x * 1.08, posedSize.z * 0.9, 1.0);
      const distance =
        (span / (2 * Math.tan(THREE.MathUtils.degToRad(camera.fov / 2)))) * 1.06;
      camera.position.set(
        posedCenter.x,
        focusHeight + posedSize.y * 0.05,
        posedCenter.z + distance,
      );
      camera.lookAt(posedCenter.x, focusHeight, posedCenter.z);
    } else {
      const focusHeight = posedBounds.min.y + posedSize.y * 0.63;
      const span = Math.max(posedSize.y * 0.62, posedSize.x * 0.85, size.z * 0.7, 0.9);
      const distance =
        (span / (2 * Math.tan(THREE.MathUtils.degToRad(camera.fov / 2)))) * 1.18;
      camera.position.set(0, focusHeight + posedSize.y * 0.04, distance);
      camera.lookAt(0, focusHeight, 0);
    }

    // Single frame only; zero animation loop.
    renderer.render(scene, camera);
    mixer?.stopAllAction();

    // Prefer compact WebP (~3-6 KB), fall back to PNG.
    const webp = canvas.toDataURL("image/webp", 0.85);
    return webp.startsWith("data:image/webp")
      ? webp
      : canvas.toDataURL("image/png");
  } finally {
    scene.remove(model);
    disposeObject(model);
  }
}

function disposeObject(root: THREE.Object3D): void {
  const geometries = new Set<THREE.BufferGeometry>();
  const materials = new Set<THREE.Material>();
  const textures = new Set<THREE.Texture>();
  const skeletons = new Set<THREE.Skeleton>();

  root.traverse((object) => {
    if (!(object instanceof THREE.Mesh)) {
      return;
    }
    geometries.add(object.geometry);
    const mats = Array.isArray(object.material) ? object.material : [object.material];
    for (const mat of mats) {
      materials.add(mat);
      for (const value of Object.values(mat)) {
        if (value instanceof THREE.Texture) {
          textures.add(value);
        }
      }
    }
    if (object instanceof THREE.SkinnedMesh) {
      skeletons.add(object.skeleton);
      if (object.skeleton.boneTexture) {
        textures.add(object.skeleton.boneTexture);
      }
    }
  });

  textures.forEach((texture) => texture.dispose());
  materials.forEach((material) => material.dispose());
  geometries.forEach((geometry) => geometry.dispose());
  skeletons.forEach((skeleton) => skeleton.dispose());
}
