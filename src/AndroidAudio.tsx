import { useState } from 'react';
import { neko, type Settings } from './neko';

export function AndroidAudio({ settings, onError }: { settings: Settings; onError: (message: string) => void }) {
  const [moving, setMoving] = useState<number>();
  const level = moving ?? (settings.sound ? settings.volume : 0);
  const update = (value: number, isFinal: boolean) => {
    void neko.setSound(value > 0, value || settings.volume, isFinal).catch((problem: unknown) => {
      onError(`Neko could not update video audio: ${problem instanceof Error ? problem.message : String(problem)}`);
    });
  };
  const settle = () => {
    if (moving === undefined) return;
    update(moving, true);
    setMoving(undefined);
  };
  return (
    <div className="android-audio">
      <span>Video sound</span>
      <button className="word" aria-label="Toggle video sound" aria-pressed={settings.sound} onClick={() => update(settings.sound ? 0 : (settings.volume || 0.5), true)}>{settings.sound ? 'on' : 'off'}</button>
      <input type="range" aria-label="Video volume" min={0} max={1} step={0.01} value={level} onChange={(event) => {
        const value = Number(event.target.value);
        setMoving(value);
        update(value, false);
      }} onPointerUp={settle} onPointerCancel={settle} onKeyUp={settle} onBlur={settle} />
    </div>
  );
}
