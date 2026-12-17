import type { BlogCategory, FilterGroup, ModLoader, ProjectType } from '@/types/models';

export const MC_VERSIONS: string[] = [
  '26.4',
  '26.3',
  '26.2',
  '26.1',
  '26',
  '1.21',
  '1.20',
  '1.19',
  '1.18',
  '1.17',
  '1.16',
];

export const MOD_LOADERS: ModLoader[] = ['Fabric', 'Forge', 'NeoForge'];

export const PROJECT_FILTER_GROUPS: FilterGroup[] = [
  {
    key: 'minecraftVersions',
    label: 'Minecraft Version',
    options: MC_VERSIONS,
  },
  {
    key: 'modLoaders',
    label: 'Mod Loader',
    options: MOD_LOADERS,
  },
];

export const PROJECT_TYPE_OPTIONS: { label: string; value: ProjectType }[] = [
  { label: 'Mods', value: 'mod' },
  { label: 'Modpacks', value: 'modpack' },
  { label: 'Resource Packs', value: 'resource-pack' },
];

export const BLOG_CATEGORIES: BlogCategory[] = [
  'Concepts',
  'Coding',
  'Releases',
  'Design',
  'Website',
  'Personal',
];
