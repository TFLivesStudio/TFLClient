import { createStore } from 'zustand/vanilla';

/** Mutable domain records with dependency-tracked subscriptions. UI consumes
 * immutable Zustand projections; IPC handlers may update records in place.
 * No compiler transform or component runtime is required. */
type Listener = () => void;
const proxies = new WeakMap<object, object>();
const rawTargets = new WeakMap<object, object>();
const listeners = new WeakMap<object, Set<Listener>>();
let collecting: Set<object> | undefined;
const plain = (value: unknown): value is Record<PropertyKey, unknown> =>
	!!value &&
	typeof value === 'object' &&
	(Array.isArray(value) ||
		Object.getPrototypeOf(value) === Object.prototype ||
		Object.getPrototypeOf(value) === null);
function track(target: object) {
	collecting?.add(target);
}
function notify(target: object) {
	for (const listener of [...(listeners.get(target) ?? [])]) listener();
}
function raw<T>(value: T): T {
	return value && typeof value === 'object'
		? ((rawTargets.get(value as object) ?? value) as T)
		: value;
}
export function observable<T extends object>(value: T): T {
	if (!plain(value)) return value;
	if (rawTargets.has(value)) return value;
	const existing = proxies.get(value);
	if (existing) return existing as T;
	const proxy = new Proxy(value, {
		get(target, key, receiver) {
			track(target);
			const result = Reflect.get(target, key, receiver);
			return plain(result) ? observable(result) : result;
		},
		set(target, key, value) {
			const next = raw(value),
				old = Reflect.get(target, key);
			if (Object.is(old, next)) return true;
			const ok = Reflect.set(target, key, next);
			if (ok) notify(target);
			return ok;
		},
		deleteProperty(target, key) {
			const had = Reflect.has(target, key),
				ok = Reflect.deleteProperty(target, key);
			if (had && ok) notify(target);
			return ok;
		},
		ownKeys(target) {
			track(target);
			return Reflect.ownKeys(target);
		},
		has(target, key) {
			track(target);
			return Reflect.has(target, key);
		},
		getOwnPropertyDescriptor(target, key) {
			track(target);
			return Reflect.getOwnPropertyDescriptor(target, key);
		}
	});
	proxies.set(value, proxy);
	rawTargets.set(proxy, value);
	return proxy;
}
/** Snapshot all enumerable domain data, collecting nested reads too. */
export function snapshot<T>(value: T): T {
	if (Array.isArray(value)) return value.map((v) => snapshot(v)) as T;
	if (value instanceof Set) return new Set([...value].map((v) => snapshot(v))) as T;
	if (value instanceof Map)
		return new Map([...value].map(([k, v]) => [snapshot(k), snapshot(v)])) as T;
	if (plain(value)) {
		const out = Object.create(Object.getPrototypeOf(value) === null ? null : Object.prototype);
		for (const key of Object.keys(value))
			Object.defineProperty(out, key, {
				value: snapshot(value[key]),
				enumerable: true,
				writable: true,
				configurable: true
			});
		return out;
	}
	return value;
}
function same(a: unknown, b: unknown): boolean {
	if (Object.is(a, b)) return true;
	if (a instanceof Set && b instanceof Set)
		return a.size === b.size && [...a].every((v) => b.has(v));
	if (a instanceof Map && b instanceof Map)
		return a.size === b.size && [...a].every(([k, v]) => b.has(k) && same(v, b.get(k)));
	if (Array.isArray(a) !== Array.isArray(b) || !plain(a) || !plain(b)) return false;
	const keys = Object.keys(a);
	return (
		keys.length === Object.keys(b).length &&
		keys.every((k) => Object.hasOwn(b, k) && same(a[k], b[k]))
	);
}
/** Subscribe only to records read by the callback; coalesce IPC and array
 * mutations in the same microtask. Cleanup removes every dependency. */
export function observe(run: () => void): () => void {
	let dependencies = new Set<object>(),
		disposed = false,
		queued = false;
	const schedule = () => {
		if (disposed || queued) return;
		queued = true;
		queueMicrotask(() => {
			queued = false;
			if (!disposed) refresh();
		});
	};
	function refresh() {
		const next = new Set<object>(),
			previous = collecting;
		collecting = next;
		try {
			run();
		} finally {
			collecting = previous;
			for (const target of dependencies)
				if (!next.has(target)) listeners.get(target)?.delete(schedule);
			for (const target of next)
				if (!dependencies.has(target)) {
					let group = listeners.get(target);
					if (!group) {
						group = new Set();
						listeners.set(target, group);
					}
					group.add(schedule);
				}
			dependencies = next;
		}
	}
	refresh();
	return () => {
		disposed = true;
		for (const target of dependencies) listeners.get(target)?.delete(schedule);
		dependencies.clear();
	};
}
export function projectState<T>(read: () => T) {
	const store = createStore<{ value: T }>(() => ({ value: snapshot(read()) }));
	let stop: (() => void) | undefined,
		count = 0;
	const refresh = () => {
		const next = snapshot(read());
		if (!same(store.getState().value, next)) store.setState({ value: next });
	};
	return {
		...store,
		subscribe(listener: Parameters<typeof store.subscribe>[0]) {
			const unsubscribe = store.subscribe(listener);
			if (count++ === 0) stop = observe(refresh);
			return () => {
				unsubscribe();
				if (--count === 0) {
					stop?.();
					stop = undefined;
				}
			};
		}
	};
}
