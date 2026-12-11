import FileIcon from '@lucide/svelte/icons/file';
import FileArchiveIcon from '@lucide/svelte/icons/file-archive';
import FileAudioIcon from '@lucide/svelte/icons/file-audio';
import FileCodeIcon from '@lucide/svelte/icons/file-code';
import FileImageIcon from '@lucide/svelte/icons/file-image';
import FileTextIcon from '@lucide/svelte/icons/file-text';
import FileVideoIcon from '@lucide/svelte/icons/file-video';
import type { Download } from '$lib/shell';

const KINDS: [typeof FileIcon, string[]][] = [
  [FileTextIcon, ['pdf', 'doc', 'docx', 'odt', 'rtf', 'txt', 'md', 'xls', 'xlsx', 'csv', 'ods', 'ppt', 'pptx', 'odp', 'epub']],
  [FileImageIcon, ['png', 'jpg', 'jpeg', 'gif', 'webp', 'bmp', 'svg', 'heic', 'heif', 'tif', 'tiff', 'ico', 'avif']],
  [FileArchiveIcon, ['zip', 'rar', '7z', 'tar', 'gz', 'tgz', 'bz2', 'xz', 'cab', 'iso']],
  [FileAudioIcon, ['mp3', 'wav', 'ogg', 'oga', 'opus', 'flac', 'm4a', 'aac', 'wma']],
  [FileVideoIcon, ['mp4', 'mov', 'mkv', 'webm', 'avi', 'wmv', 'm4v']],
  [FileCodeIcon, ['json', 'xml', 'html', 'htm', 'css', 'js', 'ts', 'py', 'rs', 'java', 'c', 'cpp', 'cs', 'sh', 'ps1', 'bat', 'cmd', 'yml', 'yaml', 'toml', 'sql']],
];

export function fileIcon(fileName: string) {
  const dot = fileName.lastIndexOf('.');
  const extension = dot > 0 ? fileName.slice(dot + 1).toLowerCase() : '';
  return KINDS.find(([, extensions]) => extensions.includes(extension))?.[0] ?? FileIcon;
}

/**
 * Splits a file name at its last dot, so a long name can be cut in the middle
 * of its stem and still show its extension. A name with no dot, a dot only at
 * the start (".env") or a dot only at the end has no extension.
 */
export function splitFileName(name: string): { stem: string; extension: string } {
  const dot = name.lastIndexOf('.');
  if (dot <= 0 || dot === name.length - 1) return { stem: name, extension: '' };
  return { stem: name.slice(0, dot), extension: name.slice(dot) };
}

export type DayGroup = 'Today' | 'Yesterday' | 'Earlier';

/** Groups newest-first downloads by the day they finished, or started if still saving. */
export function groupByDay(downloads: Download[], now: number): { label: DayGroup; items: Download[] }[] {
  const today = new Date(now);
  today.setHours(0, 0, 0, 0);
  const startOfToday = today.getTime();
  const startOfYesterday = new Date(today).setDate(today.getDate() - 1);
  const groups: Record<DayGroup, Download[]> = { Today: [], Yesterday: [], Earlier: [] };
  for (const item of downloads) {
    const time = item.finishedAt ?? item.startedAt;
    const label: DayGroup = time >= startOfToday ? 'Today' : time >= startOfYesterday ? 'Yesterday' : 'Earlier';
    groups[label].push(item);
  }
  return (['Today', 'Yesterday', 'Earlier'] as const)
    .filter((label) => groups[label].length)
    .map((label) => ({ label, items: groups[label] }));
}

const relative = new Intl.RelativeTimeFormat(undefined, { numeric: 'auto', style: 'short' });
const full = new Intl.DateTimeFormat(undefined, { dateStyle: 'medium', timeStyle: 'short' });

export function relativeTime(time: number, now: number) {
  const seconds = Math.round((time - now) / 1000);
  const abs = Math.abs(seconds);
  if (abs < 45) return 'Just now';
  if (abs < 3600) return relative.format(Math.round(seconds / 60), 'minute');
  if (abs < 86_400) return relative.format(Math.round(seconds / 3600), 'hour');
  if (abs < 7 * 86_400) return relative.format(Math.round(seconds / 86_400), 'day');
  return full.format(time);
}

export function fullTime(time: number) {
  return full.format(time);
}
