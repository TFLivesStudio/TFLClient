import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
	CharacterController,
	stepSpring,
	idleGlance,
	IDLE_AMPLITUDE,
	homeBreath,
	sampleHomeIdle,
	HOME_FOOT_YAW,
	HOME_FACING,
	applyCharacterPose
} from '../../src/lib/visual/character.ts';
import { PlayerObject } from 'skinview3d';
import { Group } from 'three';
import {
	CapeCloth,
	deformCape,
	restoreCape,
	CAPE_ROWS,
	CAPE_COLS
} from '../../src/lib/visual/capeCloth.ts';
test('idle, real events and greetings never rotate the body orientation automatically', () => {
	const c = new CharacterController();
	for (const event of ['idle', 'prepare', 'launch', 'success', 'error']) {
		c.setEvent(event);
		for (let i = 0; i < 300; i++) c.step(1 / 60, true, false, true);
		assert.equal(c.yaw, 0);
	}
	c.yaw = 2;
	for (let i = 0; i < 300; i++) c.step(1 / 60, true, false, true);
	assert.equal(c.yaw, 2, 'explicit user rotation is retained');
	c.resetView();
	assert.equal(c.yaw, 0);
});
test('head tracking is clamped, interpolates and returns to neutral', () => {
	const c = new CharacterController();
	c.look(100, -100);
	c.step(1 / 60, true, false, true);
	assert.ok(c.pose.headY > 0.14 && c.pose.headY < 0.35);
	assert.ok(c.pose.headX < 0 && c.pose.headX > -0.18);
	for (let i = 0; i < 120; i++) c.step(1 / 60, true, false, true);
	assert.ok(c.pose.headY <= 0.35 && c.pose.headX >= -0.18);
	c.look(0, 0);
	for (let i = 0; i < 120; i++) c.step(1 / 60, true, false, true);
	assert.ok(Math.abs(c.pose.headY) < 0.0001 && Math.abs(c.pose.headX) < 0.0001);
});
test('greeting blends poses, completes and hover acknowledgement has a long cooldown', () => {
	const c = new CharacterController();
	c.hover();
	c.step(1 / 24, true, false, false);
	const first = c.pose.rightArmX;
	assert.ok(first < 0 && first > -0.3, 'no disconnected clip jump');
	for (let i = 0; i < 100; i++) c.step(1 / 24, true, false, false);
	assert.equal(c.greeting, false);
	assert.ok(
		Math.abs(c.pose.rightArmX) < 0.15 && c.pose.chest >= 0,
		'returns to the relaxed breathing pose'
	);
	c.hover();
	assert.equal(c.greeting, false, 'no repetitive hover greeting');
	c.greet();
	assert.equal(c.greeting, true, 'explicit activation remains available');
});
test('no equipped cape and reduced motion perform zero cape physics', () => {
	const c = new CharacterController();
	for (let i = 0; i < 300; i++) {
		c.yaw += 0.03;
		c.step(1 / 60, true, false, true);
	}
	assert.equal(c.capeSteps, 0);
	assert.equal(c.cape, null);
	for (let i = 0; i < 60; i++) c.step(1 / 60, false, true, true);
	assert.equal(c.capeSteps, 0);
	assert.equal(c.pose.lift, 0);
	assert.equal(c.pose.headY, 0);
	c.greet();
	c.step(0, false, true, true);
	assert.equal(c.greeting, false, 'suspension cancels stale gestures');
});
test('cape is an inertial damped spring, bounded under rapid drag and settles after release', () => {
	for (const fps of [15, 24, 60]) {
		const c = new CharacterController();
		const resting = new CharacterController();
		for (let i = 0; i < fps; i++) {
			resting.step(1 / fps, true, true, true);
			c.yaw += 0.1;
			c.step(1 / fps, true, true, true);
		}
		assert.ok(c.cape.pitch.value > 0.19);
		assert.ok(c.cape.roll.value < 0);
		c.look(0, 0); // Explicit neutral tracking isolates spring settling from autonomous glances.
		resting.look(0, 0);
		for (let i = 0; i < fps * 10; i++) {
			c.step(1 / fps, true, true, true);
			resting.step(1 / fps, true, true, true);
		}
		assert.ok(
			Math.abs(c.cape.roll.value + c.pose.bodyY * 0.4) < 0.006,
			'only the residual shoulder sway remains'
		);
		assert.ok(c.cape.pitch.value >= 0.13 && c.cape.pitch.value <= 0.65);
		assert.ok(
			Math.abs(c.cape.pitch.velocity - resting.cape.pitch.velocity) < 0.001,
			'drag settles back into the breathing cycle'
		);
	}
	const s = { value: 0.2, velocity: 100 };
	stepSpring(s, 50, 100, 0.13, 0.65);
	assert.ok(s.value >= 0.13 && s.value <= 0.65);
});

test('studio uses the same calm idle as Home when not interacting', () => {
	const studio = new CharacterController(),
		home = new CharacterController('home');
	let maxChest = 0;
	for (let i = 0; i < 119 * 30; i++) {
		const p = studio.step(1 / 30, true, false, true),
			q = home.step(1 / 30, true, false, true);
		assert.deepEqual(p, q);
		assert.equal(p.shift, 0);
		assert.equal(p.bodyY, 0);
		assert.equal(p.bodyZ, 0);
		maxChest = Math.max(maxChest, p.chest);
	}
	assert.ok(maxChest > 0.42 && maxChest < 0.445);
	assert.equal(IDLE_AMPLITUDE, 1.2);
	assert.deepEqual(idleGlance(0), { yaw: 0, anticipation: 0 });
});

test('pointer tracking and launch gestures outrank autonomous idle and resume smoothly', () => {
	const c = new CharacterController();
	for (let i = 0; i < 15 * 60; i++) c.step(1 / 60, true, false, true);
	assert.ok(c.pose.headY < -0.12);
	c.look(0.1, 0.05);
	for (let i = 0; i < 120; i++) c.step(1 / 60, true, false, true);
	assert.ok(Math.abs(c.pose.headY - 0.1) < 0.0001, 'tracking owns head yaw');
	c.greet();
	c.setEvent('launch');
	for (let i = 0; i < 60; i++) {
		const p = c.step(1 / 60, true, false, true);
		assert.ok(Math.abs(p.rightArmX) < 0.3, 'queued greeting cannot overwrite launch stride');
	}
	c.step(100, false, true, true);
	assert.equal(c.greeting, false);
	assert.equal(c.pose.bodyX, 0);
	c.releaseLook();
	c.setEvent('idle');
	c.step(100, true, true, true);
	for (const value of Object.values(c.pose)) assert.ok(Number.isFinite(value));
	assert.ok(Math.abs(c.pose.headY) < 0.27, 'resume is delta-bounded and blended');
});

test('classic/slim use the original six joints, grounded feet and original skin layers', () => {
	for (const model of ['default', 'slim']) {
		const playerObject = new PlayerObject();
		playerObject.skin.modelType = model;
		const playerWrapper = new Group();
		playerWrapper.add(playerObject);
		const original = [];
		playerObject.skin.traverse((part) =>
			original.push({
				part,
				position: part.position.toArray(),
				scale: part.scale.toArray(),
				geometry: part.geometry,
				children: [...part.children]
			})
		);
		const c = new CharacterController();
		let maxRise = 0,
			minRise = 1;
		for (let i = 0; i < 1200; i++) {
			c.step(1 / 60, true, true, true);
			applyCharacterPose({ playerObject, playerWrapper }, c);
			const { body, head, leftArm, rightArm } = playerObject.skin;
			maxRise = Math.max(maxRise, head.position.y);
			minRise = Math.min(minRise, head.position.y);
			assert.ok(Math.abs(body.position.y - 6 * body.scale.y + 12) < 1e-6, 'hips stay anchored');
			assert.ok(
				Math.abs(head.position.y - body.position.y - 6 * body.scale.y) < 1e-6,
				'neck follows chest'
			);
			assert.ok(
				Math.abs((leftArm.position.y + rightArm.position.y) / 2 + 2 - head.position.y) < 1e-6
			);
			assert.ok(body.scale.y >= 1 && body.scale.y <= 1.045);
			assert.equal(playerObject.skin.leftLeg.position.y, -12);
			assert.equal(playerObject.skin.rightLeg.position.y, -12);
		}
		assert.ok(maxRise - minRise > 0.35, 'visible inhale and release');
		c.step(0, false, false, false);
		applyCharacterPose({ playerObject, playerWrapper }, c);
		assert.deepEqual(
			playerObject.skin.children.map((part) => part.name),
			['head', 'body', 'rightArm', 'leftArm', 'rightLeg', 'leftLeg']
		);
		for (const { part, position, scale, geometry, children } of original) {
			assert.ok(
				part.position.toArray().every((n, i) => n === position[i]),
				'restores joint pivot at rest'
			);
			assert.deepEqual(part.scale.toArray(), scale, 'no lasting scaling');
			assert.equal(part.geometry, geometry, 'mesh geometry is untouched');
			assert.deepEqual(part.children, children, 'no replacement skeleton');
		}
		assert.equal(playerObject.skin.modelType, model);
		assert.equal(playerWrapper.rotation.y, 0);
		playerObject.traverse((part) => {
			part.geometry?.dispose();
			if (Array.isArray(part.material)) part.material.forEach((m) => m.dispose());
			else part.material?.dispose();
		});
	}
});

test('cape preserves the original outward-facing orientation through animated torso yaw', () => {
	const playerObject = new PlayerObject(),
		playerWrapper = new Group();
	const originalYaw = playerObject.cape.rotation.y;
	assert.ok(Math.abs(originalYaw - Math.PI) < 1e-6);
	const c = new CharacterController();
	for (let i = 0; i < 120; i++) {
		c.step(1 / 60, true, true, true);
		applyCharacterPose({ playerObject, playerWrapper }, c);
		assert.ok(Math.abs(playerObject.cape.rotation.y - originalYaw - c.pose.bodyY) < 1e-6);
	}
	c.step(0, false, true, false);
	applyCharacterPose({ playerObject, playerWrapper }, c);
	assert.ok(Math.abs(playerObject.cape.rotation.y - originalYaw) < 1e-6);
});

test('cloth fixes shoulders, preserves centerline length and atlas, and reuses geometry', () => {
	const player = new PlayerObject(),
		mesh = player.cape.cape,
		original = mesh.geometry,
		cloth = new CapeCloth();
	const originalUV = original.getAttribute('uv').array.slice(),
		out = new Float64Array(3);
	for (const fps of [15, 30, 60]) {
		for (let i = 0; i < fps * 5; i++) {
			cloth.step(
				1 / fps,
				0.19 + 0.45 * Math.abs(Math.sin((i / fps) * 8)),
				0.2 * Math.sin((i / fps) * 10)
			);
			cloth.point(-5, 0, -0.5, out);
			assert.deepEqual([...out], [-5, 8, -0.5]);
			for (let row = 1; row <= CAPE_ROWS; row++) {
				assert.ok(
					Math.abs(
						Math.hypot(
							cloth.x[row] - cloth.x[row - 1],
							cloth.y[row] - cloth.y[row - 1],
							cloth.z[row] - cloth.z[row - 1]
						) - 1
					) < 0.12
				);
				assert.ok(cloth.z[row] >= 0);
			}
		}
	}
	deformCape(mesh, cloth);
	assert.notEqual(mesh.geometry, original);
	const geometry = mesh.geometry,
		position = geometry.getAttribute('position'),
		uv = geometry.getAttribute('uv');
	assert.ok(position.count > 24);
	assert.ok([...position.array].every(Number.isFinite));
	for (const group of geometry.groups) {
		const idx = geometry.getIndex(),
			face = group.materialIndex ?? 0,
			old = original.getAttribute('uv'),
			u = [],
			v = [];
		for (let j = 0; j < 4; j++) {
			u.push(old.getX(face * 4 + j));
			v.push(old.getY(face * 4 + j));
		}
		for (let j = group.start; j < group.start + group.count; j++) {
			const n = idx.getX(j);
			assert.ok(uv.getX(n) >= Math.min(...u) - 1e-6 && uv.getX(n) <= Math.max(...u) + 1e-6);
			assert.ok(uv.getY(n) >= Math.min(...v) - 1e-6 && uv.getY(n) <= Math.max(...v) + 1e-6);
		}
	}
	deformCape(mesh, cloth);
	assert.equal(mesh.geometry, geometry);
	restoreCape(mesh);
	assert.equal(mesh.geometry, original);
	assert.deepEqual(original.getAttribute('uv').array, originalUV);
});

test('fast manual turns visibly pull the hem sideways, then gravity settles it', () => {
	const cloth = new CapeCloth();
	for (let i = 0; i < 45; i++) cloth.step(1 / 60, 0.35, -0.15, 10);
	const left = cloth.x[CAPE_ROWS];
	assert.ok(left < -2, 'leftward lag: ' + left);
	for (let i = 0; i < 60; i++) cloth.step(1 / 60, 0.35, 0.15, -10);
	assert.ok(cloth.x[CAPE_ROWS] > 2, 'reversal');
	for (let i = 0; i < 300; i++) cloth.step(1 / 60, 0.19, 0, 0);
	assert.ok(Math.abs(cloth.x[CAPE_ROWS]) < 0.1, 'settles');
	assert.ok(cloth.y[CAPE_ROWS] < -7.5);
});

test('home idle stays planted in one direction with synchronized breathing and rare glances', () => {
	for (const fps of [15, 30, 60]) {
		const c = new CharacterController('home');
		let maxChest = 0,
			minChest = 1,
			glances = 0,
			quiet = 0;
		for (let i = 0; i < fps * 119; i++) {
			// Cursor, hover, click and launch reactions must not disturb Home.
			if (i % fps === 0) {
				c.look(-100, 100);
				c.hover();
				c.greet();
				c.setEvent('launch');
			}
			const p = c.step(1 / fps, true, false, true);
			assert.equal(c.pointerTracking, false);
			assert.equal(c.greeting, false);
			assert.equal(c.state, 'idle');
			assert.equal(p.shift, 0);
			assert.equal(p.bodyY, 0);
			assert.equal(p.bodyZ, 0);
			assert.equal(p.lift, 0);
			assert.equal(p.leftLegX, 0);
			assert.equal(p.rightLegX, 0);
			assert.ok(Math.abs(p.footYaw - HOME_FOOT_YAW) < 1e-9);
			assert.ok(Math.abs(p.footSpread - 0.88) < 1e-9);
			assert.ok(p.depth >= 0 && p.depth <= 0.045);
			assert.ok(p.leftArmX > -0.02 && p.rightArmX > -0.1);
			maxChest = Math.max(maxChest, p.chest);
			minChest = Math.min(minChest, p.chest);
			if (Math.abs(p.headY - 0.14) > 0.05) glances++;
			else quiet++;
		}
		assert.ok(
			maxChest > 0.4 && maxChest < 0.445 && minChest < 0.005,
			'visible but restrained inhale and exhale'
		);
		assert.ok(quiet > glances * 3, 'long rests dominate glances');
		assert.equal(c.yaw, 0);
		assert.equal(HOME_FACING, -Math.PI / 6);
	}
	const inhale = sampleHomeIdle(1.5),
		exhale = sampleHomeIdle(4.4);
	assert.ok(inhale.chest > exhale.chest);
	assert.ok(inhale.leftArmZ > exhale.leftArmZ && inhale.rightArmZ < exhale.rightArmZ);
	assert.ok(homeBreath(0) === 0 && homeBreath(1.7) > 0.3);
});
test('home stance preserves both hip pivots and keeps the feet grounded', () => {
	const c = new CharacterController('home'),
		playerObject = new PlayerObject(),
		playerWrapper = new Group();
	const { leftLeg, rightLeg, body } = playerObject.skin;
	const y = leftLeg.position.y,
		originalLeft = leftLeg.position.x,
		originalRight = rightLeg.position.x;
	for (let i = 0; i < 600; i++) {
		c.step(1 / 60, true, false, true);
		applyCharacterPose({ playerObject, playerWrapper }, c);
		assert.equal(leftLeg.position.y, y);
		assert.equal(rightLeg.position.y, y);
		assert.equal(leftLeg.rotation.x, 0);
		assert.equal(rightLeg.rotation.x, 0);
		assert.ok(Math.abs(leftLeg.rotation.y - rightLeg.rotation.y - Math.PI / 4) < 1e-8);
		assert.ok(leftLeg.position.x - rightLeg.position.x >= 5.3);
		assert.ok(body.scale.z >= 1 && body.scale.z < 1.045);
	}
	c.step(0, false, false, false);
	applyCharacterPose({ playerObject, playerWrapper }, c);
	assert.equal(leftLeg.position.x, originalLeft);
	assert.equal(rightLeg.position.x, originalRight);
	assert.equal(leftLeg.rotation.y, 0);
	assert.equal(body.scale.z, 1);
});

test('cloth shear and thickness remain bounded under alternating drag', () => {
	const cloth = new CapeCloth(),
		a = new Float64Array(3),
		b = new Float64Array(3),
		s = CAPE_COLS + 1;
	for (let i = 0; i < 240; i++) {
		cloth.step(
			1 / 30,
			0.19 + 0.32 * Math.abs(Math.sin(i * 0.12)),
			0.15 * Math.sin(i * 0.3),
			10 * Math.sin(i * 0.09)
		);
		for (let r = 0; r <= CAPE_ROWS; r++)
			for (let c = 0; c < CAPE_COLS; c++) {
				const j = (r * s + c) * 3,
					k = j + 3,
					p = cloth.positions;
				assert.ok(
					Math.abs(
						Math.hypot(p[j] - p[k], p[j + 1] - p[k + 1], p[j + 2] - p[k + 2]) - 10 / CAPE_COLS
					) < 0.16
				);
			}
		cloth.point(0, 12, 0.5, a);
		cloth.point(0, 12, -0.5, b);
		assert.ok(Math.abs(Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]) - 1) < 1e-8);
	}
});
