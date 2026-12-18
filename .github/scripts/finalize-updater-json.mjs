import { writeFileSync } from 'node:fs';

const repo = process.env.GITHUB_REPOSITORY;
const tag = process.env.TAG;
const token = process.env.GH_TOKEN;
if (!repo || !tag || !token) {
  throw new Error('GITHUB_REPOSITORY, TAG and GH_TOKEN are required');
}

const headers = {
  Authorization: `Bearer ${token}`,
  Accept: 'application/vnd.github+json',
  'X-GitHub-Api-Version': '2022-11-28',
};

async function api(path, init = {}) {
  const res = await fetch(`https://api.github.com${path}`, {
    ...init,
    headers: { ...headers, ...(init.headers || {}) },
  });
  if (!res.ok) throw new Error(`${init.method || 'GET'} ${path} -> ${res.status}`);
  return res;
}

async function downloadAsset(asset) {
  const res = await fetch(asset.url, {
    headers: { Authorization: `Bearer ${token}`, Accept: 'application/octet-stream' },
    redirect: 'follow',
  });
  if (!res.ok) throw new Error(`download ${asset.name} -> ${res.status}`);
  return await res.text();
}

const release = await (await api(`/repos/${repo}/releases/tags/${tag}`)).json();
const latestAsset = release.assets.find((a) => a.name === 'latest.json');

let latest = {
  version: tag.replace(/^v/, ''),
  notes: '',
  pub_date: new Date().toISOString(),
  platforms: {},
};
if (latestAsset) {
  latest = JSON.parse(await downloadAsset(latestAsset));
  latest.platforms ||= {};
}

const appAssets = release.assets.filter(
  (a) => a.name.endsWith('.app.tar.gz') && !a.name.endsWith('.sig')
);
for (const appAsset of appAssets) {
  const sigAsset = release.assets.find((a) => a.name === `${appAsset.name}.sig`);
  if (!sigAsset) continue;
  const signature = (await downloadAsset(sigAsset)).trim();
  const url = `https://github.com/${repo}/releases/download/${tag}/${encodeURIComponent(appAsset.name)}`;
  const archMatch = appAsset.name.match(/aarch64|x86_64|x64/i);
  const arch = archMatch
    ? archMatch[0].toLowerCase() === 'aarch64'
      ? 'aarch64'
      : 'x86_64'
    : 'aarch64';
  latest.platforms[`darwin-${arch}`] = { signature, url };
  latest.platforms[`darwin-${arch}-app`] = { signature, url };
}

latest.pub_date = new Date().toISOString();
writeFileSync('latest.json', JSON.stringify(latest, null, 2) + '\n');
console.log('latest.json platforms:', Object.keys(latest.platforms).join(', '));