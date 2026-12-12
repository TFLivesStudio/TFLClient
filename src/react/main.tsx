import { createRoot } from 'react-dom/client';
import '../styles/global.css';
import '../styles/refresh.css';
import './styles.css';
import './home.css';
import './deck.css';
import './presentation.css';
import './pixel.css';
import './workspaces.css';
import './launcher.css';
import './pixel-finish.css';
import './responsive-fixes.css';
import './language-fonts.css';
import './pixel-reference.css';
import { App } from './App';

const target = document.getElementById('root');
if (!target) throw new Error('TFL Client root element is missing');
createRoot(target).render(<App />);
