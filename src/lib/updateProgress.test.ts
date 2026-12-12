import { describe, expect, it } from 'vitest';
import { megabytes } from './updateProgress';

describe('megabytes', () => {
  it('shows how much of the download has arrived', () => {
    expect(megabytes(12_400_000, 48_000_000)).toBe('12.4 of 48.0 MB');
    expect(megabytes(0, 48_000_000)).toBe('0.0 of 48.0 MB');
  });

  it('leaves out a total it does not know', () => {
    expect(megabytes(12_400_000, null)).toBe('12.4 MB');
    expect(megabytes(12_400_000, 0)).toBe('12.4 MB');
  });
});
