export function isMacPlatform(): boolean {
  return (
    typeof navigator !== 'undefined' &&
    /Mac/i.test(navigator.platform || navigator.userAgent || '')
  );
}

export function isWindowsPlatform(): boolean {
  return (
    typeof navigator !== 'undefined' &&
    /Win/i.test(navigator.platform || navigator.userAgent || '')
  );
}

/** 在不同平台使用对应的系统文件管理器名称 */
export function revealInFileManagerLabel(): string {
  if (isMacPlatform()) return '在 Finder 中显示';
  if (isWindowsPlatform()) return '在文件资源管理器中显示';
  return '在文件管理器中显示';
}

export function tagsMetaTitle(): string {
  return isMacPlatform() ? '标签与备注（访达）' : '标签与备注';
}

export function fileTagsLabel(): string {
  return isMacPlatform() ? 'Finder 标签' : '文件标签';
}

export function fileCommentLabel(): string {
  return isMacPlatform() ? 'Finder 备注' : '文件备注';
}

export function fileCommentPlaceholder(): string {
  if (isMacPlatform()) return '备注会显示在访达的“显示简介”中';
  if (isWindowsPlatform()) return '备注保存在文件元数据中（仅本应用可见）';
  return '备注保存在文件扩展属性中（仅本应用可见）';
}
