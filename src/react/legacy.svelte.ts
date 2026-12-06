import { mount, unmount, type Component, type ComponentProps } from 'svelte';
import { createStore } from 'zustand/vanilla';

/** Subscribe React to an explicit projection of the existing shared state. */
export function projectLegacyState<T>(read: () => T) {
	const store = createStore<{ value: T }>(() => ({ value: read() }));
	let stop: (() => void) | undefined;
	let subscribers = 0;

	return {
		...store,
		subscribe(listener: Parameters<typeof store.subscribe>[0]) {
			const unsubscribe = store.subscribe(listener);
			if (subscribers++ === 0) {
				store.setState({ value: read() });
				stop = $effect.root(() => {
					$effect(() => {
						store.setState({ value: read() });
					});
				});
			}
			return () => {
				unsubscribe();
				if (--subscribers === 0) stop?.();
			};
		}
	};
}

export function mountLegacy<Props extends Record<string, unknown>>(
	component: Component<Props>,
	target: HTMLElement,
	initial: ComponentProps<Component<Props>>
) {
	const props = $state({ ...initial });
	const instance = mount(component, { target, props });
	return {
		update(next: Props) {
			Object.assign(props, next);
		},
		destroy() {
			void unmount(instance);
		}
	};
}
