import type { Partner, TeamMember } from '@/types/models';

export const TEAM_MEMBERS: TeamMember[] = [
  {
    id: 'member-srendi',
    name: 'Srendi',
    handle: '@SirEndii',
    role: 'Founder & Lead Developer',
    bio: 'Just a hobby developer living in Germany. Creator of Advanced Peripherals and lead developer behind Intelligence Modding.',
    avatar: '/profile.png',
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
    role: 'Mod Developer & Creator',
    bio: 'Hobby developer from Germany, mostly working on Java Minecraft mods and QOL projects like Thorium Reactors and Intelligence: Quarry.',
    avatar: '/assets/team-unhappycodings.png',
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
    role: 'Mod Developer',
    bio: 'Software engineering student and Java Minecraft mod developer from Germany focusing on NeoForge & Fabric mods for building, nature, world generation, movement, and client-side utility.',
    avatar: '/assets/team-doomedartemis.png',
    avatarFit: 'cover',
    socials: {
      github: 'https://github.com/DoomedArtemis',
      modrinth: 'https://modrinth.com/user/Doomed_Artemis',
      curseforge: 'https://www.curseforge.com/members/doomed_artemis',
    },
  },
];

export const TEAM_STORY_PARAGRAPHS: string[] = [
  'Intelligence Modding started as a small group of friends building custom ComputerCraft peripherals and kitchen-sink modpacks for our private weekend servers. What began as late-night experiments quickly grew into an open-source ecosystem downloaded millions of times by builders, tinkerers, and automation fans worldwide.',
  'We believe great Minecraft mods should feel cohesive, well-documented, and respectful of both singleplayer creativity and multiplayer server stability. Every line of code we ship is shaped by open GitHub issue trackers, community pull requests, and real playtesting with our players.',
  'Today we maintain mods, modpacks, and resource packs across Forge, NeoForge, Fabric, and Quilt—combining clean engineering with thoughtful visual polish so your next world feels unforgettable from day one.',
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
      'Our lobby: lobby.myftb.de (mods required). In the MyFTB launcher you always have the right modpack versions to play on our servers. In addition, our servers are directly saved!',
    ],
    websiteUrl: 'https://myftb.de/',
    websiteLabel: 'Website',
    extraLinks: [
      { label: 'Discord', url: 'https://discord.gg/myftb' },
      { label: 'Launcher', url: 'https://launcher.myftb.de/' },
    ],
    logoImage: '/assets/partner-myftb.png',
    logoText: 'MYFTB',
    tagline: 'Largest German Modded Minecraft Network',
  },
];
