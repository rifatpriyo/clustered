const MEGABYTE = 1_000_000;

/** "12.4 of 48.0 MB", or "12.4 MB" when the full size is unknown. */
export function megabytes(downloaded: number, total: number | null): string {
  const done = (downloaded / MEGABYTE).toFixed(1);
  return total ? `${done} of ${(total / MEGABYTE).toFixed(1)} MB` : `${done} MB`;
}
