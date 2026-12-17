import { hydrateRoot } from 'react-dom/client';
import { Docs } from './Docs';
import { start } from './engine';
import './styles.css';
import './docs.css';
const root = document.getElementById('root')!; hydrateRoot(root, <Docs id={root.dataset.page || 'start'} />); start();
