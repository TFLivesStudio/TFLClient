/** Shared animation clock. RAF is preferred, but WebView2 may stop delivering
 * RAF while its window is occluded or classified as background. A monotonic
 * timer watchdog keeps the mounted renderers advancing independently of that
 * classification. No OS motion preference is consulted here. */
type Subscriber = {
	run: (delta: number, now: number, elapsed: number) => void;
	fps: number;
	last: number;
};
const subscribers = new Set<Subscriber>();
let frame: number | null = null;
let watchdog: ReturnType<typeof setTimeout> | undefined;
let lastRaf = 0;
function dispatch(now: number) {
	for (const s of [...subscribers]) {
		if (!subscribers.has(s)) continue;
		const elapsed = now - s.last;
		if (elapsed + 1 >= 1000 / s.fps) {
			s.last = now;
			try {
				s.run(Math.min(elapsed / 1000, 0.1), now, elapsed / 1000);
			} catch (error) {
				subscribers.delete(s);
				console.error('[FrameClock] Subscriber failed', error);
			}
		}
	}
}
function scheduleRaf() {
	if (frame !== null || !subscribers.size || typeof requestAnimationFrame !== 'function') return;
	frame = requestAnimationFrame((timestamp) => {
		frame = null;
		lastRaf = performance.now();
		dispatch(Number.isFinite(timestamp) ? timestamp : lastRaf);
		scheduleRaf();
	});
}
function scheduleWatchdog() {
	if (watchdog !== undefined || !subscribers.size) return;
	watchdog = setTimeout(
		() => {
			watchdog = undefined;
			const now = performance.now();
			if (now - lastRaf >= 100) {
				dispatch(now);
				// A compositor can abandon a queued RAF. Re-arm it, but only once per
				// watchdog tick; per-subscriber timestamps prevent duplicate frames.
				if (frame !== null) cancelAnimationFrame(frame);
				frame = null;
				scheduleRaf();
			}
			scheduleWatchdog();
		},
		performance.now() - lastRaf >= 100 ? 40 : 100
	);
}
export function subscribeFrame(run: Subscriber['run'], fps = 24) {
	const now = performance.now();
	const s = { run, fps: Math.max(1, Math.min(60, fps)), last: now };
	if (!subscribers.size) lastRaf = now;
	subscribers.add(s);
	scheduleRaf();
	scheduleWatchdog();
	return () => {
		subscribers.delete(s);
		if (!subscribers.size) {
			if (frame !== null) cancelAnimationFrame(frame);
			frame = null;
			clearTimeout(watchdog);
			watchdog = undefined;
		}
	};
}
export function frameSubscriberCount() {
	return subscribers.size;
}
