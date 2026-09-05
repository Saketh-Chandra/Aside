import * as THREE from "three";
import { GLTFLoader } from "three/addons/loaders/GLTFLoader.js";
import { LoadGeneration } from "../character/loadGuard";
import { abortError, throwIfAborted } from "../scene/wait";

const TARGET_MODEL_HEIGHT = 2.1;

type PositionTween = {
  from: number;
  to: number;
  startedAt: number;
  durationMs: number;
  resolve: () => void;
  reject: (error: Error) => void;
};

export class AppearanceRenderer {
  private readonly loader = new GLTFLoader();
  private readonly clock = new THREE.Clock(false);
  private readonly loadGuard = new LoadGeneration();
  private renderer: THREE.WebGLRenderer | null = null;
  private scene: THREE.Scene | null = null;
  private camera: THREE.PerspectiveCamera | null = null;
  private model: THREE.Object3D | null = null;
  private mixer: THREE.AnimationMixer | null = null;
  private action: THREE.AnimationAction | null = null;
  private clips = new Map<string, THREE.AnimationClip>();
  private animationFrameId: number | null = null;
  private running = false;
  private offsetX = 0;
  private readonly basePosition = new THREE.Vector3();
  private tween: PositionTween | null = null;

  constructor(private readonly canvas: HTMLCanvasElement) {}

  startLoop() {
    this.ensureRenderer();
    this.running = true;
    this.clock.start();

    if (this.animationFrameId === null) {
      this.renderFrame();
    }
  }

  async loadModel(url: string, signal: AbortSignal): Promise<string[]> {
    throwIfAborted(signal);
    this.clearModel();

    const generation = this.loadGuard.next();
    const abort = () => {
      this.loadGuard.cancel();
    };
    signal.addEventListener("abort", abort, { once: true });

    try {
      const gltf = await this.loader.loadAsync(url);
      if (!this.loadGuard.isCurrent(generation) || signal.aborted) {
        disposeObject(gltf.scene);
        throw abortError("Appearance was cancelled while loading.");
      }

      this.model = gltf.scene;
      frameModel(this.model);
      this.basePosition.copy(this.model.position);
      this.offsetX = 0;
      this.applyOffset();
      this.scene?.add(this.model);

      this.clips = new Map(gltf.animations.map((clip) => [clip.name, clip]));
      this.mixer = new THREE.AnimationMixer(this.model);

      return [...this.clips.keys()];
    } catch (error) {
      if (this.loadGuard.isCurrent(generation)) {
        this.clearModel();
      }

      throw error;
    } finally {
      signal.removeEventListener("abort", abort);
    }
  }

  play(clipName: string, loop: boolean) {
    if (!this.mixer) {
      throw new Error("Character model is not loaded.");
    }

    const clip = this.clips.get(clipName);
    if (!clip) {
      throw new Error(`Animation clip "${clipName}" is not available.`);
    }

    this.action?.stop();
    this.action = this.mixer.clipAction(clip);
    this.action.setLoop(loop ? THREE.LoopRepeat : THREE.LoopOnce, loop ? Infinity : 1);
    this.action.clampWhenFinished = !loop;
    this.action.reset().play();
  }

  setOffsetX(offsetX: number) {
    this.offsetX = offsetX;
    this.applyOffset();
  }

  animateOffsetX(to: number, durationMs: number, signal: AbortSignal): Promise<void> {
    throwIfAborted(signal);
    this.rejectTween(abortError());

    if (durationMs <= 0) {
      this.setOffsetX(to);
      return Promise.resolve();
    }

    return new Promise((resolve, reject) => {
      const abort = () => {
        if (this.tween?.reject === reject) {
          this.tween = null;
          reject(abortError());
        }
      };

      signal.addEventListener("abort", abort, { once: true });
      this.tween = {
        from: this.offsetX,
        to,
        startedAt: performance.now(),
        durationMs,
        resolve: () => {
          signal.removeEventListener("abort", abort);
          resolve();
        },
        reject: (error) => {
          signal.removeEventListener("abort", abort);
          reject(error);
        },
      };
    });
  }

  stop() {
    this.running = false;
    this.loadGuard.cancel();
    this.rejectTween(abortError());

    if (this.animationFrameId !== null) {
      cancelAnimationFrame(this.animationFrameId);
      this.animationFrameId = null;
    }

    this.clock.stop();
    this.clearModel();
    this.renderer?.clear();
  }

  dispose() {
    this.stop();
    this.scene?.clear();
    this.renderer?.dispose();
    this.renderer = null;
    this.scene = null;
    this.camera = null;
  }

  private clearModel() {
    this.action?.stop();

    if (this.mixer && this.model) {
      this.mixer.stopAllAction();
      this.mixer.uncacheRoot(this.model);
    }

    this.action = null;
    this.mixer = null;
    this.clips.clear();

    if (this.model) {
      this.scene?.remove(this.model);
      disposeObject(this.model);
      this.model = null;
    }
  }

  private rejectTween(error: Error) {
    const tween = this.tween;
    this.tween = null;
    tween?.reject(error);
  }

  private applyOffset() {
    if (!this.model) {
      return;
    }

    this.model.position.set(
      this.basePosition.x + this.offsetX,
      this.basePosition.y,
      this.basePosition.z,
    );
  }

  private ensureRenderer() {
    if (this.renderer && this.scene && this.camera) {
      this.resize();
      return;
    }

    this.renderer = new THREE.WebGLRenderer({
      canvas: this.canvas,
      alpha: true,
      antialias: true,
    });
    this.renderer.setClearColor(0x000000, 0);
    this.renderer.setPixelRatio(Math.min(window.devicePixelRatio, 2));
    this.renderer.outputColorSpace = THREE.SRGBColorSpace;

    this.scene = new THREE.Scene();
    this.camera = new THREE.PerspectiveCamera(42, 1, 0.1, 100);
    this.camera.position.set(3.2, 1.5, 4.2);
    this.camera.lookAt(0, 1, 0);

    this.scene.add(new THREE.HemisphereLight(0xffffff, 0x243044, 2.5));

    const keyLight = new THREE.DirectionalLight(0xffffff, 4);
    keyLight.position.set(3, 5, 4);
    this.scene.add(keyLight);

    this.resize();
  }

  private resize() {
    if (!this.renderer || !this.camera) {
      return;
    }

    const width = Math.max(this.canvas.clientWidth, 1);
    const height = Math.max(this.canvas.clientHeight, 1);
    this.renderer.setSize(width, height, false);
    this.camera.aspect = width / height;
    this.camera.updateProjectionMatrix();
  }

  private renderFrame = () => {
    if (!this.running || !this.renderer || !this.scene || !this.camera) {
      this.animationFrameId = null;
      return;
    }

    this.updateTween();
    this.mixer?.update(Math.min(this.clock.getDelta(), 0.1));
    this.renderer.render(this.scene, this.camera);
    this.animationFrameId = requestAnimationFrame(this.renderFrame);
  };

  private updateTween() {
    const tween = this.tween;
    if (!tween) {
      return;
    }

    const progress = Math.min((performance.now() - tween.startedAt) / tween.durationMs, 1);
    this.setOffsetX(tween.from + (tween.to - tween.from) * progress);

    if (progress >= 1) {
      this.tween = null;
      tween.resolve();
    }
  }
}

function frameModel(model: THREE.Object3D) {
  model.updateMatrixWorld(true);

  const initialBounds = new THREE.Box3().setFromObject(model);
  const initialSize = initialBounds.getSize(new THREE.Vector3());
  const scale = TARGET_MODEL_HEIGHT / Math.max(initialSize.y, 0.001);
  model.scale.setScalar(scale);
  model.updateMatrixWorld(true);

  const bounds = new THREE.Box3().setFromObject(model);
  const center = bounds.getCenter(new THREE.Vector3());
  model.position.x -= center.x;
  model.position.y -= bounds.min.y;
  model.position.z -= center.z;
  model.rotation.y = Math.PI / 8;
}

function disposeObject(root: THREE.Object3D) {
  const geometries = new Set<THREE.BufferGeometry>();
  const materials = new Set<THREE.Material>();
  const textures = new Set<THREE.Texture>();
  const skeletons = new Set<THREE.Skeleton>();

  root.traverse((object) => {
    if (!(object instanceof THREE.Mesh)) {
      return;
    }

    geometries.add(object.geometry);

    const objectMaterials = Array.isArray(object.material)
      ? object.material
      : [object.material];

    for (const material of objectMaterials) {
      materials.add(material);

      for (const value of Object.values(material)) {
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
