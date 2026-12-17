import { renderToString } from 'react-dom/server';
import { App } from './App';
import { Docs } from './Docs';
export const home = () => renderToString(<App />);
export const docs = () => renderToString(<Docs />);
