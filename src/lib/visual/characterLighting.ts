import type { SkinViewer } from 'skinview3d';
import type { Mesh, MeshStandardMaterial } from 'three';

/**
 * Analytic contact occlusion in the skin's original cuboid coordinates.
 * The same mask applies to the inner skin and translucent outer clothing.
 * No extra render targets, texture edits, screen-space halo or per-frame mesh work.
 * The masks approximate nearby geometry, not full SSAO.
 */
const contactMask = `
float tflContactOcclusion(vec3 p, vec3 n, float part) {
 float ao = 0.0;
 if (part < 0.5) {
  // Under the chin: the bottom of the head faces the shoulders.
  ao = max(0.0, -n.y) * 0.24;
  ao += (1.0 - smoothstep(-4.0, -2.0, p.y)) * (1.0 - abs(n.y)) * 0.045;
 } else if (part < 1.5) {
  // Neck/shoulder crease, and the slim gap beside each arm.
  float neck = smoothstep(3.0, 6.0, p.y) * (1.0 - 0.35 * smoothstep(2.4, 4.3, abs(p.x)));
  float side = smoothstep(2.4, 4.2, abs(p.x)) * (1.0 - smoothstep(0.0, 1.0, n.y));
  ao = max(neck * 0.20, side * 0.13);
  ao = max(ao, max(0.0, -n.y) * 0.11);
 } else if (part < 3.5) {
  // Arms have unit-cube geometry in skinview3d (scale contains Classic/Slim).
  float inward = part < 2.5 ? max(0.0,-n.x) : max(0.0,n.x);
  float innerEdge = part < 2.5 ? -p.x : p.x;
  float shoulder = smoothstep(0.18, 0.5, p.y);
  float side = smoothstep(0.18, 0.5, innerEdge) * (1.0 - smoothstep(-0.5, -0.12, -p.y));
  ao = max(inward * 0.19 * (0.35 + 0.65 * shoulder), shoulder * 0.12);
  ao = max(ao, side * 0.10);
 } else {
  // Hip crease and inner trouser faces. Never darken the feet globally.
  float inward = part < 4.5 ? max(0.0,-n.x) : max(0.0,n.x);
  ao = max(smoothstep(3.0,6.0,p.y) * 0.14, inward * 0.14 * smoothstep(-4.0,3.0,p.y));
 }
 return 1.0 - clamp(ao, 0.0, 0.28);
}
`;

export function configureCharacterLighting(viewer: SkinViewer) {
	const skin = viewer.playerObject.skin;
	const parts = [skin.head, skin.body, skin.leftArm, skin.rightArm, skin.leftLeg, skin.rightLeg];
	const materials = new Set<MeshStandardMaterial>();
	let meshCount = 0;
	for (const [id, part] of parts.entries()) {
		for (const layer of [part.innerLayer, part.outerLayer]) {
			const mesh = layer as Mesh;
			if (!mesh.isMesh || !mesh.geometry?.attributes.position) continue;
			const attribute = mesh.geometry.attributes.position.clone();
			for (let i = 0; i < attribute.count; i++) attribute.setXYZ(i, id, 0, 0);
			mesh.geometry.setAttribute('tflContactPart', attribute);
			for (const material of Array.isArray(mesh.material) ? mesh.material : [mesh.material]) {
				const standard = material as MeshStandardMaterial;
				if (standard.isMeshStandardMaterial) materials.add(standard);
			}
			meshCount++;
		}
	}
	for (const material of materials) {
		const before = material.onBeforeCompile;
		material.onBeforeCompile = function (shader, renderer) {
			before.call(this, shader, renderer);
			shader.vertexShader = shader.vertexShader
				.replace(
					'#include <common>',
					'#include <common>\nattribute vec3 tflContactPart;\nvarying vec3 vTflLocal;\nvarying vec3 vTflNormal;\nvarying float vTflPart;'
				)
				.replace(
					'#include <begin_vertex>',
					'#include <begin_vertex>\nvTflLocal=position; vTflNormal=normal; vTflPart=tflContactPart.x;'
				);
			shader.fragmentShader = shader.fragmentShader
				.replace(
					'#include <common>',
					'#include <common>\nvarying vec3 vTflLocal;\nvarying vec3 vTflNormal;\nvarying float vTflPart;\n' +
						contactMask
				)
				.replace(
					'#include <opaque_fragment>',
					'outgoingLight *= tflContactOcclusion(vTflLocal,normalize(vTflNormal),vTflPart);\n// Soft grazing light separates silhouettes without an outline or bloom.\nfloat tflRim = pow(1.0 - clamp(dot(normal,normalize(vViewPosition)),0.0,1.0),3.0);\noutgoingLight += (diffuseColor.rgb * 0.08 + vec3(0.028,0.035,0.048)) * tflRim;\nfloat tflFace = dot(normalize(vTflNormal),normalize(vec3(-0.45,0.8,0.55)));\noutgoingLight *= 1.0 + 0.085 * tflFace;\n// Lift only very dark tones, preserving the source texture and saturated colors.\nfloat tflLuma = dot(outgoingLight,vec3(0.2126,0.7152,0.0722));\noutgoingLight += vec3(0.026,0.03,0.038) * (1.0-smoothstep(0.015,0.27,tflLuma));\n#include <opaque_fragment>'
				);
		};
		material.customProgramCacheKey = () => 'tfl-character-contact-v2';
		material.needsUpdate = true;
	}
	// The default ambient contribution is very flat. Rebalance slightly
	// towards directional/camera lighting without changing the skin atlas.
	viewer.globalLight.intensity = 2.35;
	viewer.cameraLight.intensity = 0.95;
	return meshCount;
}

/** Preserve full alpha coverage smoothing on the outer silhouette, while
 * blending 70% of FXAA into opaque skin details (30% original sharp image).
 * The pass is still enabled, including on low-end hardware. */
export function configureCharacterFxaa(viewer: SkinViewer) {
	const material = viewer.fxaaPass.material;
	const source = material.fragmentShader;
	const entry = 'void main() {';
	if (!source.includes(entry)) return false;
	// Wrap the installed FXAA shader instead of copying or replacing its algorithm.
	material.fragmentShader =
		source.replace(entry, 'void tflOriginalFxaa() {') +
		`
 void main() {
  tflOriginalFxaa();
  vec4 original = texture2D(tDiffuse,vUv);
  vec4 filtered = gl_FragColor;
  float interior = smoothstep(0.97,1.0,min(original.a,filtered.a));
  gl_FragColor = mix(filtered,original,0.30*interior);
 }
 `;
	material.needsUpdate = true;
	viewer.fxaaPass.enabled = true;
	return true;
}
