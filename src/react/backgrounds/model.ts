import { convertFileSrc } from '@tauri-apps/api/core';
import { create } from 'zustand';
import { getCustomWallpaperPath } from '$lib/api';
import catalog from './catalog.json';

export const defaultBackground = '/scenes/lobby-dusk.png';
const KEY = 'tfl-background-v1';
const builtin = 'static:dusk';
const legacy = 'static:legacy';
export type BackgroundTab = 'static' | 'animated';

interface Upload {
	id: string;
	name: string;
	url: string;
}
interface SavedUpload {
	id: string;
	name: string;
	image: Blob;
}
interface BackgroundState {
	paused: boolean;
	selection: string;
	uploads: Upload[];
	ready: boolean;
}

export const useBackground = create<BackgroundState>(() => ({
	selection: builtin,
	paused: false,
	uploads: [],
	ready: false
}));

function openDatabase(): Promise<IDBDatabase> {
	return new Promise((resolve, reject) => {
		const request = indexedDB.open('tfl-launcher-backgrounds', 1);
		request.onupgradeneeded = () => request.result.createObjectStore('images', { keyPath: 'id' });
		request.onsuccess = () => resolve(request.result);
		request.onerror = () => reject(request.error);
	});
}

async function accessImages<T>(
	mode: IDBTransactionMode,
	operation: (store: IDBObjectStore) => IDBRequest<T>
): Promise<T> {
	const db = await openDatabase();
	try {
		return await new Promise<T>((resolve, reject) => {
			const transaction = db.transaction('images', mode);
			const request = operation(transaction.objectStore('images'));
			transaction.oncomplete = () => resolve(request.result);
			transaction.onerror = () => reject(transaction.error);
			transaction.onabort = () => reject(transaction.error);
		});
	} finally {
		db.close();
	}
}

export function animatedId(selection: string) {
	if (!selection.startsWith('animated:')) return null;
	const id = selection.slice(9);
	return catalog.some((entry) => entry.id === id) ? id : null;
}

export function chooseBackground(selection: string) {
	localStorage.setItem(KEY, selection);
	useBackground.setState({ selection, paused: false });
}

let initialization: Promise<void> | undefined;
export function loadBackgrounds() {
	initialization ??= (async () => {
		const stored = localStorage.getItem(KEY);
		const records: SavedUpload[] = await accessImages('readonly', (store) => store.getAll()).catch(
			() => []
		);
		const uploads = records.map(({ id, name, image }) => ({
			id,
			name,
			url: URL.createObjectURL(image)
		}));
		if ((!stored && localStorage.getItem('tfl-wallpaper') === 'custom') || stored === legacy) {
			const path = await getCustomWallpaperPath().catch(() => null);
			if (path) uploads.push({ id: legacy, name: 'Wallpaper', url: convertFileSrc(path) });
		}
		const selected = stored ?? (uploads.some(({ id }) => id === legacy) ? legacy : builtin);
		const selection =
			animatedId(selected) || uploads.some(({ id }) => id === selected) ? selected : builtin;
		useBackground.setState({ ready: true, uploads, selection });
	})();
	return initialization;
}

export async function importBackground(file: File) {
	if (file.size > 32 * 1024 * 1024) throw new Error('32 MB');
	const bitmap = await createImageBitmap(file);
	let image: Blob;
	try {
		const canvas = document.createElement('canvas');
		const scale = Math.min(1, 4096 / Math.max(bitmap.width, bitmap.height));
		canvas.width = Math.max(1, Math.round(bitmap.width * scale));
		canvas.height = Math.max(1, Math.round(bitmap.height * scale));
		const context = canvas.getContext('2d');
		if (!context) throw new Error('Canvas unavailable');
		context.drawImage(bitmap, 0, 0, canvas.width, canvas.height);
		image = await new Promise<Blob>((resolve, reject) => {
			canvas.toBlob(
				(blob) => (blob ? resolve(blob) : reject(new Error('Image encoding failed'))),
				'image/webp',
				0.92
			);
		});
	} finally {
		bitmap.close();
	}
	const record = {
		id: 'static:' + crypto.randomUUID(),
		name: file.name.replace(/\.[^.]+$/, ''),
		image
	};
	await accessImages('readwrite', (store) => store.add(record));
	useBackground.setState((state) => ({
		uploads: [
			...state.uploads,
			{ id: record.id, name: record.name, url: URL.createObjectURL(image) }
		]
	}));
	chooseBackground(record.id);
}

export async function removeBackground(upload: Upload) {
	if (useBackground.getState().selection === upload.id) chooseBackground(builtin);
	if (upload.id === legacy) localStorage.removeItem('tfl-wallpaper');
	else await accessImages('readwrite', (store) => store.delete(upload.id));
	URL.revokeObjectURL(upload.url);
	useBackground.setState((state) => ({
		uploads: state.uploads.filter(({ id }) => id !== upload.id)
	}));
}

export function staticUrl(selection: string, uploads: Upload[]) {
	return uploads.find(({ id }) => id === selection)?.url ?? defaultBackground;
}

export const builtinBackground = builtin;
