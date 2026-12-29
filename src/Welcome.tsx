import { link, neko, type View, type Wallpaper } from './neko';

export function Welcome({ view, pick, add }: { view: View; pick: (w: Wallpaper) => void; add: () => void }) {
  const { settings, wallpapers } = view.library;
  return (
    <div className="welcome">
      <h1>Pick your first wallpaper</h1>
      <p>These come with Neko. Find more in Explore, or bring your own.</p>
      <div className="first">{wallpapers.slice(0, 6).map((w) => <button key={w.id} onClick={() => pick(w)}><img src={link(view, w.thumb)} alt="" /><b>{w.name}</b></button>)}</div>
      <div className="row"><button className="soft" onClick={add}>Use my own file</button>{view.system !== 'android' && <button className="soft" aria-pressed={settings.openAtLogin} onClick={() => neko.setSettings({ ...settings, openAtLogin: !settings.openAtLogin })}>{settings.openAtLogin ? 'Opens when I log in' : 'Only opens when I ask'}</button>}</div>
    </div>
  );
}
