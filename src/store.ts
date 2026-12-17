import { getState, setState, type AppState } from './api';

type Listener = (state: AppState) => void;

class Store {
  state: AppState | null = null;
  private listeners = new Set<Listener>();

  async init() {
    this.state = await getState();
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
