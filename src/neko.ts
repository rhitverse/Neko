import { convertFileSrc, invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { useEffect, useState } from 'react';

export type Movement = 'still' | 'drift' | 'snow' | 'rain' | 'mist' | 'stars';

export type Wallpaper = {
  id: string;
  name: string;
  kind: 'video' | 'picture';
  origin: 'starter' | 'saved' | 'own';
  file: string;
  still: string;
  thumb: string;
  credit: string;
  movement: Movement;
  start: number;
  end: number;
  liked: boolean;
};

export type Settings = {
  openAtLogin: boolean;
  onBattery: 'pauseWhenLow' | 'pause' | 'keepPlaying';
  whenCovered: 'pauseThatDisplay' | 'pauseAll' | 'keepPlaying';
  sound: boolean;
  volume: number;
  speed: number;
  fadeSeconds: number;
  appearance: 'system' | 'light' | 'dark' | 'sakura' | 'ocean' | 'forest';
  notifications: { downloadDone: boolean; wallpaperApplied: boolean; wallpaperProblem: boolean };
  setSystemPicture: boolean;
};

export type Display = { id: string; name: string; w: number; h: number };

export type View = {
  library: { wallpapers: Wallpaper[]; showing: Record<string, string>; latest: string | null; playing: boolean; welcomed: boolean; settings: Settings };
  displays: Display[];
  resting: Record<string, 'you' | 'covered' | 'battery'>;
  folder: string;
  version: string;
  system: 'macos' | 'windows' | 'linux' | 'android';
};

export type Found = { id: string; name: string; kind: 'video' | 'picture'; credit: string; preview: string; file: string };

export const neko = {
  state: () => invoke<View>('state'),
  put: (displays: string[], wallpaper: string) => invoke('put', { displays, wallpaper }),
  play: (playing: boolean) => invoke('play', { playing }),
  like: (id: string, liked: boolean) => invoke('like', { id, liked }),
  keep: (wallpaper: Wallpaper) => invoke('keep', { wallpaper }),
  remove: (id: string) => invoke('remove', { id }),
  setSettings: (settings: Settings) => invoke<boolean>('set_settings', { settings }),
  search: (words: string, kind: Found['kind']) => invoke<Found[]>('search', { words, kind }),
  videoOf: (found: Found) => invoke<string>('video_of', { found }),
  fetch: (found: Found) => invoke<Wallpaper>('fetch', { found }),
  notificationStatus: () => invoke<boolean>('android_notification_status'),
  openNotificationSettings: () => invoke('open_android_notification_settings'),
  openDeveloperRepository: () => invoke('open_developer_repository'),
  notifyAndroid: (event: 'downloadDone' | 'wallpaperProblem', name: string) => invoke<boolean>('notify_android', { event, name }),
  setSound: (sound: boolean, volume: number, isFinal: boolean) => invoke('set_sound', { sound, volume, isFinal }),
  applyAndroidWallpaper: (wallpaper: { file: string; name: string; kind: Wallpaper['kind']; start: number; end: number; sound: boolean; volume: number }) => invoke<boolean>('apply_android_wallpaper', wallpaper),
  pickAndroidFiles: () => invoke<string[]>('pick_android_files'),
  bringInAndroidFiles: (paths: string[]) => invoke<{ wallpapers: Wallpaper[]; refused: string[] }>('bring_in_android_files', { paths }),
  bringIn: (paths: string[]) => invoke<{ wallpapers: Wallpaper[]; refused: string[] }>('bring_in', { paths }),
  saveStill: async (id: string, picture: Blob, system: View['system']) => {
    const bytes = new Uint8Array(await picture.arrayBuffer());
    if (system === 'android') {
      let binary = '';
      for (let offset = 0; offset < bytes.length; offset += 0x8000) {
        binary += String.fromCharCode(...bytes.subarray(offset, offset + 0x8000));
      }
      return invoke<string>('save_still_android', { id, picture: btoa(binary) });
    }
    return invoke<string>('save_still', bytes, { headers: { wallpaper: id } });
  },
};

export function useNeko() {
  const [view, setView] = useState<View>();
  useEffect(() => {
    neko.state().then(setView);
    const stop = listen<View>('changed', (event) => setView(event.payload));
    return () => { stop.then((off) => off()); };
  }, []);
  return view;
}

export const link = (view: View, file: string) => convertFileSrc(`${view.folder}/${file}`);
export const shownOn = (view: View, display: string) => view.library.wallpapers.find((w) => w.id === (view.library.showing[display] ?? view.library.latest));

const MOVEMENT_NAMES: Record<Movement, string> = { still: 'Still', drift: 'Drift', snow: 'Snow', rain: 'Rain', mist: 'Mist', stars: 'Stars' };
export const MOVEMENTS = Object.entries(MOVEMENT_NAMES) as [Movement, string][];

export function about(w: Wallpaper) {
  const what = w.kind === 'video' ? 'Video' : MOVEMENT_NAMES[w.movement];
  return w.origin === 'own' ? `Your ${w.kind}` + (w.kind === 'picture' ? `  ·  ${what}` : '') : `${what}  ·  ${w.credit}`;
}
