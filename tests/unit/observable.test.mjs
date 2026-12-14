import { test } from 'node:test';
import assert from 'node:assert/strict';
import { observable, observe, projectState, snapshot } from '../../src/lib/state/observable.ts';
const next = () => Promise.resolve();
test('native state publishes nested mutations as one immutable projection', async () => {
	const model = observable({ items: [{ name: 'one' }], selected: 0 });
	const store = projectState(() => ({ items: model.items, selected: model.selected }));
	let calls = 0;
	const stop = store.subscribe(() => calls++);
	const before = store.getState().value;
	model.items[0].name = 'two';
	model.items.push({ name: 'three' });
	model.selected = 1;
	await next();
	assert.equal(calls, 1);
	assert.equal(before.items[0].name, 'one');
	assert.deepEqual(store.getState().value, {
		items: [{ name: 'two' }, { name: 'three' }],
		selected: 1
	});
	stop();
	model.selected = 2;
	await next();
	assert.equal(calls, 1);
	const again = store.subscribe(() => calls++);
	assert.equal(store.getState().value.selected, 2);
	again();
});
test('dynamic dependency subscriptions are released and Set replacement is observed', async () => {
	const model = observable({ which: true, a: { n: 1 }, b: { n: 2 }, set: new Set(['a']) });
	const values = [];
	const stop = observe(() => values.push(model.which ? model.a.n : model.b.n));
	model.which = false;
	await next();
	model.a.n = 5;
	await next();
	assert.deepEqual(values, [1, 2]);
	model.b.n = 6;
	await next();
	assert.deepEqual(values, [1, 2, 6]);
	stop();
	const store = projectState(() => model.set);
	const off = store.subscribe(() => {});
	const previous = store.getState().value;
	model.set = new Set(['b']);
	await next();
	assert.deepEqual(previous, new Set(['a']));
	assert.deepEqual(store.getState().value, new Set(['b']));
	off();
	assert.deepEqual(snapshot(model).b, { n: 6 });
});
