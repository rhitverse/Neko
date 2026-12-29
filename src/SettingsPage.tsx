import { useEffect, useState } from 'react';
import forestArt from './assets/themes/forest.png';
import oceanArt from './assets/themes/ocean.png';
import sakuraArt from './assets/themes/sakura.png';
import { neko, type Settings, type View } from './neko';

type Choice<K extends keyof Settings> = [Settings[K], string][];

const LOGIN: Choice<'openAtLogin'> = [[true, 'when I log in'], [false, 'only when I ask']];
const PICTURE: Choice<'setSystemPicture'> = [[true, 'use a still from it'], [false, 'leave it alone']];
const FADE: Choice<'fadeSeconds'> = [[1.2, 'smoothly'], [0.5, 'quickly'], [2.5, 'slowly'], [0, 'not at all']];
const SPEED: Choice<'speed'> = [[1, 'normal'], [0.5, 'half'], [2, 'double']];
const SOUND: Choice<'sound'> = [[false, 'off'], [true, 'on']];
const BATTERY: Choice<'onBattery'> = [['pauseWhenLow', 'below 20% battery'], ['pause', 'whenever unplugged'], ['keepPlaying', 'never on battery']];
const COVERED: Choice<'whenCovered'> = [['pauseThatDisplay', 'rest that display'], ['pauseAll', 'rest every display'], ['keepPlaying', 'keep playing']];
const APPEARANCE: { value: Settings['appearance']; label: string; art?: string }[] = [
  { value: 'system', label: 'System' },
  { value: 'light', label: 'Light' },
  { value: 'dark', label: 'Midnight' },
  { value: 'sakura', label: 'Sakura', art: sakuraArt },
  { value: 'ocean', label: 'Ocean', art: oceanArt },
  { value: 'forest', label: 'Forest', art: forestArt },
];
const NOTIFICATIONS: [keyof Settings['notifications'], string][] = [
  ['downloadDone', 'Explore wallpaper download finishes'],
  ['wallpaperApplied', 'Wallpaper is applied on your phone'],
  ['wallpaperProblem', 'Wallpaper playback problem'],
];

export function SettingsPage({ view, onError }: { view: View; onError: (message: string) => void }) {
  const { settings } = view.library;
  const [notificationsAllowed, setNotificationsAllowed] = useState(true);
  const [updatingNotifications, setUpdatingNotifications] = useState(false);
  const [themesOpen, setThemesOpen] = useState(false);
  const [feedbackOpen, setFeedbackOpen] = useState(false);
  const [feedbackRating, setFeedbackRating] = useState(0);
  const [review, setReview] = useState('');
  const [aboutOpen, setAboutOpen] = useState(false);

  const refreshNotificationPermission = async () => {
    try {
      setNotificationsAllowed(await neko.notificationStatus());
    } catch (problem) {
      onError(`Neko could not check notification permission: ${problem instanceof Error ? problem.message : String(problem)}`);
    }
  };

  useEffect(() => {
    if (view.system !== 'android') return;
    void refreshNotificationPermission();
    const onFocus = () => { void refreshNotificationPermission(); };
    const onVisibility = () => { if (document.visibilityState === 'visible') onFocus(); };
    window.addEventListener('focus', onFocus);
    document.addEventListener('visibilitychange', onVisibility);
    return () => {
      window.removeEventListener('focus', onFocus);
      document.removeEventListener('visibilitychange', onVisibility);
    };
  }, [view.system]);

  if (view.system === 'android') {
    const activeTheme = APPEARANCE.find(({ value }) => value === settings.appearance) ?? APPEARANCE[0];
    const updateSettings = async (next: Settings) => {
      try {
        setNotificationsAllowed(await neko.setSettings(next));
      } catch (problem) {
        onError(`Neko could not update settings: ${problem instanceof Error ? problem.message : String(problem)}`);
      }
    };
    const toggleSound = async () => {
      try {
        await neko.setSound(!settings.sound, settings.volume, true);
      } catch (problem) {
        onError(`Neko could not update sound: ${problem instanceof Error ? problem.message : String(problem)}`);
      }
    };
    const openDeveloperRepository = async () => {
      try {
        await neko.openDeveloperRepository();
      } catch (problem) {
        onError(`Neko could not open the developer repository: ${problem instanceof Error ? problem.message : String(problem)}`);
      }
    };
    const wantsNotifications = Object.values(settings.notifications).some(Boolean);
    const toggleNotification = async (key: keyof Settings['notifications']) => {
      setUpdatingNotifications(true);
      await updateSettings({ ...settings, notifications: { ...settings.notifications, [key]: !settings.notifications[key] } });
      setUpdatingNotifications(false);
    };
    const showThemes = () => {
      setThemesOpen(true);
      document.getElementById('appearance')?.scrollIntoView({ behavior: 'smooth', block: 'start' });
    };
    const openNotificationSettings = async () => {
      try {
        await neko.openNotificationSettings();
      } catch (problem) {
        onError(`Neko could not open Android notification settings: ${problem instanceof Error ? problem.message : String(problem)}`);
      }
    };
    if (aboutOpen) {
      return <div className="settings">
        <div className="android-settings about-screen">
          <button className="about-back" type="button" onClick={() => { setAboutOpen(false); }}><span aria-hidden="true">‹</span> Settings</button>
          <section className="about-intro">
            <img className="about-logo" src="/cat-logo.png" alt="Neko cat logo" />
            <div><h1>About Neko</h1><p>Version {view.version} · MIT License</p></div>
          </section>
          <section className="setting-card about-details">
            <p>Free, open-source live wallpapers for Mac and Android. Use your own videos and pictures, or find free ones inside Neko.</p>
            <p>Your wallpapers stay on your phone. Only Explore search terms are sent to NASA, Wikimedia Commons, or Openverse.</p>
          </section>
          <section className="settings-group" aria-labelledby="developer-heading">
            <h2 className="settings-group-title" id="developer-heading">Developer</h2>
            <button className="setting-card developer-link" type="button" onClick={() => { void openDeveloperRepository(); }}>
              <span><strong>GitHub repository</strong><small>github.com/rhitverse/Neko</small></span>
              <span className="feedback-chevron" aria-hidden="true">›</span>
            </button>
          </section>
        </div>
      </div>;
    }
    return <div className="settings">
      <div className="android-settings">
        <h1>Settings</h1>
        <section className={`settings-hero theme-${settings.appearance}`} aria-label="Current appearance">
          {activeTheme.art && <img className="settings-hero-art" src={activeTheme.art} alt="" />}
          <div className="hero-copy">
            <small>MAKE NEKO YOURS</small>
            <h2>{activeTheme.label} theme</h2>
            <p>Pick a look that feels like you.</p>
            <button className="hero-action" onClick={showThemes}>Themes</button>
          </div>
        </section>

        <section className="settings-group" aria-labelledby="sound-heading">
          <h2 className="settings-group-title" id="sound-heading">Sound and Haptic</h2>
          <div className="setting-card setting-list sound-feedback-list">
            <div className="setting-row">
              <span className="setting-row-label">Sound</span>
              <SettingSwitch label="Wallpaper sound" enabled={settings.sound} onClick={() => { void toggleSound(); }} />
            </div>
            <button className="setting-row feedback-trigger" type="button" aria-expanded={feedbackOpen} aria-controls="feedback-form" onClick={() => { setFeedbackOpen((open) => !open); }}>
              <span className="setting-row-label">Feedback</span>
              <span className="feedback-chevron" aria-hidden="true">{feedbackOpen ? '−' : '›'}</span>
            </button>
            {feedbackOpen && <div className="feedback-form" id="feedback-form">
              <div className="feedback-stars" role="group" aria-label="Rate Neko from 1 to 5 stars">
                {[1, 2, 3, 4, 5].map((rating) => <button key={rating} type="button" className={feedbackRating >= rating ? 'selected' : ''} aria-label={`${rating} ${rating === 1 ? 'star' : 'stars'}`} aria-pressed={feedbackRating === rating} onClick={() => { setFeedbackRating(rating); }}>{feedbackRating >= rating ? '★' : '☆'}</button>)}
              </div>
              <textarea aria-label="Write a review" placeholder="Write a review..." rows={3} maxLength={1000} value={review} onChange={(event) => { setReview(event.target.value); }} />
              <small className="feedback-local-note">Your review stays here for now; it isn't sent.</small>
            </div>}
          </div>
        </section>

        <section className="settings-group" id="appearance" aria-labelledby="appearance-heading">
          <button className="appearance-trigger" aria-expanded={themesOpen} aria-controls="theme-options" onClick={() => { setThemesOpen((open) => !open); }}>
            <span className="appearance-copy"><span className="settings-group-title" id="appearance-heading">Appearance</span><span className="appearance-current">{activeTheme.label}</span></span>
            <span className="appearance-chevron" aria-hidden="true">{themesOpen ? '−' : '›'}</span>
          </button>
          {themesOpen && <div className="theme-grid" id="theme-options" role="group" aria-label="Choose an appearance theme">
            {APPEARANCE.map(({ value, label, art }) => <button key={value} className={`theme-choice theme-${value}`} aria-pressed={settings.appearance === value} onClick={() => { void updateSettings({ ...settings, appearance: value }); setThemesOpen(false); }}>
              <span className={`theme-swatch theme-art-${value}`} aria-hidden="true">{art && <img src={art} alt="" />}</span>
              <span>{label}</span>
            </button>)}
          </div>}
        </section>

        <section className="settings-group" aria-labelledby="notifications-heading">
          <h2 className="settings-group-title" id="notifications-heading">Notifications</h2>
          <div className="setting-card setting-list">
            {NOTIFICATIONS.map(([key, label]) => <div className="setting-row" key={key}>
              <span className="setting-row-label">{label}</span>
              <SettingSwitch label={label} enabled={settings.notifications[key]} disabled={updatingNotifications} onClick={() => { void toggleNotification(key); }} />
            </div>)}
            {wantsNotifications && !notificationsAllowed && <div className="notification-permission">
              <small>Android is blocking Neko notifications.</small>
              <button className="soft" onClick={() => { void openNotificationSettings(); }}>Enable in Android settings</button>
            </div>}
          </div>
        </section>

        <section className="settings-group" aria-labelledby="more-heading">
          <h2 className="settings-group-title" id="more-heading">More</h2>
          <button className="setting-card about-entry" type="button" onClick={() => { setAboutOpen(true); }}>
            <img className="about-entry-logo" src="/cat-logo.png" alt="" />
            <span className="setting-row-label">About Neko</span>
            <span className="feedback-chevron" aria-hidden="true">›</span>
          </button>
        </section>
      </div>
    </div>;
  }

  function SettingSwitch({ label, enabled, disabled, onClick }: { label: string; enabled: boolean; disabled?: boolean; onClick: () => void }) {
    return <button className="setting-toggle" type="button" role="switch" aria-label={label} aria-checked={enabled} disabled={disabled} onClick={onClick}><span /></button>;
  }

  const word = <K extends keyof Settings>(key: K, choices: Choice<K>) => {
    const place = Math.max(0, choices.findIndex(([value]) => value === settings[key]));
    const next = choices[(place + 1) % choices.length][0];
    return <button className="value" onClick={() => { void neko.setSettings({ ...settings, [key]: next }); }}><span key={place}>{choices[place][1]}</span></button>;
  };
  return (
    <div className="settings">
      <p>Open Neko {word('openAtLogin', LOGIN)}. For the system wallpaper and Lock Screen, {word('setSystemPicture', PICTURE)}.</p>
      <p>Fade between wallpapers {word('fadeSeconds', FADE)}, at {word('speed', SPEED)} speed, with sound {word('sound', SOUND)}.</p>
      <p>When windows cover a wallpaper, {word('whenCovered', COVERED)}. Pause {word('onBattery', BATTERY)}.</p>
      <small>Click any underlined words to change them.</small>
    </div>
  );
}
