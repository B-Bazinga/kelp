import { useImperativeHandle, useRef, type CSSProperties, type ReactNode, type Ref } from 'react';
import { art } from './engine';
import { Icon } from './Icon';
import { Otter } from './Otter';

const F = 14;
/** The island's outline as one line: flares, sides and corners together. One shape has no seams, at any size and while it moves. */
export const outline = (w: number, h: number, r: number) => {
  r = Math.min(r, h / 2, w / 2); const f = Math.min(F, Math.max(1, h - r));
  return `M${-f} -2V0A${f} ${f} 0 0 1 0 ${f}V${h - r}A${r} ${r} 0 0 0 ${r} ${h}H${w - r}A${r} ${r} 0 0 0 ${w} ${h - r}V${f}A${f} ${f} 0 0 1 ${w + f} 0V-2Z`;
};
export type Shape = { set: (w: number, h: number, r: number) => void };
type Props = { w: number; h: number; r: number; children?: ReactNode; className?: string; style?: CSSProperties; shape?: Ref<Shape> };
export function Island({ w, h, r, children, className = '', style, shape }: Props) {
  const box = useRef<HTMLDivElement>(null), path = useRef<SVGPathElement>(null), inn = useRef<HTMLDivElement>(null);
  useImperativeHandle(shape, () => ({
    set(w, h, r) { box.current!.style.width = w + 'px'; box.current!.style.height = h + 'px'; path.current!.setAttribute('d', outline(w, h, r)); inn.current!.style.borderRadius = `0 0 ${r}px ${r}px`; },
  }), []);
  return (
    <div ref={box} className={'isl ' + className} style={{ width: w, height: h, ...style }}>
      <svg className="shape" aria-hidden="true"><path ref={path} d={outline(w, h, r)} /></svg>
      <div ref={inn} className="inn" style={{ borderRadius: `0 0 ${r}px ${r}px` }}>{children}</div>
    </div>
  );
}

function Battery({ v = 82 }: { v?: number }) {
  return (
    <span className="bat"><em>{v}%</em>
      <svg width="25" height="12" viewBox="0 0 25 12" aria-hidden="true"><rect x=".75" y=".75" width="20.5" height="10.5" rx="3.6" fill="none" stroke="currentColor" strokeWidth="1.5" opacity=".75" /><rect x="22.5" y="4" width="2" height="4" rx="1" fill="currentColor" opacity=".75" /><rect x="2.75" y="2.75" width={(16.5 * v) / 100} height="6.5" rx="2" fill="currentColor" /></svg>
    </span>
  );
}
const TABS = ['music-notes-fill', 'tote-fill', 'camera-fill', 'timer-fill', 'terminal-window-fill', 'squares-four-fill'];
export function Bar({ on }: { on: number }) {
  return (
    <div className="bar" aria-hidden="true">
      {TABS.map((t, i) => <span key={t} className={i === on ? 'on' : ''}><Icon n={t} s={17} /></span>)}
      <span><Icon n="plus-bold" s={14} /></span><End />
    </div>
  );
}
/** What stands at the right end of the open island. */
export const End = () => <div className="end"><Battery /><Icon n="microphone-slash-fill" s={17} /><Icon n="bell-fill" s={16} /><Icon n="gear-six-fill" s={16} /><Icon n="power-fill" s={16} /></div>;

const WAVE = (() => { let s = 'M0 6'; for (let i = 0; i < 24; i++) s += `q15 ${i % 2 ? 5 : -5} 30 0`; return s; })();
export function PanelTime() {
  return (
    <><Bar on={3} />
      <svg className="tank" width="720" height="240" aria-hidden="true"><path d={WAVE + 'V240H0Z'} /><path className="line" d={WAVE} /></svg>
      <div className="swimmer"><Otter move="float" /></div>
      <div className="p-time"><span>Tea</span><b>2:40</b></div>
      <div className="p-keys">
        <div><i>5</i><i>25</i><i>50</i></div>
        <div><i className="wide">Pause</i><i className="wide">Add 5 min</i><i><Icon n="x-bold" s={13} /></i></div>
        <div className="field">25m tea, or at 17:30 call</div>
        <p><Icon n="hourglass-fill" s={14} />Focus<b>18:20</b><Icon n="x-bold" s={10} /></p><p><Icon n="bell-fill" s={14} />Call Mara<b>50:00</b><Icon n="x-bold" s={10} /></p>
      </div>
    </>
  );
}

export type TileData = { id: string; icon?: string; pic?: string; text?: string; code?: boolean; name: string; meta: string };
export function Tile({ t }: { t: TileData }) {
  return (
    <div className="tile">
      <div className={t.code ? 'pv code' : 'pv'}>{t.pic ? <img src={art(t.pic)} alt="" draggable={false} /> : t.icon ? <Icon n={t.icon} s={30} /> : <span>{t.text}</span>}</div>
      <b>{t.name}</b><small>{t.meta}</small>
    </div>
  );
}
export function PouchTop({ gone, press }: { gone: boolean; press: () => void }) {
  return <><Bar on={1} /><div className="p-filter"><i className="on">All</i><i>Files</i><i>Text</i><i>Code</i><i>Colours</i><button className={gone ? 'undo' : ''} onClick={press}><Icon n={gone ? 'arrow-counter-clockwise-bold' : 'trash-fill'} s={13} />{gone ? 'Undo' : 'Clear all'}</button><span className="field">Search<Icon n="magnifying-glass-bold" s={14} /></span></div></>;
}
