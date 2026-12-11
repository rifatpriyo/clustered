import { describe, expect, it } from 'vitest';
import { HOVER_DELAY, SKIP_WINDOW, tooltipDelay } from './tooltipDelay';

describe('tooltipDelay', () => {
  it('waits before the first tooltip', () => {
    expect(tooltipDelay({ showing: false, hiddenAt: null }, 1000)).toBe(HOVER_DELAY);
  });

  it('shows the next tooltip at once while one is showing', () => {
    expect(tooltipDelay({ showing: true, hiddenAt: null }, 1000)).toBe(0);
  });

  it('skips the wait shortly after a tooltip hid', () => {
    expect(tooltipDelay({ showing: false, hiddenAt: 1000 }, 1000 + SKIP_WINDOW - 1)).toBe(0);
  });

  it('waits again once the skip window has passed', () => {
    expect(tooltipDelay({ showing: false, hiddenAt: 1000 }, 1000 + SKIP_WINDOW)).toBe(HOVER_DELAY);
  });

  it('never waits for keyboard focus', () => {
    expect(tooltipDelay({ showing: false, hiddenAt: null }, 1000, true)).toBe(0);
  });
});
