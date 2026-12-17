import { hydrateRoot } from 'react-dom/client';
import { Docs } from './Docs';
import { start } from './engine';
import './styles.css';
hydrateRoot(document.getElementById('root')!, <Docs />); start();
