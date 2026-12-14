import { useState, useEffect } from 'react';
import { engineIcon, engineIconRemote } from './engineIcons';
export function EngineIcon({ id }: { id: string }) {
	const [remote, setRemote] = useState(false),
		[failed, setFailed] = useState(false);
	useEffect(() => {
		setRemote(false);
		setFailed(false);
	}, [id]);
	const src = remote ? engineIconRemote(id) : engineIcon(id);
	return src && !failed ? (
		<img
			className="engine-logo"
			src={src}
			alt=""
			onError={() => (remote ? setFailed(true) : setRemote(true))}
		/>
	) : (
		<span className="engine-logo engine-logo-fallback" aria-hidden="true">
			{id.slice(0, 1).toUpperCase()}
		</span>
	);
}
