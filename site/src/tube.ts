// The real song, played by YouTube's own player. Nothing of YouTube loads until somebody presses play,
// and the player stays in sight while it plays, as YouTube asks of every embed.
type Player = { playVideo(): void; pauseVideo(): void; seekTo(s: number, ahead: boolean): void; getCurrentTime(): number; getDuration(): number; destroy(): void };
type YT = { Player: new (el: HTMLElement, o: object) => Player; PlayerState: { PLAYING: number } };
declare global { interface Window { YT?: YT; onYouTubeIframeAPIReady?: () => void } }

export const SONG = { id: 'cxmGhRjXx9k', title: 'Love Is A Long Road', full: "Love Is A Long Road (From 'GTA 6') - Epic Version", by: 'Baltic House Orchestra', len: 248 };

let api: Promise<YT> | null = null, player: Player | null = null, ready = false;
const subs = new Set<() => void>();
export const tube = { open: false, playing: false, at: 0, failed: 0 };
const tell = () => subs.forEach(f => f());
export const watch = (f: () => void) => { subs.add(f); return () => { subs.delete(f); }; };

function load(): Promise<YT> {
  return (api ??= new Promise(done => {
    if (window.YT?.Player) return done(window.YT);
    window.onYouTubeIframeAPIReady = () => done(window.YT!);
    const s = document.createElement('script'); s.src = 'https://www.youtube.com/iframe_api'; document.head.append(s);
  }));
}

/** Starts the song, opening the player the first time. `place` is where its frame goes. */
export async function play(place: HTMLElement) {
  tube.open = true; tell();
  if (player && ready) { player.playVideo(); return; }
  if (player) return;
  const yt = await load(), el = document.createElement('div'); place.replaceChildren(el);
  player = new yt.Player(el, {
    host: 'https://www.youtube-nocookie.com', videoId: SONG.id, width: '100%', height: '100%',
    playerVars: { autoplay: 1, playsinline: 1, rel: 0, modestbranding: 1 },
    events: {
      onReady: () => { ready = true; player!.playVideo(); },
      onStateChange: (e: { data: number }) => { tube.playing = e.data === yt.PlayerState.PLAYING; tell(); },
      // 101 and 150: the owner does not let this page play it. Then the card offers YouTube Music instead.
      onError: (e: { data: number }) => { tube.failed = e.data; tube.playing = false; tell(); },
    },
  });
}
export function pause() { if (player && ready) player.pauseVideo(); }
export function seek(s: number) { if (player && ready) player.seekTo(s, true); }
/** Where the song is, read from the player. */
export function now() { if (player && ready) tube.at = player.getCurrentTime() || 0; return tube.at; }
export function close() { player?.destroy(); player = null; ready = false; tube.open = tube.playing = false; tube.at = 0; tube.failed = 0; tell(); }
