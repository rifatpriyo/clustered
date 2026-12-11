// Saves for one settings file, one at a time, so a click is never dropped.
//
// A switch changes the moment it is clicked and its save joins the queue.
// Saves run in order. Clicking the same switch again while its save waits
// replaces the waiting value, so quick toggles collapse to the last one. If a
// save fails and nothing newer is waiting for that switch, only that switch
// goes back to its last saved value.

export type SaveQueueOptions<K, V> = {
  save: (key: K, value: V) => Promise<unknown>;
  /** A save failed and nothing newer waits for this key: show `saved` again. */
  rollback: (key: K, saved: V, error: unknown) => void;
  /** Runs once the queue is empty after saving. */
  settled?: () => void;
};

export class SaveQueue<K, V> {
  #options: SaveQueueOptions<K, V>;
  #saved = new Map<K, V>();
  #pending = new Map<K, V>();
  #running: Promise<void> | undefined;

  constructor(options: SaveQueueOptions<K, V>) {
    this.#options = options;
  }

  /** True while a save is running or waiting. */
  get busy() {
    return this.#running !== undefined;
  }

  /**
   * Queues `value` for `key`. `shown` is what the switch showed before this
   * click; the first time a key is seen it is taken as the saved value.
   */
  set(key: K, value: V, shown: V): Promise<void> {
    if (!this.#saved.has(key)) this.#saved.set(key, shown);
    this.#pending.set(key, value);
    this.#running ??= this.#drain();
    return this.#running;
  }

  /** Resolves once every queued save has finished. */
  idle(): Promise<void> {
    return this.#running ?? Promise.resolve();
  }

  async #drain() {
    try {
      for (let next = this.#next(); next; next = this.#next()) {
        const [key, value] = next;
        // Toggled back to what is already saved while waiting: nothing to do.
        if (Object.is(this.#saved.get(key), value)) continue;
        try {
          await this.#options.save(key, value);
          this.#saved.set(key, value);
        } catch (error) {
          if (!this.#pending.has(key)) this.#options.rollback(key, this.#saved.get(key) as V, error);
        }
      }
    } finally {
      this.#running = undefined;
    }
    this.#options.settled?.();
  }

  #next(): [K, V] | undefined {
    const first = this.#pending.entries().next();
    if (first.done) return undefined;
    this.#pending.delete(first.value[0]);
    return first.value;
  }
}
