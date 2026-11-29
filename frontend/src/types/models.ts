export type ProjectType = 'mod' | 'modpack' | 'resource-pack';

export type ModLoader = 'Forge' | 'NeoForge' | 'Fabric' | 'Quilt';

export type BlogCategory = 'Concepts' | 'Coding' | 'Releases' | 'Design';

export interface ProjectLink {
  label: string;
  url: string;
  platform: 'modrinth' | 'curseforge' | 'github' | 'wiki' | 'website';
}

export type SyncSource = 'auto' | 'curseforge' | 'modrinth' | 'github';

export interface LatestRelease {
  versionNumber: string;
  releaseType: string;
  publishedAt: string;
  downloadUrl: string;
  fileName: string;
  changelog: string;
  source: 'modrinth' | 'curseforge' | 'github' | string;
  gameVersions: string[];
  loaders: string[];
}

export interface Project {
  id: string;
  slug: string;
  title: string;
  shortDescription: string;
  bodyMarkdown?: string;
  longDescription: string[];
  type: ProjectType;
  minecraftVersions: string[];
  displayVersion: string;
  modLoaders: ModLoader[];
  icon: string;
  downloads: string;
  latestVersion: string;
  createdAt?: string;
  updatedAt: string;
  license: string;
  links: ProjectLink[];
  hasCurseforgeToken?: boolean;
  curseforgeTokenHint?: string;
  latestRelease?: LatestRelease;
  featured?: boolean;
  sortOrder?: number;
}

export interface ProjectInput {
  slug?: string;
  title: string;
  shortDescription: string;
  bodyMarkdown: string;
  longDescription?: string[];
  type: ProjectType;
  minecraftVersions: string[];
  displayVersion: string;
  modLoaders: ModLoader[];
  icon: string;
  downloads: string;
  latestVersion: string;
  createdAt?: string;
  updatedAt?: string;
  license: string;
  links: ProjectLink[];
  curseforgeToken?: string;
  latestRelease?: LatestRelease;
  featured?: boolean;
  sortOrder?: number;
}

export type BlogContentBlock =
  | {
      type: 'paragraph';
      text: string;
    }
  | {
      type: 'heading';
      text: string;
    }
  | {
      type: 'image';
      src: string;
      alt: string;
      caption?: string;
      align: 'right-bleed' | 'left-bleed' | 'inline';
    }
  | {
      type: 'quote';
      text: string;
      author?: string;
    };

export interface BlogAuthor {
  name: string;
  role: string;
  avatar: string;
}

export interface BlogPost {
  id: string;
  slug: string;
  title: string;
  excerpt: string;
  bodyMarkdown?: string;
  coverImage: string;
  thumbnailImage: string;
  author: BlogAuthor;
  publishedAt: string;
  readTimeMinutes: number;
  categories: BlogCategory[];
  likes: number;
  views: number;
  featured?: boolean;
  content: BlogContentBlock[];
}

export interface BlogPostInput {
  slug?: string;
  title: string;
  excerpt: string;
  bodyMarkdown: string;
  coverImage: string;
  thumbnailImage?: string;
  author: BlogAuthor;
  publishedAt?: string;
  readTimeMinutes?: number;
  categories: BlogCategory[];
  featured?: boolean;
}

export interface TeamMember {
  id: string;
  name: string;
  handle: string;
  role: string;
  bio: string;
  avatar: string;
  avatarFit?: 'cover' | 'contain';
  socials: {
    x?: string;
    github?: string;
    instagram?: string;
    youtube?: string;
    modrinth?: string;
    curseforge?: string;
  };
}

export interface PartnerLink {
  label: string;
  url: string;
}

export interface Partner {
  id: string;
  name: string;
  paragraphs: string[];
  highlightCode?: string;
  websiteUrl: string;
  websiteLabel?: string;
  extraLinks?: PartnerLink[];
  logoImage?: string;
  logoText: string;
  tagline: string;
}

export interface FilterGroup {
  key: 'minecraftVersions' | 'modLoaders';
  label: string;
  options: string[];
}
