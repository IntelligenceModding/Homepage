import type { BlogCategory, FilterGroup, ProjectType } from '@/types/models';

export const PROJECT_FILTER_GROUPS: FilterGroup[] = [
  {
    key: 'minecraftVersions',
    label: 'Minecraft Version',
    options: ['1.21', '1.20', '1.19', '1.18'],
  },
  {
    key: 'modLoaders',
    label: 'Mod Loader',
    options: ['Fabric', 'Forge', 'NeoForge', 'Quilt'],
  },
];

export const PROJECT_TYPE_OPTIONS: { label: string; value: ProjectType }[] = [
  { label: 'Mods', value: 'mod' },
  { label: 'Modpacks', value: 'modpack' },
  { label: 'Resource Packs', value: 'resource-pack' },
];

export const BLOG_CATEGORIES: BlogCategory[] = ['Concepts', 'Coding', 'Releases', 'Design'];
