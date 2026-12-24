// "A new version is out". Rust decides whether a look is due and what counts
// as newer (crates/app/src/update.rs); only the request itself is made here.
import { api } from './api';

const LATEST = 'https://api.github.com/repos/jerryl-creator/disksight/releases/latest';

class UpdateState {
  on = $state(true);
  /** The newer version, when there is one. */
  newer = $state<string | null>(null);

  async start() {
    try {
      const u = await api.updateStart();
      this.on = u.on;
      this.newer = u.newer;
      if (!u.ask) return;
      const r = await fetch(LATEST, { credentials: 'omit', referrerPolicy: 'no-referrer', signal: AbortSignal.timeout(15000) });
      if (!r.ok) return;
      const newer = await api.updateFound(String((await r.json()).tag_name));
      if (this.on) this.newer = newer;
    } catch {
      // Offline or GitHub is busy: tomorrow is soon enough.
    }
  }

  async set(on: boolean) {
    this.on = on;
    if (!on) this.newer = null;
    try {
      await api.setSetting('updates', on ? 'on' : 'off');
      if (on) await this.start();
    } catch {
      // Not saved: it still holds until the app closes.
    }
  }
}

export const update = new UpdateState();
