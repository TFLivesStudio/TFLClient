import test from 'node:test';
import assert from 'node:assert/strict';
import { neutralBuiltin } from '../../src/lib/i18n/neutral.ts';
import { characterSurface } from '../../src/lib/visual/characterSurface.ts';
test('Neutral language preserves public interpolation keys and user-supplied values', () => {
	assert.equal(
		neutralBuiltin('acá podés elegir el ordenador', 'es-419'),
		'aquí puedes elegir el equipo'
	);
	assert.equal(neutralBuiltin('Todo al día', 'es-419'), 'Sin tareas pendientes');
	assert.equal(neutralBuiltin("Couldn't connect", 'en-US'), 'Could not connect');
	assert.equal(
		neutralBuiltin('Copia de seguridad {{backup}}', 'es-419'),
		'Copia de seguridad {{backup}}'
	);
	assert.equal(neutralBuiltin('No puedes usar {{name}}', 'es-419'), 'No puedes usar {{name}}');
});
test('Adaptive character buffers grow with layout and respect the render budget', () => {
	const normal = characterSurface(220, 320, 240, 320, 1);
	const large = characterSurface(220, 320, 900, 650, 2);
	assert.equal(normal.ratio, 2);
	assert.ok(large.height > normal.height);
	assert.ok(large.width * large.height * large.ratio ** 2 <= 2100001);
	assert.ok(Math.abs(large.width / large.height - 220 / 320) < 0.01);
});
