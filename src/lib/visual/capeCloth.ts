import { BoxGeometry, type Mesh, type BufferAttribute } from 'three';
/** Small position-based cloth mesh. The shoulders are pinned; all other
 * vertices carry momentum. Structural, shear and bending constraints
 * distribute forces through the fabric instead of prescribing a wave. */
export const CAPE_ROWS = 16;
export const CAPE_COLS = 6;
const stride = CAPE_COLS + 1,
	count = (CAPE_ROWS + 1) * stride,
	dx = 10 / CAPE_COLS;
const clamp = (v: number, a: number, b: number) => Math.max(a, Math.min(b, v));
type Link = { a: number; b: number; length: number; stiffness: number };
export class CapeCloth {
	readonly positions = new Float64Array(count * 3);
	readonly previous = new Float64Array(count * 3);
	readonly x = new Float64Array(CAPE_ROWS + 1);
	readonly y = new Float64Array(CAPE_ROWS + 1);
	readonly z = new Float64Array(CAPE_ROWS + 1);
	private links: Link[] = [];
	private lastYaw = 0;
	private filteredYaw = 0;
	private time = 0;
	constructor() {
		for (let r = 0; r <= CAPE_ROWS; r++)
			for (let col = 0; col <= CAPE_COLS; col++) {
				const id = r * stride + col,
					i = id * 3;
				this.positions[i] = -5 + col * dx;
				this.positions[i + 1] = 8 - r;
				// A tiny initial clearance, not an animated target curve.
				this.positions[i + 2] = r === 0 ? 0 : 0.025 * r;
				const link = (rr: number, cc: number, length: number, stiffness: number) => {
					if (rr <= CAPE_ROWS && cc >= 0 && cc <= CAPE_COLS)
						this.links.push({ a: id, b: rr * stride + cc, length, stiffness });
				};
				link(r, col + 1, dx, 1);
				link(r + 1, col, 1, 1);
				link(r + 1, col + 1, Math.hypot(dx, 1), 0.8);
				link(r + 1, col - 1, Math.hypot(dx, 1), 0.8);
				// Bend limits keep the sheet from folding sharply into itself.
				link(r + 2, col, 2, 0.16);
				link(r, col + 2, 2 * dx, 0.12);
			}
		this.previous.set(this.positions);
		this.sampleCenter();
	}
	private sampleCenter() {
		for (let r = 0; r <= CAPE_ROWS; r++) {
			const i = (r * stride + CAPE_COLS / 2) * 3;
			this.x[r] = this.positions[i];
			this.y[r] = this.positions[i + 1];
			this.z[r] = this.positions[i + 2];
		}
	}
	step(delta: number, pitch: number, roll: number, yawSpeed = 0, verticalAcceleration = 0) {
		if (![delta, pitch, roll, yawSpeed, verticalAcceleration].every(Number.isFinite)) return;
		const dt = clamp(delta, 0, 0.1);
		if (!dt) return;
		const n = Math.max(1, Math.ceil(dt * 120)),
			h = dt / n,
			damp = Math.exp(-3.2 * h);
		const pos = this.positions,
			prev = this.previous;
		for (let k = 0; k < n; k++) {
			this.time += h;
			const speed = clamp(yawSpeed, -12, 12);
			this.filteredYaw += (speed - this.filteredYaw) * (1 - Math.exp(-10 * h));
			const angularAcceleration = clamp((this.filteredYaw - this.lastYaw) / h, -70, 70);
			this.lastYaw = this.filteredYaw;
			const lateral = -this.filteredYaw * 11.8 - angularAcceleration * 0.65 + roll * 15;
			const lift = clamp((pitch - 0.19) * 45 + Math.abs(this.filteredYaw) * 1.65, 0, 30);
			for (let r = 1; r <= CAPE_ROWS; r++)
				for (let col = 0; col <= CAPE_COLS; col++) {
					const i = (r * stride + col) * 3;
					const u = r / CAPE_ROWS,
						edge = (col - CAPE_COLS / 2) / (CAPE_COLS / 2);
					const ax = lateral * (0.32 + 0.68 * u);
					const ay = -62 - clamp(verticalAcceleration, -8, 8) * 1.2;
					// A turn pushes the trailing edge into the air; tiny ambient flow only.
					const az =
						3.2 +
						lift * u +
						this.filteredYaw * edge * 1.8 +
						Math.sin(this.time * 1.6 - r * 0.15) * 0.32;
					const px = pos[i],
						py = pos[i + 1],
						pz = pos[i + 2];
					pos[i] = px + (px - prev[i]) * damp + ax * h * h;
					pos[i + 1] = py + (py - prev[i + 1]) * damp + ay * h * h;
					pos[i + 2] = pz + (pz - prev[i + 2]) * damp + az * h * h;
					prev[i] = px;
					prev[i + 1] = py;
					prev[i + 2] = pz;
				}
			for (let pass = 0; pass < 12; pass++) {
				// Alternate traversal direction to avoid a solver bias toward one edge.
				for (let j = 0; j < this.links.length; j++) {
					const l = this.links[pass % 2 ? this.links.length - 1 - j : j];
					const a = l.a * 3,
						b = l.b * 3,
						wa = l.a < stride ? 0 : 1,
						wb = l.b < stride ? 0 : 1;
					if (!wa && !wb) continue;
					const x = pos[b] - pos[a],
						y = pos[b + 1] - pos[a + 1],
						z = pos[b + 2] - pos[a + 2],
						len = Math.hypot(x, y, z);
					if (len < 1e-8) continue;
					const f = (((len - l.length) / len) * l.stiffness) / (wa + wb);
					pos[a] += x * f * wa;
					pos[a + 1] += y * f * wa;
					pos[a + 2] += z * f * wa;
					pos[b] -= x * f * wb;
					pos[b + 1] -= y * f * wb;
					pos[b + 2] -= z * f * wb;
				}
				// Back-of-body contact: no point is allowed to cross the cape plane.
				// Row ordering prevents inverted / self-crossing faces under fast drag.
				for (let r = 1; r <= CAPE_ROWS; r++)
					for (let col = 0; col <= CAPE_COLS; col++) {
						const i = (r * stride + col) * 3,
							above = i - stride * 3;
						pos[i + 2] = clamp(pos[i + 2], 0, 13);
						pos[i + 1] = Math.min(pos[i + 1], pos[above + 1] - 0.16);
					}
			}
		}
		this.sampleCenter();
	}
	/** Mesh vertices sample the particle grid; thickness follows the local
	 * surface normal instead of a separate deformation on each face. */
	point(x: number, row: number, thickness: number, out: Float64Array) {
		const col = clamp(Math.round((x + 5) / dx), 0, CAPE_COLS),
			r = clamp(row, 0, CAPE_ROWS);
		if (r === 0) {
			out[0] = x;
			out[1] = 8;
			out[2] = thickness;
			return;
		}
		const p = this.positions,
			i = (r * stride + col) * 3;
		const left = (r * stride + Math.max(0, col - 1)) * 3,
			right = (r * stride + Math.min(CAPE_COLS, col + 1)) * 3;
		const top = ((r - 1) * stride + col) * 3,
			bottom = (Math.min(CAPE_ROWS, r + 1) * stride + col) * 3;
		const ux = p[right] - p[left],
			uy = p[right + 1] - p[left + 1],
			uz = p[right + 2] - p[left + 2];
		const vx = p[top] - p[bottom],
			vy = p[top + 1] - p[bottom + 1],
			vz = p[top + 2] - p[bottom + 2];
		const nx = uy * vz - uz * vy,
			ny = uz * vx - ux * vz,
			nz = ux * vy - uy * vx,
			n = Math.hypot(nx, ny, nz) || 1;
		out[0] = p[i] + (thickness * nx) / n;
		out[1] = p[i + 1] + (thickness * ny) / n;
		out[2] = p[i + 2] + (thickness * nz) / n;
	}
}
type MeshState = {
	original: Mesh['geometry'];
	geometry: BoxGeometry;
	rest: Float32Array;
	point: Float64Array;
};
const meshes = new WeakMap<Mesh, MeshState>();
/** Preserve the original face UVs, material and thickness when subdividing. */
export function deformCape(mesh: Mesh, cloth: CapeCloth) {
	let s = meshes.get(mesh);
	if (!s) {
		const original = mesh.geometry,
			old = original.getAttribute('uv');
		if (!old || old.count !== 24) return;
		const geometry = new BoxGeometry(10, 16, 1, CAPE_COLS, CAPE_ROWS, 1);
		const uv = geometry.getAttribute('uv') as BufferAttribute;
		const index = geometry.getIndex();
		if (!index) {
			geometry.dispose();
			return;
		}
		for (const group of geometry.groups) {
			const base = (group.materialIndex ?? 0) * 4,
				vertices = new Set<number>();
			for (let i = group.start; i < group.start + group.count; i++) vertices.add(index.getX(i));
			for (const v of vertices) {
				const u = uv.getX(v),
					t = 1 - uv.getY(v);
				const blend = (a: number, b: number, c: number, d: number) =>
					(a * (1 - u) + b * u) * (1 - t) + (c * (1 - u) + d * u) * t;
				uv.setXY(
					v,
					blend(old.getX(base), old.getX(base + 1), old.getX(base + 2), old.getX(base + 3)),
					blend(old.getY(base), old.getY(base + 1), old.getY(base + 2), old.getY(base + 3))
				);
			}
		}
		uv.needsUpdate = true;
		s = {
			original,
			geometry,
			rest: new Float32Array(geometry.getAttribute('position').array),
			point: new Float64Array(3)
		};
		meshes.set(mesh, s);
		mesh.geometry = geometry;
	}
	const pos = s.geometry.getAttribute('position') as BufferAttribute;
	for (let i = 0; i < pos.count; i++) {
		cloth.point(
			s.rest[3 * i],
			clamp(Math.round(8 - s.rest[3 * i + 1]), 0, CAPE_ROWS),
			s.rest[3 * i + 2],
			s.point
		);
		pos.setXYZ(i, s.point[0], s.point[1], s.point[2]);
	}
	pos.needsUpdate = true;
	s.geometry.computeVertexNormals();
	s.geometry.computeBoundingSphere();
}
export function restoreCape(mesh: Mesh) {
	const s = meshes.get(mesh);
	if (!s) return;
	mesh.geometry = s.original;
	s.geometry.dispose();
	meshes.delete(mesh);
}
