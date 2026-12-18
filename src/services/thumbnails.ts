import { reactive } from 'vue';
import { invoke } from '@tauri-apps/api/core';

const cache = reactive(new Map<string, string>());
const pending = new Set<string>();

interface ThumbJob {
  key: string;
  path: string;
  size: number;
}

const queue: ThumbJob[] = [];
let active = 0;
const MAX_ACTIVE = 6;

function pump() {
  while (active < MAX_ACTIVE && queue.length > 0) {
    const job = queue.shift()!;
    active++;
    invoke<string>('get_thumbnail', { path: job.path, size: job.size })
      .then((url) => {
        pending.delete(job.key);
        cache.set(job.key, url || '');
      })
      .catch(() => {
        pending.delete(job.key);
        cache.set(job.key, '');
      })
      .finally(() => {
        active--;
        pump();
      });
  }
}

/**
 * 获取缩略图 data URL；未加载完成时返回 null 并排队异步生成。
 * 在渲染函数/模板中调用时，结果写入响应式缓存会自动触发重新渲染。
 */
export function getThumbnail(path: string, size = 128): string | null {
  const key = `${path}|${size}`;
  const cached = cache.get(key);
  if (cached !== undefined) return cached || null;
  if (!pending.has(key)) {
    pending.add(key);
    queue.push({ key, path, size });
    pump();
  }
  return null;
}
