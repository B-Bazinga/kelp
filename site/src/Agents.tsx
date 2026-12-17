import { useState, type CSSProperties } from 'react';
import { Icon } from './Icon';
import { Bar, Island } from './Island';
import { live } from './live';
import { Otter } from './Otter';

/** What is left of a plan, as two rows of pixels. Gold is below half, as in the app. */
const Meter = ({ n, v }: { n: string; v: number }) => <p><Icon n="simple-icons_claude" s={14} />{n}<i className={v > 50 ? 'ok' : ''} style={{ '--v': Math.round(v * 0.13) } as CSSProperties} /><b>{v}%</b></p>;
export function Agents() {
  const [answer, setAnswer] = useState<null | 'yes' | 'no'>(null), [hop, setHop] = useState(0);
  const say = (a: null | 'yes' | 'no') => { setAnswer(a); live.answered = !!a; if (a === 'yes') setHop(h => h + 1); };
  return <section id="agents"><div className="w"><div className="top"><h2>Your agent has<br />a question</h2><p className="lead">Claude Code, Codex and Gemini CLI report in. When one gets stuck, answer from the island and stay where you are. It also shows how much of your plan is left.</p></div>
    <div className="row"><div className="stand"><Otter move={answer ? 'idle' : 'work'} then="wave" hops hop={hop} /></div><div className="fit ask"><Island w={680} h={236} r={32}><Bar on={4} />
      <div className={'q' + (answer ? ' gone' : '')} inert={!!answer}><div className="who"><span><Icon n="simple-icons_claude" s={17} /></span><b>Claude Code</b><small>paperboat</small><em>Needs an answer</em></div><p>Run a command in paperboat</p><code>npm run db:migrate -- --env staging</code><div className="acts"><button className="yes" onClick={() => say('yes')}>Allow</button><button onClick={() => say('no')}>Deny</button><span>Go to terminal</span></div></div>
      <div className={'res' + (answer ? ' in' : '')} aria-live="polite" inert={!answer}><b>{answer === 'no' ? 'Claude stopped there' : 'Migration finished'}</b><span>{answer === 'no' ? 'Nothing was run. It is waiting for your next message.' : '4 tables changed on staging. Claude is carrying on.'}</span><button onClick={() => say(null)}>Ask me again</button></div>
      <div className="others"><div><Icon n="simple-icons_openai" s={18} /><p><b>Codex</b> tidepool<br />Editing src/router.ts</p></div><div className="left"><Meter n="Session" v={41} /><Meter n="Week" v={78} /></div><span>New session</span><Icon n="gauge-fill" s={17} /></div>
    </Island></div></div></div></section>;
}
