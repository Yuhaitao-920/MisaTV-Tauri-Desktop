import { getState, setState, type AppState } from './api';

type Listener = (state: AppState) => void;

class Store {
  state: AppState | null = null;
  private listeners = new Set<Listener>();

  async init() {
    this.state = await getState();
    // v2.9 上游 1:1 浅色主题：一次性迁移旧存档里残留的 dark。
    // 用 localStorage 标记，只迁移一次，之后用户仍可在设置里自由切换。
    const MIGRATION_KEY = 'misatv.light-theme-migrated';
    let migrated = false;
    try { migrated = localStorage.getItem(MIGRATION_KEY) === '1'; } catch { /* ignore */ }
    if (!migrated && this.state) {
      if (this.state.theme !== 'light') {
        this.state = { ...this.state, theme: 'light' };
        await setState({ theme: 'light' });
      }
      try { localStorage.setItem(MIGRATION_KEY, '1'); } catch { /* ignore */ }
    }
    this.emit();
  }

  subscribe(fn: Listener) {
    this.listeners.add(fn);
    if (this.state) fn(this.state);
    return () => this.listeners.delete(fn);
  }

  emit() {
    if (!this.state) return;
    for (const fn of this.listeners) fn(this.state);
  }

  async patch(value: Partial<AppState>) {
    if (!this.state) return;
    this.state = { ...this.state, ...value };
    this.emit();
    await setState(value);
  }
}

export const store = new Store();
