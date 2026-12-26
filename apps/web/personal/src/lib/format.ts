// Small, real, dependency-free formatting helpers shared across pages.
// (Deliberately not imported from data/mockData.js - that file is
// clearly-labeled placeholder data from an earlier design pass and
// should never be a dependency of real, wired components.)

export function getGreeting(date = new Date()) {
  const hour = date.getHours();
  if (hour < 12) return 'Good morning';
  if (hour < 17) return 'Good afternoon';
  return 'Good evening';
}

export function formatRelativeTime(dateStr?: string | null) {
  if (!dateStr) return '';
  const date = new Date(dateStr);
  const diffMs = Date.now() - date.getTime();
  const hours = Math.floor(diffMs / 3_600_000);
  const days = Math.floor(diffMs / 86_400_000);

  if (hours < 1) return 'Just now';
  if (hours < 24) return `${hours}h ago`;
  if (days === 1) return 'Yesterday';
  if (days < 7) return `${days}d ago`;
  return date.toLocaleDateString('en-KE', { month: 'short', day: 'numeric' });
}

export function formatDateFull(dateStr?: string | null) {
  if (!dateStr) return '';
  return new Date(dateStr).toLocaleDateString('en-KE', {
    year: 'numeric',
    month: 'long',
    day: 'numeric',
  });
}

// Groups a list into the Today / Yesterday / Previous 7 Days / Previous
// 30 Days / Older buckets ChatGPT and Claude both use for chat history.
// `getDate` extracts the ISO date string from each item.
export function groupByRecency<T>(items: T[], getDate: (item: T) => string | null | undefined) {
  const now = new Date();
  const startOfToday = new Date(now.getFullYear(), now.getMonth(), now.getDate());
  const daysAgo = (n: number) => startOfToday.getTime() - n * 86_400_000;

  const buckets: { label: string; items: T[] }[] = [
    { label: 'Today', items: [] },
    { label: 'Yesterday', items: [] },
    { label: 'Previous 7 days', items: [] },
    { label: 'Previous 30 days', items: [] },
    { label: 'Older', items: [] },
  ];

  for (const item of items) {
    const raw = getDate(item);
    const t = raw ? new Date(raw).getTime() : 0;
    if (t >= daysAgo(0)) buckets[0].items.push(item);
    else if (t >= daysAgo(1)) buckets[1].items.push(item);
    else if (t >= daysAgo(7)) buckets[2].items.push(item);
    else if (t >= daysAgo(30)) buckets[3].items.push(item);
    else buckets[4].items.push(item);
  }

  return buckets.filter((b) => b.items.length > 0);
}
