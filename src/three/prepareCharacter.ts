import { Mesh, type Material, type Object3D } from "three";

export function isAppearancePropName(name: string): boolean {
  const normalized = name.toLowerCase();
  return (
    normalized.includes("spider_wp") ||
    normalized.includes("nico_wp") ||
    normalized.includes("skill") ||
    normalized.includes("web02") ||
    normalized.includes("_web")
  );
}

function materialNames(object: Object3D): string[] {
  if (!(object instanceof Mesh)) {
    return [];
  }

  const materials: Material[] = Array.isArray(object.material)
    ? object.material
    : [object.material];
  return materials.map((material) => material.name ?? "");
}

export function isAppearanceProp(object: Object3D): boolean {
  if (isAppearancePropName(object.name)) {
    return true;
  }

  return materialNames(object).some(isAppearancePropName);
}

export function hideAppearanceProps(root: Object3D): void {
  root.traverse((object) => {
    if (isAppearanceProp(object)) {
      object.visible = false;
    }
  });
}
