import { computed, ref } from 'vue';
import type { DownloadEvent, Update as TauriUpdate } from '@tauri-apps/plugin-updater';

export type UpdatePhase =
  | 'idle'
  | 'checking'
  | 'up-to-date'
  | 'available'
  | 'downloading'
  | 'installing'
  | 'ready'
  | 'error';

export interface AvailableUpdate {
  currentVersion: string;
  version: string;
  date?: string;
  body?: string;
}

const IGNORED_KEY = 'fm.ignoredUpdateVersion';

function isTauri(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}

function loadIgnoredVersion(): string | null {
  try {
    return localStorage.getItem(IGNORED_KEY)?.trim() || null;
  } catch {
    return null;
  }
}

function saveIgnoredVersion(version: string): void {
  try {
    localStorage.setItem(IGNORED_KEY, version);
  } catch {
    // ignore
  }
}

const phase = ref<UpdatePhase>('idle');
const available = ref<AvailableUpdate | null>(null);
const ignoredVersion = ref<string | null>(loadIgnoredVersion());
const promptVisible = ref(false);
const error = ref('');
const lastCheckManual = ref(false);
const downloadedBytes = ref(0);
const totalBytes = ref<number | null>(null);

let pluginUpdate: TauriUpdate | null = null;
let pendingCheck: Promise<boolean> | null = null;
let autoCheckStarted = false;
let installStarted = false;
let restartStarted = false;

const checking = computed(() => phase.value === 'checking');
const busy = computed(
  () => phase.value === 'downloading' || phase.value === 'installing' || phase.value === 'ready'
);
const progressPercent = computed(() => {
  const total = totalBytes.value;
  if (!total || total <= 0) return null;
  return Math.min(100, Math.round((downloadedBytes.value / total) * 100));
});

function errorText(err: unknown): string {
  const raw = err instanceof Error ? err.message : String(err);
  if (
    /valid release JSON|error sending request|failed to lookup|dns|tcp connect|connection|timed out|timeout|network|status code|HTTP \d{3}|signature|pubkey/i.test(
      raw
    )
  ) {
    return '暂时无法获取更新信息（可能尚未发布 Release 或网络无法访问 GitHub）。请稍后重试。';
  }
  return raw;
}

async function releaseCurrentUpdate(): Promise<void> {
  const current = pluginUpdate;
  pluginUpdate = null;
  if (!current) return;
  try {
    await current.close();
  } catch {
    // ignore
  }
}

async function runCheck(manual: boolean, showPrompt: boolean): Promise<boolean> {
  if (phase.value === 'downloading' || phase.value === 'installing' || phase.value === 'ready') {
    return false;
  }
  if (pendingCheck) {
    const found = await pendingCheck;
    if (showPrompt && found && available.value) promptVisible.value = true;
    return found;
  }

  lastCheckManual.value = manual;
  phase.value = 'checking';
  error.value = '';

  pendingCheck = (async () => {
    try {
      if (!isTauri()) {
        throw new Error('当前运行环境不支持应用内更新');
      }
      await releaseCurrentUpdate();
      available.value = null;
      downloadedBytes.value = 0;
      totalBytes.value = null;

      const { check } = await import('@tauri-apps/plugin-updater');
      const found = await check({ timeout: 20000 });
      if (!found) {
        phase.value = 'up-to-date';
        return false;
      }

      pluginUpdate = found;
      available.value = {
        currentVersion: found.currentVersion,
        version: found.version,
        date: found.date,
        body: found.body,
      };
      phase.value = 'available';

      const ignored = loadIgnoredVersion();
      ignoredVersion.value = ignored;
      if (showPrompt && found.version !== ignored) {
        promptVisible.value = true;
      }
      return true;
    } catch (err) {
      error.value = errorText(err);
      phase.value = 'error';
      return false;
    } finally {
      pendingCheck = null;
    }
  })();

  return pendingCheck;
}

/** 启动时调用一次；失败保持安静。 */
export async function autoCheckForUpdates(): Promise<void> {
  if (autoCheckStarted) return;
  autoCheckStarted = true;
  if (!isTauri()) return;
  await runCheck(false, true);
}

/** 手动检查更新：更新状态并返回是否发现新版本；错误显示在设置页。 */
export async function manualCheckForUpdates(): Promise<boolean> {
  return runCheck(true, false);
}

export async function installUpdate(): Promise<void> {
  if (!pluginUpdate || installStarted) return;
  if (phase.value !== 'available' && phase.value !== 'error') return;
  promptVisible.value = true;

  installStarted = true;
  phase.value = 'downloading';
  error.value = '';
  downloadedBytes.value = 0;
  totalBytes.value = null;

  try {
    await pluginUpdate.downloadAndInstall((event: DownloadEvent) => {
      if (event.event === 'Started') {
        totalBytes.value = event.data.contentLength ?? null;
        downloadedBytes.value = 0;
      } else if (event.event === 'Progress') {
        downloadedBytes.value += event.data.chunkLength;
      } else if (event.event === 'Finished') {
        if (totalBytes.value) downloadedBytes.value = totalBytes.value;
        phase.value = 'installing';
      }
    });

    phase.value = 'ready';
    window.setTimeout(() => {
      if (phase.value === 'ready') void restartApp();
    }, 1200);
  } catch (err) {
    error.value = errorText(err);
    phase.value = 'error';
  } finally {
    installStarted = false;
  }
}

export async function restartApp(): Promise<void> {
  if (restartStarted) return;
  restartStarted = true;
  try {
    const { relaunch } = await import('@tauri-apps/plugin-process');
    await relaunch();
  } catch (err) {
    error.value = `更新已安装，但自动重启失败：${errorText(err)}。请手动关闭并重新打开应用。`;
    phase.value = 'ready';
  } finally {
    restartStarted = false;
  }
}

export function ignoreUpdate(): void {
  const version = available.value?.version;
  if (!version) return;
  saveIgnoredVersion(version);
  ignoredVersion.value = version;
  promptVisible.value = false;
}

export function remindLater(): void {
  promptVisible.value = false;
}

export function openUpdatePrompt(): void {
  if (available.value) promptVisible.value = true;
}

export function useUpdater() {
  return {
    phase,
    available,
    ignoredVersion,
    promptVisible,
    error,
    lastCheckManual,
    downloadedBytes,
    totalBytes,
    checking,
    busy,
    progressPercent,
    autoCheck: autoCheckForUpdates,
    manualCheck: manualCheckForUpdates,
    install: installUpdate,
    restart: restartApp,
    ignore: ignoreUpdate,
    later: remindLater,
    openPrompt: openUpdatePrompt,
  };
}