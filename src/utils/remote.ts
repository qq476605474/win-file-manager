export const REMOTE_PREFIX = 'remote://';

export interface RemotePathInfo {
  connectionId: string;
  path: string; // always starts with '/'
}

export function isRemotePath(p: string | undefined | null): boolean {
  return !!p && p.startsWith(REMOTE_PREFIX);
}

export function parseRemotePath(p: string): RemotePathInfo | null {
  if (!isRemotePath(p)) return null;
  const rest = p.slice(REMOTE_PREFIX.length);
  const slash = rest.indexOf('/');
  const connectionId = slash >= 0 ? rest.slice(0, slash) : rest;
  if (!connectionId) return null;
  let path = slash >= 0 ? rest.slice(slash) : '/';
  if (!path.startsWith('/')) path = '/' + path;
  const parts: string[] = [];
  for (const seg of path.split('/')) {
    if (!seg || seg === '.') continue;
    if (seg === '..') parts.pop();
    else parts.push(seg);
  }
  path = parts.length ? '/' + parts.join('/') : '/';
  return { connectionId, path };
}

export function makeRemotePath(connectionId: string, rel = '/'): string {
  const rp = parseRemotePath(`${REMOTE_PREFIX}${connectionId}${rel.startsWith('/') ? rel : '/' + rel}`);
  return `${REMOTE_PREFIX}${connectionId}${rp?.path || '/'}`;
}

export function remoteParentPath(p: string): string | null {
  const rp = parseRemotePath(p);
  if (!rp || rp.path === '/') return null;
  const idx = rp.path.lastIndexOf('/');
  const parent = idx <= 0 ? '/' : rp.path.slice(0, idx);
  return makeRemotePath(rp.connectionId, parent);
}

export function remoteBasename(p: string): string {
  const rp = parseRemotePath(p);
  if (!rp || rp.path === '/') return '';
  return rp.path.slice(rp.path.lastIndexOf('/') + 1);
}

export function remoteJoin(dir: string, name: string): string {
  const rp = parseRemotePath(dir);
  if (!rp) return dir;
  const base = rp.path === '/' ? '' : rp.path.replace(/\/+$/, '');
  return makeRemotePath(rp.connectionId, `${base}/${name}`);
}

export function remoteRootPath(connectionId: string): string {
  return `${REMOTE_PREFIX}${connectionId}/`;
}
