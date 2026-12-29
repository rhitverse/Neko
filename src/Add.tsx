import { open } from '@tauri-apps/plugin-dialog';
import { Icon } from './Icon';
import { neko, type View } from './neko';

const ENDINGS = ['mp4', 'mov', 'm4v', 'jpg', 'jpeg', 'png', 'webp'];

function Screens() {
  return <div className="screens" aria-hidden="true"><i style={{ width: 178, height: 114 }} /><i style={{ width: 228, height: 130 }}><Icon name="down" size={44} /></i><i style={{ width: 82, height: 142 }} /></div>;
}

export function Add({ bringIn, isBusy, system, onError }: { bringIn: (paths: string[]) => Promise<void>; isBusy: boolean; system: View['system']; onError: (message: string) => void }) {
  const isAndroid = system === 'android';
  const pick = async (directory: boolean) => {
    try {
      if (system === 'android') {
        if (directory) return;
        const paths = await neko.pickAndroidFiles();
        if (paths.length) await bringIn(paths);
        return;
      }
      const picked = await open(directory ? { directory: true } : { multiple: true, filters: [{ name: 'Videos and pictures', extensions: ENDINGS }] });
      if (picked) await bringIn([picked].flat());
    } catch (problem) {
      console.error(problem);
      onError(problem instanceof Error ? problem.message : 'Neko could not read that selection.');
    }
  };
  return (
    <div className="add" aria-busy={isBusy}>
      <Screens />
      <h1>{isAndroid ? 'Add a wallpaper' : 'Drop it anywhere'}</h1>
      <p>{isAndroid ? 'Choose videos or pictures from your phone. They stay on your phone and are never uploaded.' : 'A video or a picture. It stays on this computer and is never uploaded.'}</p>
      <div className="row"><button className="main" disabled={isBusy} onClick={() => pick(false)}>{isBusy ? (isAndroid ? 'Importing…' : 'Adding') : 'Choose files'}</button>{!isAndroid && <button className="soft" disabled={isBusy} onClick={() => pick(true)}>Choose a folder</button>}</div>
    </div>
  );
}

export function DropHint({ isOn, display }: { isOn: boolean; display?: string }) {
  return <div className={'drop' + (isOn ? ' on' : '')} aria-hidden="true"><Screens /><h1>{display ? `Put it on ${display}` : 'Let go to add it'}</h1><p>{display ? 'It starts playing straight away' : 'Or drop it on one of your displays below'}</p></div>;
}
