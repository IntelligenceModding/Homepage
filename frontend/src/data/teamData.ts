import type { Partner, TeamMember } from '@/types/models';

export const TEAM_MEMBERS: TeamMember[] = [
  {
    id: 'member-srendi',
    name: 'Srendi',
    handle: '@SirEndii',
    role: 'Mod Developer & Pixel Art',
    bio: 'Just a hobby software engineer living in Germany. Creator of Advanced Peripherals.',
    avatar: 'https://avatars.githubusercontent.com/u/67484093?s=256',
    avatarFit: 'contain',
    socials: {
      github: 'https://github.com/SirEndii',
      youtube: 'https://www.youtube.com/@intelligencemodding4093',
      modrinth: 'https://modrinth.com/organization/intelligence',
    },
  },
  {
    id: 'member-unhappycodings',
    name: 'UnhappyCodings',
    handle: '@UnhappyCodings',
    role: 'Mod Developer',
    bio: 'Hobby developer from Germany, mostly working on Java Minecraft mods and QOL projects like Thorium Reactors and Intelligence: Quarry.',
    avatar: 'https://avatars.githubusercontent.com/u/49205934?s=256',
    avatarFit: 'cover',
    socials: {
      github: 'https://github.com/UnhappyCodings',
      youtube: 'https://www.youtube.com/@unhappycodings',
      modrinth: 'https://modrinth.com/user/unhappywithoutu',
      curseforge: 'https://www.curseforge.com/members/unhappywithoutu',
    },
  },
  {
    id: 'member-doomedartemis',
    name: 'DoomedArtemis',
    handle: '@DoomedArtemis',
    role: 'Mod Developer & Social Media',
    bio: 'Software engineering student and Java Minecraft mod developer from Germany focusing on NeoForge & Fabric mods for building, nature, world generation, movement, and client-side utility.',
    avatar: 'https://avatars.githubusercontent.com/u/98607053?s=256',
    avatarFit: 'cover',
    socials: {
      github: 'https://github.com/DoomedArtemis',
      modrinth: 'https://modrinth.com/user/Doomed_Artemis',
      curseforge: 'https://www.curseforge.com/members/doomed_artemis',
    },
  },
];

export const TEAM_STORY_PARAGRAPHS: string[] = [
  'Intelligence Modding, a vibrant Minecraft modding team with German roots, is setting new standards in the gaming world with enthusiasm and creativity. Our team works together in a relaxed atmosphere to create unique mods. Here, we not only develop innovative new Minecraft mods and modpacks, but also foster a positive and open community.',
  'We started with our best-known project, Advanced Peripherals, and have since built up a large portfolio of Minecraft mods, including Technology with Thorium Reactors and Intelligence Quarry, as well as a wide variety of quality-of-life and decorative mods and resource packs.',
  'For us, collaborating with our community isn’t just an obligation—it’s a vibrant partnership. We understand that our players aren’t just recipients of mods, but also valuable members who can actively participate in the development process. That’s why we stay in close contact with our community, gather feedback, listen to suggestions, and implement improvements to create a Minecraft experience that meets the wishes and needs of our players.',
];

export const PARTNERS: Partner[] = [
  {
    id: 'partner-bisecthosting',
    name: 'BisectHosting',
    paragraphs: [
      "You want to play with your friends? Everything preconfigured so that you don't have to do anything?",
      'Rent a server from BisectHosting and get a 25% discount on the first month with the code intelligence. Click on the link, select the pack of your choice, use the code intelligence and have fun with your friends on your new server!',
    ],
    highlightCode: 'intelligence',
    websiteUrl: 'https://bisecthosting.com/intelligence',
    websiteLabel: 'BisectHosting',
    logoImage: '/assets/partner-bisecthosting.svg',
    logoText: 'BISECTHOSTING',
    tagline: 'Preconfigured Modded Game Servers',
  },
  {
    id: 'partner-myftb',
    name: 'MyFTB',
    paragraphs: [
      'Are you looking for a new and challenging adventure? Dreaming of machines, power plants, magic or even bees? MyFTB is the largest German modded Minecraft network.',
      "One world is not enough! That's why every player gets their own world with us. Play alone or in a team and get the greatest flexibility and security for maximum gaming fun. With over 20 modpacks, you're guaranteed to find the right one for you!",
      'In the MyFTB launcher you always have the right modpack versions to play on our servers. In addition, our servers are directly saved!',
    ],
    websiteUrl: 'https://myftb.de/',
    websiteLabel: 'Website',
    extraLinks: [
      { label: 'Discord', url: 'https://discord.gg/myftb' },
    ],
    logoImage: '/assets/partner-myftb.webp',
    logoText: 'MYFTB',
    tagline: 'Largest German Modded Minecraft Network',
  },
];
