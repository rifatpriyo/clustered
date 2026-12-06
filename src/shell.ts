export type ServiceId = 'telegram' | 'discord' | 'whatsapp' | 'classroom' | 'slack' | 'teams' | 'messenger' | 'gmail';
export type ConfigurableServiceId = Exclude<ServiceId, 'classroom'>;

export type Service =
  | { id: ConfigurableServiceId; name: string; supportsPreferences: true }
  | { id: 'classroom'; name: string; supportsPreferences: false };

export type Selection = { active: ServiceId | null; settingsOpen: boolean; error: string | null };

export function serviceIcon(id: ServiceId | 'settings') {
  return `/service-icons/${id}.svg`;
}
