import type { Place } from '../types';
import { SHARED_PATH, TRASH_PATH } from './path';

/** 快速访问默认位置在设置中的稳定标识（不随语言/用户名变化） */
const ICON_KEYS: Record<string, string> = {
  home: 'home',
  desktop: 'desktop',
  documents: 'documents',
  downloads: 'downloads',
  image: 'pictures',
  video: 'videos',
  audio: 'music',
  applications: 'applications',
  share: 'shared',
  trash: 'trash',
};

export function placeKey(place: Pick<Place, 'path' | 'icon'>): string {
  if (place.path === TRASH_PATH) return 'trash';
  if (place.path === SHARED_PATH) return 'shared';
  return ICON_KEYS[place.icon] ?? place.path;
}

export function isDefaultQuickAccessPlace(place: Pick<Place, 'icon'>): boolean {
  return place.icon !== 'cloud' && place.icon !== 'network';
}
