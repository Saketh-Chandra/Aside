import { useEffect, useRef, useState } from "react";
import * as THREE from "three";
import { GLTFLoader, type GLTF } from "three/addons/loaders/GLTFLoader.js";
import { abortSignalForLoad, loadPackage } from "../character/loadPackage";
import { hideAppearanceProps } from "../three/prepareCharacter";
import { DitherAvatar } from "./DitherAvatar";
import { cn } from "@/lib/utils";

const TARGET_MODEL_HEIGHT = 2.05;

export function CharacterPreview3D({
  characterId,
  displayName,
  frameless = false,
  className,
}: {
  characterId: string;
  displayName: string;
  frameless?: boolean;
  className?: string;
}) {
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const containerRef = useRef<HTMLDivElement>(null);
  const [status, setStatus] = useState<"loading" | "ready" | "fallback">("loading");
  const yawRef = useRef(Math.PI / 10);
  const dragRef = useRef<{ active: boolean; lastX: number }>({
    active: false,
    lastX: 0,
  });

  useEffect(() => {
    const canvas = canvasRef.current;
    const container = containerRef.current;
    if (!canvas || !container) {
      return;
    }

    const canvasEl = canvas;
    const containerEl = container;

    let disposed = false;
    let rafId: number | null = null;
    let renderer: THREE.WebGLRenderer | null = null;
    let model: THREE.Object3D | null = null;
    let mixer: THREE.AnimationMixer | null = null;
    const abort = new AbortController();
    const clock = new THREE.Clock();
    const reducedMotion =
      typeof window !== "undefined" &&
      typeof window.matchMedia === "function" &&
      window.matchMedia("(prefers-reduced-motion: reduce)").matches;

    setStatus("loading");
    yawRef.current = Math.PI / 10;

    async function boot() {
      try {
        renderer = new THREE.WebGLRenderer({
          canvas: canvasEl,
          alpha: true,
          antialias: true,
          powerPreference: "low-power",
        });
        renderer.setPixelRatio(Math.min(window.devicePixelRatio || 1, 2));
        renderer.outputColorSpace = THREE.SRGBColorSpace;
        renderer.setClearColor(0x000000, 0);

        const scene = new THREE.Scene();
        const camera = new THREE.PerspectiveCamera(32, 1, 0.1, 40);
        camera.position.set(0, 1.12, 4.35);
        camera.lookAt(0, 1.0, 0);

        scene.add(new THREE.HemisphereLight(0xf6f8ff, 0x5c6478, 1.9));
        const keyLight = new THREE.DirectionalLight(0xffffff, 2.35);
        keyLight.position.set(2.5, 4.5, 3.8);
        scene.add(keyLight);
        const fillLight = new THREE.DirectionalLight(0xdce6ff, 0.9);
        fillLight.position.set(-2.5, 1.8, 3.2);
        scene.add(fillLight);
        const rimLight = new THREE.DirectionalLight(0x9cb4ff, 1.35);
        rimLight.position.set(-2.5, 2.2, -3);
        scene.add(rimLight);

        const resize = () => {
          if (!renderer) {
            return;
          }
          const width = Math.max(containerEl.clientWidth || 140, 1);
          const height = Math.max(containerEl.clientHeight || 156, 1);
          renderer.setSize(width, height, false);
          camera.aspect = width / height;
          camera.updateProjectionMatrix();
        };
        resize();

        const manifest = await loadPackage(characterId, abort.signal);
        if (disposed || abort.signal.aborted) {
          return;
        }

        const response = await fetch(manifest.modelUrl, {
          signal: abortSignalForLoad(abort.signal),
        });
        if (!response.ok) {
          throw new Error("Model could not be loaded.");
        }
        const buffer = await response.arrayBuffer();
        if (disposed || abort.signal.aborted) {
          return;
        }

        const loader = new GLTFLoader();
        const gltf = await new Promise<GLTF>((resolve, reject) => {
          loader.parse(buffer, "", resolve, reject);
        });
        if (disposed || abort.signal.aborted) {
          disposeObject(gltf.scene);
          return;
        }

        hideAppearanceProps(gltf.scene);
        model = gltf.scene;
        framePreviewModel(model, manifest.presentation);
        model.traverse((object) => {
          if (object instanceof THREE.SkinnedMesh) {
            object.frustumCulled = false;
          }
        });
        scene.add(model);

        const clipName = manifest.animations.idle;
        const idleClip =
          gltf.animations.find((clip) => clip.name === clipName) ??
          gltf.animations[0] ??
          null;
        if (idleClip) {
          mixer = new THREE.AnimationMixer(model);
          const action = mixer.clipAction(idleClip);
          action.setLoop(THREE.LoopRepeat, Infinity);
          action.reset().play();
          if (reducedMotion) {
            action.paused = true;
            action.time = 0;
          }
          mixer.update(0);
        }

        setStatus("ready");

        const render = () => {
          if (disposed || !renderer) {
            return;
          }
          if (document.hidden) {
            rafId = null;
            return;
          }
          if (mixer && !reducedMotion) {
            mixer.update(Math.min(clock.getDelta(), 0.1));
          }
          if (model) {
            model.rotation.y = yawRef.current;
          }
          renderer.render(scene, camera);
          rafId = requestAnimationFrame(render);
        };

        const onVisibilityChange = () => {
          if (disposed || !renderer) {
            return;
          }
          if (document.hidden) {
            if (rafId !== null) {
              cancelAnimationFrame(rafId);
              rafId = null;
            }
          } else if (rafId === null) {
            clock.getDelta();
            render();
          }
        };
        document.addEventListener("visibilitychange", onVisibilityChange);
        cleanupVisibility = () =>
          document.removeEventListener("visibilitychange", onVisibilityChange);

        render();

        const observer = new ResizeObserver(resize);
        observer.observe(containerEl);
        cleanupObserver = () => observer.disconnect();
      } catch {
        if (!disposed) {
          setStatus("fallback");
        }
      }
    }

    let cleanupObserver: (() => void) | undefined;
    let cleanupVisibility: (() => void) | undefined;
    void boot();

    return () => {
      disposed = true;
      abort.abort();
      if (rafId !== null) {
        cancelAnimationFrame(rafId);
      }
      cleanupVisibility?.();
      cleanupObserver?.();
      if (mixer) {
        mixer.stopAllAction();
      }
      if (model) {
        disposeObject(model);
      }
      renderer?.dispose();
    };
  }, [characterId]);

  return (
    <div
      ref={containerRef}
      onPointerDown={(event) => {
        if (status !== "ready") {
          return;
        }
        dragRef.current = { active: true, lastX: event.clientX };
        event.currentTarget.setPointerCapture(event.pointerId);
      }}
      onPointerMove={(event) => {
        if (!dragRef.current.active) {
          return;
        }
        const deltaX = event.clientX - dragRef.current.lastX;
        dragRef.current.lastX = event.clientX;
        yawRef.current += deltaX * 0.015;
      }}
      onPointerUp={() => {
        dragRef.current.active = false;
      }}
      onPointerCancel={() => {
        dragRef.current.active = false;
      }}
      title={status === "ready" ? "Drag to rotate" : undefined}
      className={cn(
        "group relative flex h-36 w-32 shrink-0 items-center justify-center overflow-hidden select-none",
        frameless
          ? "bg-transparent"
          : "aside-dither-glow rounded-[var(--radius)] border border-border/70 bg-muted/40 dark:bg-white/[0.045]",
        status === "ready" ? "cursor-grab active:cursor-grabbing" : "",
        className,
      )}
    >
      <canvas
        ref={canvasRef}
        className={cn(
          "relative z-10 size-full transition-opacity duration-150",
          status === "ready" ? "opacity-100" : "opacity-0",
        )}
        aria-label={`Live 3D preview of ${displayName}`}
      />
      {status === "ready" && !frameless ? (
        <span
          aria-hidden="true"
          className="pointer-events-none absolute right-2 bottom-1.5 z-20 rounded-full bg-background/55 px-1.5 py-0.5 text-[0.625rem] leading-none font-medium text-muted-foreground/85 opacity-70 transition-opacity group-hover:opacity-0"
        >
          Drag to turn
        </span>
      ) : null}
      {status !== "ready" ? (
        <div className="pointer-events-none absolute inset-0 z-10 flex items-center justify-center">
          <DitherAvatar id={characterId} name={displayName} size="lg" />
        </div>
      ) : null}
    </div>
  );
}

function framePreviewModel(
  model: THREE.Object3D,
  presentation: { rotateZDeg?: number } = {},
) {
  if (presentation.rotateZDeg) {
    model.rotation.z += THREE.MathUtils.degToRad(presentation.rotateZDeg);
  }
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
