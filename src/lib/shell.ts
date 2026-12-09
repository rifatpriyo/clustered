export type ServiceId = 'telegram' | 'discord' | 'whatsapp' | 'classroom' | 'slack' | 'teams' | 'messenger' | 'gmail';
export type ConfigurableServiceId = Exclude<ServiceId, 'classroom'>;

export type Service =
  | { id: ConfigurableServiceId; name: string; supportsPreferences: true }
  | { id: 'classroom'; name: string; supportsPreferences: false };

export type Selection = {
  active: ServiceId | null;
  settingsOpen: boolean;
  downloadsOpen: boolean;
  error: string | null;
};

export type Overlay = 'settings' | 'downloads';

export type DownloadState = 'saving' | 'done' | 'failed';

export type Download = {
  id: string;
  serviceId: ServiceId;
  fileName: string;
  path: string;
  url: string;
  state: DownloadState;
  startedAt: number;
  finishedAt: number | null;
  opensInFolder: boolean;
};

export function serviceIcon(id: ServiceId | 'settings' | 'downloads') {
  return `/service-icons/${id}.svg`;
}
