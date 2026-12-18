// Every word of the guide. Docs.tsx draws it, and the search reads it too.
import type { ReactNode } from 'react';
import { GITHUB } from './config';
import { art } from './engine';
import { Icon } from './Icon';
import { Keys } from './Keys';

export type Part = { id: string; title: string; body: ReactNode };
export type Page = { id: string; title: string; /** Shorter, for the list on the left. */ short?: string; group: string; lead: string; move: string; first?: string; then?: string; intro?: ReactNode; parts: Part[] };

export const K = Keys;
const Steps = ({ children }: { children: ReactNode[] }) => <ol className="steps-list">{children.map((c, i) => <li key={i}><div>{c}</div></li>)}</ol>;
const Shot = ({ n, h = 560, alt, children }: { n: string; h?: number; alt: string; children?: ReactNode }) => <figure className="shot"><img src={art(n)} width={740} height={h / 2} alt={alt} loading="lazy" />{children && <figcaption>{children}</figcaption>}</figure>;
const Note = ({ i = 'info-fill', children }: { i?: string; children: ReactNode }) => <div className="note"><Icon n={i} s={20} /><div>{children}</div></div>;
/** Two columns: what you press or type, and what it does. */
const Rows = ({ head, rows }: { head: [string, string]; rows: [ReactNode, ReactNode][] }) => <table><thead><tr>{head.map(h => <th key={h} scope="col">{h}</th>)}</tr></thead><tbody>{rows.map(([a, b], i) => <tr key={i}><td>{a}</td><td>{b}</td></tr>)}</tbody></table>;
export const COMMANDS: [string, string][] = [['kelp open', 'Opens the island'], ['kelp pouch', 'Opens the Pouch, ready to pick from'], ['kelp snip', 'Takes a screenshot of a part of the screen'], ['kelp screenshot', 'Takes one of the whole screen'], ['kelp camera', 'Opens the camera'], ['kelp timer 25m tea', 'Starts a timer. 1h30, 90s and at 17:30 work too'], ['kelp settings', 'Opens settings'], ['kelp quit', 'Closes Kelp']];

/** `Get` is the download button, which is handed in because it knows where the installer is. `Copy` copies a line. */
export const pages = (Get: () => ReactNode, Copy: (p: { text: string }) => ReactNode): Page[] => [
  {
    id: 'start', group: 'Start here', title: 'Getting started', lead: 'From the download to your first open island, in about a minute.', move: 'idle', first: 'wave', then: 'wave', parts: [
      { id: 'install', title: 'Install Kelp', body: <><Steps>{[<><p>Download the installer and open it.</p><Get /></>, <p>Windows may say it does not know the app, because Kelp is new and not signed yet. Choose <b>More info</b>, then <b>Run anyway</b>.</p>, <p>Press <b>Install</b>. It takes a second or two and needs no administrator rights.</p>]}</Steps></> },
      { id: 'find', title: 'Find the island', body: <><p>Look at the top of your screen. The small black shape with Pebble asleep in it is Kelp. Click it to open it, or press <K k="Alt+Shift+K" /> from anywhere.</p><Shot n="doc_rest" h={250} alt="The resting island at the top of the screen: Pebble asleep beside the time." /></> },
      { id: 'startup', title: 'It starts by itself', body: <p>Kelp starts with Windows and stays in the background from then on. You never have to open it by hand. To change that, turn off <b>Start with Windows</b> in Settings, General, or in the menu you get when you right-click Pebble’s icon next to the clock.</p> },
    ],
  },
  {
    id: 'move', group: 'Start here', title: 'Move, hide and quit', lead: 'The island can hang anywhere, keep out of the way, or leave for the day.', move: 'swim', parts: [
      { id: 'drag', title: 'Put it somewhere else', body: <><p>Press on the island and drag. It follows your hand to any place on any screen and stays there.</p><Shot n="doc_free" h={250} alt="The island as a free pill, away from the top edge." /><ul><li>Bring it close to the top edge and it hangs itself up again. Near the middle it finds the exact centre.</li><li>While it is open, drag it by an empty part of the top bar.</li><li>Settings, General has fixed places too: left, centre and right.</li></ul></> },
      { id: 'tabs', title: 'Put the tabs in your order', body: <><p>Open the island and drag an icon in the top bar to the left or right. The others step aside, and the new order stays.</p><ul><li>The keys <K k="1" /> to <K k="9" /> follow your order, counted from the left.</li><li>Without a mouse: choose a tab with <K k="Tab" />, then press <K k="Shift+←" /> or <K k="Shift+→" />.</li><li>To take a tab out, right-click it. <a href="../widgets/#parts">More about that</a>.</li><li><b>Put everything back</b> in Settings, Widgets returns to the usual tabs and order.</li></ul></> },
      { id: 'hide', title: 'Keep it out of the way', body: <p>Kelp hides by itself for full-screen games, films and presentations. The switch is called <b>Hide for full-screen apps</b>, in Settings, General.</p> },
      { id: 'quit', title: 'Quit Kelp', body: <><p>Open the island, press the power button at the top right, then <b>Quit Kelp</b>.</p><p>The same choice is at the bottom left of Settings, and in the menu you get when you right-click the island or Pebble’s icon next to the clock.</p></> },
    ],
  },
  {
    id: 'music', group: 'Use it', title: 'Music and scenes', lead: 'Whatever is playing turns up in the island, with a record you can scratch.', move: 'dance', first: 'phones', intro: <><p>Play something in Spotify, a browser, a podcast app or any other player that tells Windows what it is playing. Kelp picks it up and shows the player’s own icon, so you can see where the sound comes from.</p><Shot n="doc_music" alt="The open island playing a song, with the cover and record on the left and lyrics on the right." /></>, parts: [
      { id: 'controls', title: 'Control the song', body: <ul><li><b>Drag the record</b> to move through the song. It scratches both ways.</li><li><b>Click the cover</b> to go to the player.</li><li><b>Two players at once?</b> The button beside the name switches between them.</li><li><b>The speaker button</b> opens a volume slider for each app.</li><li><b>The microphone button</b> shows or hides the lyrics.</li></ul> },
      { id: 'plays-on', title: 'Close the player, keep the music', body: <><p>Press the <b>X</b> of a window while it is playing, and only the window goes away. The music plays on and you control it from the island. The small eye button beside the player’s name does the same.</p><ul><li><b>The arrow</b> beside the name brings the window back, just as it was.</li><li><b>The cross</b> beside the name closes the player for good.</li><li>When Kelp quits, every window it put away comes back.</li></ul><Note><p>To close a player as usual, pause it first or press <K k="Alt+F4" />. To switch this off, turn off <b>Play on when its window is closed</b> in Settings, Music.</p></Note></> },
      { id: 'begin', title: 'Start music from the island', body: <><p>When nothing is playing, the music tab shows the last song you heard and the players on this PC. Press <b>Play in Spotify</b>, or whichever you use. Kelp opens the player, presses play and tucks itself away again.</p><Shot n="doc_quiet" alt="The music tab with nothing playing: the last song, and buttons for Spotify, Brave and Media Player." /><p>Some players wait for you the first time. Kelp then says so, and you press play there once.</p></> },
      { id: 'scenes', title: 'Change the scene', body: <><p>Four places can play behind the music, and all of them move with the sound. The picture button in the panel goes to the next one. <b>From the cover</b> uses the colours of the album instead.</p><div className="four">{(['sunset', 'aurora', 'reef', 'rain'] as const).map(n => <figure key={n}><i style={{ backgroundImage: `url(${art('stage_' + n)})` }} /><figcaption>{n[0].toUpperCase() + n.slice(1)}</figcaption></figure>)}</div></> },
      { id: 'own-scene', title: 'Use your own picture', body: <><Steps>{[<p>Open Settings, <b>Music</b> and press the plus after the last scene.</p>, <p>Choose a picture of any size or shape. Kelp cuts it to fit the panel and draws it in pixels, so it matches Pebble.</p>, <p>Choose what falls in front of it: fireflies, rain, snow or nothing. With a tall picture, choose whether the top, the middle or the bottom shows.</p>]}</Steps><Shot n="doc_scene" alt="The player in front of a picture of a kelp forest, with Pebble listening." /><p>Turn off <b>Pixels</b> to see the picture as it is. Kelp keeps its own copy, so you can move or delete the file.</p></> },
      { id: 'every-song', title: 'A new scene for every song', body: <p>Turn on <b>A new scene for every song</b> in Settings, Music. Kelp then goes through all the scenes, your own too, one for each song.</p> },
      { id: 'visualizer', title: 'Pick a visualizer', body: <p>The wave button changes how the sound is drawn: a ring around the record, a tide, or a bed of kelp. Settings, Music shows all three side by side. Turn off <b>Move with the sound</b> there to keep the picture still and use less power.</p> },
      { id: 'lyrics', title: 'Show lyrics', body: <><Note i="lock-fill"><p>Lyrics are off at first, because the title and artist have to be sent to lrclib.net to find the words. Turn them on with the microphone button in the player, or in Settings, Music.</p></Note><p>Kelp finds the words for most songs, videos on YouTube too. If it says that nobody has timed the words yet, you can <a href="https://lrclib.net">add them to lrclib.net</a> for everyone.</p></> },
    ],
  },
  {
    id: 'pouch', group: 'Use it', title: 'The Pouch', lead: 'Files you drop on the island, and everything you copied, in one place.', move: 'idle', first: 'wave', then: 'wave', intro: <Shot n="doc_pouch" alt="The Pouch, with a picture, a colour, a file and pieces of text side by side." />, parts: [
      { id: 'paste', title: 'Paste something you copied earlier', body: <Steps>{[<p>Press <K k="Alt+Shift+V" /> in any program.</p>, <p>Choose with the left and right arrow keys, or type to search.</p>, <p>Press <K k="Enter" />. Kelp goes back to your program and pastes it.</p>]}</Steps> },
      { id: 'files', title: 'Carry files', body: <p>Drag files to the island and let go. Later, drag them out into any window. Kelp remembers where they are and does not move or copy them.</p> },
      { id: 'clear', title: 'Clear it out', body: <><p>Rest the pointer on something and press the bin to take it out, or the pin to keep it. To take out more, open a section and press its button: <b>Clear files</b>, <b>Clear text</b>, <b>Clear code</b> or <b>Clear colours</b>. Under <b>All</b> it clears everything, and while you search it clears what was found.</p><ul><li>Pinned things always stay.</li><li><b>Undo</b> brings everything back for 12 seconds. After that it is gone for good.</li></ul></> },
      { id: 'kept', title: 'What is kept, and for how long', body: <><p>Text, code, links, colours and pictures you copy are kept for 30 days. Pin something to keep it for good. Settings, Pouch can make that 7 days, 90 days or forever, or stop keeping copies.</p><Note i="lock-fill"><p>Everything stays on your PC, locked to your Windows account. Password managers are skipped, and you can add any other program to skip in Settings, Pouch.</p></Note></> },
    ],
  },
  {
    id: 'camera', group: 'Use it', title: 'Screenshots and photos', lead: 'Take a part of the screen, all of it, or a quick photo.', move: 'idle', first: 'wave', then: 'groove', intro: <Shot n="doc_camera" alt="The camera tab, with buttons for a part of the screen, the whole screen and a photo." />, parts: [
      { id: 'part', title: 'Take a part of the screen', body: <Steps>{[<p>Press <K k="Alt+Shift+S" />. The screen freezes.</p>, <p>Drag over the part you want, click a window to take just that, or press <K k="Enter" /> for everything. <K k="Esc" /> cancels.</p>]}</Steps> },
      { id: 'photo', title: 'Take a photo', body: <><p>Open the camera tab and press <b>Turn it on</b>. Press the round button or <K k="Space" /> to take the photo.</p><p>The camera only runs while you can see its picture, and turns off when you leave the tab.</p></> },
      { id: 'where', title: 'Where pictures go', body: <p>Photos and screenshots go to the Pouch, the clipboard and <b>Pictures\Kelp</b>. Settings, Pouch can leave out the folder.</p> },
    ],
  },
  {
    id: 'timers', group: 'Use it', title: 'Timers', lead: 'The water drops as the time runs. Glance up, and you know.', move: 'float', intro: <Shot n="doc_time" alt="The clock tab: a tea timer with 2:40 left, Pebble floating on the water and two more timers." />, parts: [
      { id: 'begin', title: 'Start one', body: <><p>Open the clock tab and press 5, 25 or 50. Or type what you need:</p><Rows head={['Type', 'You get']} rows={[[<code>25m tea</code>, 'A countdown called Tea'], [<code>1h30 bread</code>, 'An hour and a half, called Bread'], [<code>90s</code>, 'A minute and a half'], [<code>at 17:30 call</code>, 'An alarm at half past five']]} /><p>Several timers can run together.</p></> },
      { id: 'focus', title: 'Focus and breaks', body: <p>Settings, Time sets how long a focus round and the break after it take. It starts at 25 and 5 minutes.</p> },
    ],
  },
  {
    id: 'agents', group: 'Use it', title: 'Coding agents', lead: 'See what Claude Code, Codex and Gemini CLI are doing, and answer without looking for the terminal.', move: 'work', intro: <Shot n="doc_agents" alt="The agents tab: Claude Code asks to run a command, with Allow and Deny." />, parts: [
      { id: 'connect', title: 'Connect an agent', body: <Steps>{[<p>Open Settings, <b>Agents</b> and press <b>Connect</b>.</p>, <p>Kelp shows the exact lines it will add to the agent’s settings file. Nothing is written before you agree, and a copy of the old file is kept.</p>, <p>Start a new session. With Codex, type <code>/hooks</code> once and approve them.</p>]}</Steps> },
      { id: 'answer', title: 'Answer a question', body: <><p>When an agent needs you, the island says so. Open it and press <b>Allow</b> or <b>Deny</b>.</p><Shot n="doc_waiting" h={250} alt="The closed island saying that Claude needs an answer." /><Note><p>Kelp never answers for you. Gemini only takes answers in its terminal.</p></Note></> },
      { id: 'left', title: 'See what is left of your plan', body: <><p>The agents tab shows how much of your Claude and Codex plans is left. Press the gauge beside <b>New session</b> for the big picture, with the time when each one is full again.</p><Shot n="doc_left" alt="What is left: bars of pixels for the Claude session, the Claude week and the Codex month." /><p>Green is plenty, gold is less than half, and orange means nearly empty. Kelp asks the <code>claude</code> and <code>codex</code> programs on this PC, only while the tab is open, and asking uses none of your plan. You can turn it off in Settings, Agents.</p></> },
      { id: 'new', title: 'Start a session from the island', body: <p>Press <b>New session</b> in the agents tab, choose a folder and say what it should do. This also works with OpenCode.</p> },
      { id: 'private', title: 'What leaves your PC', body: <p>Kelp itself sends nothing out. It talks to its helper over a private line that only your Windows account can open. Commands, prompts and answers stay on this PC.</p> },
    ],
  },
  {
    id: 'widgets', group: 'Use it', title: 'Widgets', lead: 'Take out the tabs you never use, and put in some that you will.', move: 'float', first: 'wave', then: 'wave', intro: <Shot n="doc_widgets" alt="The open island with nine tabs. The chosen one is a habit tracker." />, parts: [
      { id: 'parts', title: 'Take a tab out, or put it back', body: <><p>Right-click a tab in the open island and choose to take it out. Nothing in it is lost.</p><p>To get it back, open Settings, <b>Widgets</b>. Everything Kelp comes with has a switch there: Music, Pouch, Camera, Time, Agents and Home.</p></> },
      { id: 'library', title: 'Add one from the library', body: <><Steps>{[<p>Press the plus at the end of the tabs, or open Settings, <b>Widgets</b>.</p>, <p>Scroll to <b>Library</b> and press <b>Add</b> on one you like.</p>]}</Steps><p>You can also <a href="../../#widgets">try them all on our page</a> first and download one. Then choose <b>Open a file</b> in Settings, Widgets.</p></> },
      { id: 'claude', title: 'Let Claude make one', body: <><Steps>{[<p>Open Settings, <b>Widgets</b>.</p>, <p>Under <b>Make your own</b>, say what it should show, such as “the tides in Monterey as pixel waves”.</p>, <p>Press <b>Make it</b>. In about half a minute you see it working. Ask for changes until you like it, then add it.</p>]}</Steps><Note><p>This needs Claude Code on your PC and uses your own plan, about as much as one question.</p></Note></> },
      { id: 'chat', title: 'Or use any other chat', body: <p>Press <b>Copy the instructions</b>, paste them into a chat and say what you want. Copy its answer and press <b>Paste one</b>.</p> },
      { id: 'share', title: 'Share yours', body: <p>In Settings, Widgets, the arrow beside your widget saves it as a file. Drop that file on <a href="../../#widgets">the library</a> to try it, and choose <b>Send it to the library</b> to offer it to everyone.</p> },
      { id: 'safe', title: 'What a widget can do', body: <><p>A widget is a text file that says what to draw. It cannot run programs, read your files or see your other tabs.</p><p>Some ask a web address for numbers, such as exchange rates. Those name the address before you add them, and ask only while you look at them.</p></> },
      { id: 'format', title: 'Write one by hand', body: <p>It is a short piece of JSON. <a href={GITHUB + '/blob/main/widgets/FORMAT.md'}>The format on one page</a> lists everything that can be drawn, and the files in the library are good ones to start from.</p> },
    ],
  },
  {
    id: 'notes', group: 'Use it', title: 'Notifications', lead: 'A few seconds at the top of the screen, and then out of the way.', move: 'groove', parts: [
      { id: 'what', title: 'What you see', body: <><p>When a timer ends, an agent finishes or the battery runs low, the island grows for a few seconds and says so.</p><Shot n="doc_notes" h={250} alt="The island saying that a screenshot was saved in the Pouch and Pictures." /><p>Rest the pointer on it to keep it open, or press the cross to put it away. Everything is kept behind the bell.</p></> },
      { id: 'choose', title: 'Choose what may speak up', body: <p>Settings, Notifications has a switch for timers, agents, the battery, copies and new songs, and sets how long each one stays. Turn on <b>Quiet</b> to send them all straight behind the bell.</p> },
    ],
  },
  {
    id: 'keys', group: 'Look it up', title: 'Shortcuts', lead: 'Three keys work anywhere. The rest work while the island is open.', move: 'idle', first: 'wave', then: 'wave', parts: [
      { id: 'anywhere', title: 'Anywhere in Windows', body: <><Rows head={['Press', 'To']} rows={[[<K k="Alt+Shift+K" />, 'Open or close the island'], [<K k="Alt+Shift+V" />, 'Open the Pouch, ready to pick from'], [<K k="Alt+Shift+S" />, 'Take a screenshot']]} /><p>To change one, open Settings, Shortcuts, click it and press the keys you want.</p></> },
      { id: 'open', title: 'While the island is open', body: <Rows head={['Press', 'To']} rows={[[<><K k="1" /> to <K k="9" /></>, 'Go to a tab, counted from the left'], [<><K k="Shift+←" /> <K k="Shift+→" /></>, 'Move the chosen tab'], [<K k="Space" />, 'Play and pause, or take the photo'], [<K k="Esc" />, 'Close the island']]} /> },
      { id: 'in-pouch', title: 'In the Pouch', body: <Rows head={['Press', 'To']} rows={[[<><K k="←" /> <K k="→" /></>, 'Choose'], [<K k="Enter" />, 'Paste it into the program you came from'], [<K k="Delete" />, 'Take it out'], [<K k="Ctrl+P" />, 'Pin or unpin it'], [<K k="Ctrl+Z" />, 'Bring back what you took out'], ['Any letter', 'Search']]} /> },
    ],
  },
  {
    id: 'line', group: 'Look it up', title: 'Command line', lead: 'A small command for scripts, or for a key of your own.', move: 'work', parts: [
      { id: 'commands', title: 'Commands', body: <><p>The installer adds a <code>kelp</code> command. Open a new terminal after installing, so Windows finds it.</p><table className="cmds"><thead><tr><th scope="col">Command</th><th scope="col">What it does</th><th><span className="sr">Copy</span></th></tr></thead><tbody>{COMMANDS.map(([c, t]) => <tr key={c}><td><code>{c}</code></td><td>{t}</td><td><Copy text={c} /></td></tr>)}</tbody></table></> },
      { id: 'scripts', title: 'Use it in a script', body: <><p>This starts a timer when a long build begins, and takes a screenshot when it ends.</p><div className="code"><pre><code>{'kelp timer 10m build\ncargo build --release\nkelp screenshot'}</code></pre><Copy text={'kelp timer 10m build\ncargo build --release\nkelp screenshot'} /></div><p>If Kelp is not running, the command says so and ends with an error, so a script can tell.</p></> },
    ],
  },
  {
    id: 'help', group: 'Look it up', title: 'When something is off', short: 'Troubleshooting', lead: 'The usual reasons, and what to do about them.', move: 'sleep', first: 'nap', parts: [
      { id: 'no-music', title: 'Nothing shows up when I play music', body: <p>Press one of the players in the music tab, or start a song in the player itself. Some only tell Windows about a song after you press play again. If no player shows up at all, sign out of Windows and back in.</p> },
      { id: 'no-key', title: 'A shortcut does nothing', body: <p>Another program may have taken it. Settings, Shortcuts tells you when that is so, and lets you choose different keys.</p> },
      { id: 'no-camera', title: 'The camera does not start', body: <p>Close other programs that use it, and check that Windows Settings, Privacy, Camera allows desktop apps.</p> },
      { id: 'stopped', title: 'Kelp stopped', body: <p>It starts itself again and writes what went wrong to <code>crash.txt</code> in <code>%APPDATA%\Kelp</code>. Please <a href={GITHUB + '/issues'}>send it to us</a>.</p> },
    ],
  },
];

/** The words inside a piece of the guide, for the search. */
export function words(n: ReactNode): string {
  if (n === null || n === undefined || typeof n === 'boolean') return ''; if (typeof n === 'string' || typeof n === 'number') return String(n); if (Array.isArray(n)) return n.map(words).join(' ');
  const p = (n as { props?: Record<string, ReactNode> }).props; if (!p) return ''; return [p.k, p.head, p.rows, p.children].map(words).join(' ').replace(/\s+/g, ' ').replace(/ ([.,])/g, '$1').trim();
}
