import type { Loadout } from "@frost/shared/types";

export interface ThumbJob { key: string; loadout: Loadout; bike: string; variant: string; tyres: string; showBike: boolean; done: (src: string | null) => void }
let jobs: ThumbJob[] = [];
const listeners = new Set<() => void>();
export const thumbQueue = {
  enqueue(job: ThumbJob) {
    const existing = jobs.find((item) => item.key === job.key);
    if (existing) {
      const previous = existing.done;
      existing.done = (src) => { previous(src); job.done(src); };
    } else jobs = [...jobs, job];
    listeners.forEach((fn) => fn());
  },
  first: () => jobs[0] ?? null,
  finish(key: string, src: string | null) { const job = jobs.find((item) => item.key === key); jobs = jobs.filter((item) => item.key !== key); job?.done(src); listeners.forEach((fn) => fn()); },
  subscribe(fn: () => void) { listeners.add(fn); return () => { listeners.delete(fn); }; },
  snapshot: () => jobs,
};

export async function runSerialQueue<T>(items: T[], worker: (item: T) => Promise<void>, timeoutMs: number): Promise<void> {
  for (const item of items) await Promise.race([worker(item), new Promise<void>((resolve) => setTimeout(resolve, timeoutMs))]);
}
