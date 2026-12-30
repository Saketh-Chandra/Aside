import { describe, expect, test } from "bun:test";
import { Group, Mesh, MeshBasicMaterial, BoxGeometry } from "three";
import { hideAppearanceProps, isAppearancePropName } from "./prepareCharacter";

describe("hideAppearanceProps", () => {
  test("treats web, skill, and weapon meshes as props", () => {
    expect(isAppearancePropName("hero_wp001")).toBe(true);
    expect(isAppearancePropName("hero_bot01_S12_skill4-01")).toBe(true);
    expect(isAppearancePropName("Object006_prop_wp02_0")).toBe(true);
    expect(isAppearancePropName("hero_bot01_S12_01")).toBe(false);
    expect(isAppearancePropName("Fox")).toBe(false);
  });

  test("hides meshes whose material is a prop even when the node name is generic", () => {
    const root = new Group();
    const body = new Mesh(new BoxGeometry(), new MeshBasicMaterial());
    body.name = "hero_bot01_S12_01";
    const web = new Mesh(new BoxGeometry(), new MeshBasicMaterial());
    web.name = "Object_8";
    web.material.name = "Prop_web02";
    root.add(body, web);

    hideAppearanceProps(root);

    expect(body.visible).toBe(true);
    expect(web.visible).toBe(false);
  });
});
