export interface ContextMenuItem {
	id: string;
	label: string;
	icon?: typeof import('lucide-svelte').Boxes;
	danger?: boolean;
	/** Devuelve una promesa: el ítem muestra un spinner mientras corre y
	 * "✓" un momento al terminar, sin cerrar el menú de golpe — pensado
	 * para acciones de fondo (crear acceso directo, exportar) que no
	 * tienen otro lugar donde mostrar su resultado. El valor resuelto
	 * (si lo hay) no se usa, así que cualquier promesa sirve. */
	run: () => unknown;
}
