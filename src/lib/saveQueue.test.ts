import { describe, expect, it, vi } from 'vitest';
import { SaveQueue } from './saveQueue';

/** A save that resolves or rejects only when the test says so. */
function controlledSave() {
  const calls: { key: string; value: boolean; resolve: () => void; reject: (error: Error) => void }[] = [];
  let inFlight = 0;
  let maxInFlight = 0;
  const save = (key: string, value: boolean) =>
    new Promise<void>((resolve, reject) => {
      inFlight += 1;
      maxInFlight = Math.max(maxInFlight, inFlight);
      const done = () => (inFlight -= 1);
      calls.push({
        key,
        value,
        resolve: () => { done(); resolve(); },
        reject: (error) => { done(); reject(error); },
      });
    });
  return { save, calls, maxInFlight: () => maxInFlight };
}

const flush = () => new Promise((resolve) => setTimeout(resolve, 0));

describe('SaveQueue', () => {
  it('collapses quick toggles of one switch to the last value, one save at a time', async () => {
    const { save, calls, maxInFlight } = controlledSave();
    const rollback = vi.fn();
    const queue = new SaveQueue<string, boolean>({ save, rollback });

    let shown = false;
    for (let i = 0; i < 5; i++) {
      const next: boolean = !shown;
      void queue.set('telegram', next, shown);
      shown = next;
    }
    expect(shown).toBe(true);
    expect(calls).toHaveLength(1);

    calls[0].resolve();
    await flush();
    // The first click saved true; the four after it end on true too, which is already saved.
    expect(calls).toHaveLength(1);
    await queue.idle();
    expect(maxInFlight()).toBe(1);
    expect(rollback).not.toHaveBeenCalled();
  });

  it('saves the last value when it differs from the one in flight', async () => {
    const { save, calls } = controlledSave();
    const queue = new SaveQueue<string, boolean>({ save, rollback: vi.fn() });

    void queue.set('telegram', true, false);
    void queue.set('telegram', false, true);
    void queue.set('telegram', true, false);
    void queue.set('telegram', false, true);
    calls[0].resolve();
    await flush();
    expect(calls.map((call) => call.value)).toEqual([true, false]);
    calls[1].resolve();
    await queue.idle();
  });

  it('rolls back only the switch whose save failed', async () => {
    const { save, calls } = controlledSave();
    const rollback = vi.fn();
    const queue = new SaveQueue<string, boolean>({ save, rollback });

    void queue.set('telegram', true, false);
    void queue.set('discord', true, false);
    calls[0].reject(new Error('disk full'));
    await flush();
    calls[1].resolve();
    await queue.idle();

    expect(rollback).toHaveBeenCalledTimes(1);
    expect(rollback).toHaveBeenCalledWith('telegram', false, expect.any(Error));
  });

  it('saves two different switches clicked back to back, in order', async () => {
    const { save, calls, maxInFlight } = controlledSave();
    const settled = vi.fn();
    const queue = new SaveQueue<string, boolean>({ save, rollback: vi.fn(), settled });

    void queue.set('telegram', true, false);
    void queue.set('discord', true, false);
    expect(calls.map((call) => call.key)).toEqual(['telegram']);
    calls[0].resolve();
    await flush();
    expect(calls.map((call) => call.key)).toEqual(['telegram', 'discord']);
    calls[1].resolve();
    await queue.idle();
    await flush();

    expect(maxInFlight()).toBe(1);
    expect(settled).toHaveBeenCalledTimes(1);
    expect(queue.busy).toBe(false);
  });

  it('does not roll back a failure that a newer click has replaced', async () => {
    const { save, calls } = controlledSave();
    const rollback = vi.fn();
    const queue = new SaveQueue<string, boolean>({ save, rollback });

    void queue.set('telegram', true, false);
    void queue.set('telegram', false, true);
    void queue.set('telegram', true, false);
    calls[0].reject(new Error('busy'));
    await flush();
    // The waiting value is retried against the last saved value, false.
    expect(calls.map((call) => call.value)).toEqual([true, true]);
    calls[1].resolve();
    await queue.idle();
    expect(rollback).not.toHaveBeenCalled();
  });
});
