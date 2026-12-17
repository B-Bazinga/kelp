import { hydrateRoot } from 'react-dom/client';
import { App } from './App';
import { start } from './engine';
import './styles.css';
hydrateRoot(document.getElementById('root')!, <App />); start();
