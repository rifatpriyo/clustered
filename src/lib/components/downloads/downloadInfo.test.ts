import { describe, expect, it } from 'vitest';
import { splitFileName } from './downloadInfo';

describe('splitFileName', () => {
  it('splits at the last dot and keeps the dot with the extension', () => {
    expect(splitFileName('Q3 Board Deck — FINAL (rev 2).pdf')).toEqual({ stem: 'Q3 Board Deck — FINAL (rev 2)', extension: '.pdf' });
    expect(splitFileName('IMG_20250914_183022_HDR_portrait_edited_edited.HEIC')).toEqual({
      stem: 'IMG_20250914_183022_HDR_portrait_edited_edited',
      extension: '.HEIC',
    });
    expect(splitFileName('archive.tar.gz')).toEqual({ stem: 'archive.tar', extension: '.gz' });
  });

  it('gives no extension to a name without one', () => {
    expect(splitFileName('README')).toEqual({ stem: 'README', extension: '' });
    expect(splitFileName('')).toEqual({ stem: '', extension: '' });
  });

  it('treats a leading dot as part of the name', () => {
    expect(splitFileName('.env')).toEqual({ stem: '.env', extension: '' });
  });

  it('gives no extension to a name ending in a dot', () => {
    expect(splitFileName('notes.')).toEqual({ stem: 'notes.', extension: '' });
  });

  it('keeps a 120-character stem whole for CSS to cut', () => {
    const stem = 'x'.repeat(120);
    expect(splitFileName(`${stem}.docx`)).toEqual({ stem, extension: '.docx' });
  });
});
