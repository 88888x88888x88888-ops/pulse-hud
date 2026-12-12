import { clsx, type ClassValue } from 'clsx';
import { twMerge } from 'tailwind-merge';

export function cn(...inputs: ClassValue[]) {
  return twMerge(clsx(inputs));
}

export function isEmbeddedWebView(): boolean {
  return typeof (window as unknown as { ipc?: unknown }).ipc !== 'undefined';
}

export async function postWindowAction(
  action: string,
  payload: Record<string, unknown> = {},
): Promise<void> {
  await fetch('/api/window', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ action, ...payload }),
  }).catch(() => undefined);
}
