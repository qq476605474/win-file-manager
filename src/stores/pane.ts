import { inject, type InjectionKey } from 'vue';
import { useFsStore, useSecondaryFsStore, type FsStore } from './fs';
import { useUiStore } from './ui';

export const PANE_FS_KEY: InjectionKey<FsStore> = Symbol('pane-fs');
export const PANE_ID_KEY: InjectionKey<'primary' | 'secondary'> = Symbol('pane-id');

export function usePaneFs(): FsStore {
  return inject(PANE_FS_KEY) ?? useFsStore();
}

export function usePaneId(): 'primary' | 'secondary' {
  return inject(PANE_ID_KEY, 'primary');
}

export function getActiveFs(): FsStore {
  const ui = useUiStore();
  return ui.activePane === 'secondary' ? useSecondaryFsStore() : useFsStore();
}

/** 返回一个始终指向当前激活窗格 store 的代理（组件模板可直接用 fs.xxx） */
export function useActiveFs(): FsStore {
  const ui = useUiStore();
  return new Proxy({} as FsStore, {
    get(_t, prop) {
      void ui.activePane;
      const store =
        ui.activePane === 'secondary' ? useSecondaryFsStore() : useFsStore();
      const value = (store as unknown as Record<PropertyKey, unknown>)[prop];
      return typeof value === 'function'
        ? (value as (...args: unknown[]) => unknown).bind(store)
        : value;
    },
    set(_t, prop, value) {
      const store =
        ui.activePane === 'secondary' ? useSecondaryFsStore() : useFsStore();
      (store as unknown as Record<PropertyKey, unknown>)[prop] = value;
      return true;
    },
  });
}
