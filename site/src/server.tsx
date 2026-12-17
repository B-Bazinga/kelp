import { renderToString } from 'react-dom/server';
import { App } from './App';
import { Docs, guide } from './Docs';
export const home = () => renderToString(<App />);
export const docs = (id: string) => renderToString(<Docs id={id} />);
export const list = () => guide().map(p => ({ id: p.id, title: p.title, lead: p.lead, move: p.first ?? p.move }));
