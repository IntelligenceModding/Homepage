import { useUserStore } from '@/stores/user';
import { router } from '@/router';

export async function logout() {
  useUserStore().logout();
  await router.push('/login');
}

export function isEmptyOrWhiteSpace(str: string | undefined): boolean {
  return !str || !str.trim();
}

export function formatDate(isoDate: string): string {
  const date = new Date(isoDate);
  if (Number.isNaN(date.getTime())) return isoDate;
  return new Intl.DateTimeFormat('en-US', {
    year: 'numeric',
    month: 'short',
    day: 'numeric',
  }).format(date);
}
