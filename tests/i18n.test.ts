import { describe, expect, it } from 'vitest';
import { setLocale, t, tf, translateText } from '../src/utils/i18n';

describe('i18n', () => {
  it('translates menu check marks and sort arrows', () => {
    setLocale('en-US');
    expect(translateText('✓ 详细信息')).toBe('✓ Details');
    expect(translateText('✓ 名称 ↑')).toBe('✓ Name ↑');
    expect(translateText('名称 ↓')).toBe('Name ↓');
    expect(translateText('✓ 显示文件扩展名')).toBe('✓ Show file extensions');
  });

  it('translates new dynamic patterns', () => {
    setLocale('en-US');
    expect(translateText('2 个文件 · 每个 1.75 MB · 哈希 abc123…')).toBe(
      '2 files · 1.75 MB each · Hash abc123…'
    );
    expect(translateText('将压缩 3 个项目到当前文件夹。')).toBe(
      'Compress 3 item(s) to the current folder.'
    );
    expect(translateText('将 2 项复制到')).toBe('Copy 2 items to');
    expect(translateText('将 2 项移动到')).toBe('Move 2 items to');
    expect(translateText('移动到上一级：Documents')).toBe('Move to parent: Documents');
    expect(translateText('代理 SFTP')).toBe('Proxy SFTP');
    expect(translateText('默认 22')).toBe('Default 22');
    expect(translateText('期望 abc… 实际 def…')).toBe('Expected abc… Actual def…');
    expect(translateText('确定要将选中的 3 项移至回收站吗？')).toBe(
      'Move 3 selected items to Trash?'
    );
    expect(translateText('远程 (abc)')).toBe('Remote (abc)');
    expect(translateText('左侧文件夹不存在：/tmp/x')).toBe(
      'Left folder does not exist: /tmp/x'
    );
    expect(translateText('“abc” 的搜索结果：2 项')).toBe('Results for "abc": 2 items');
    expect(translateText('（搜索中…）')).toBe('(Searching…)');
    expect(translateText('确定删除远程连接“Macmini”吗？不会删除服务器上的文件。')).toBe(
      'Delete remote connection "Macmini"? Files on the server will not be deleted.'
    );
    expect(translateText('时发现同名项目，请选择处理方式：')).toBe(
      'but items with the same name exist; choose how to handle them:'
    );
    expect(translateText('7Z 与分卷压缩需要本机安装 7-Zip（7zz）。')).toBe(
      '7Z and split archives require 7-Zip (7zz) installed.'
    );
    expect(translateText('1 个文件')).toBe('1 files');
    expect(translateText('移动 2 项（按住 Option 复制）')).toBe(
      'Move 2 items (hold Option to copy)'
    );
    expect(translateText('右键拖拽 2 项')).toBe('Right-drag 2 items');
    expect(translateText('无法读取目录 /x: denied')).toBe('Cannot read folder /x: denied');
    expect(translateText('/x 不是文件夹')).toBe('/x is not a folder');
    expect(translateText('· 0/10 项')).toBe(' · 0/10 items');
    // 垃圾清理与友好错误提示
    expect(translateText('临时文件')).toBe('Temporary Files');
    expect(translateText('移除')).toBe('Remove');
    expect(translateText('展开')).toBe('Expand');
    expect(translateText('已选 2')).toBe('Selected 2');
    expect(translateText('已选 2 项 · 12 MB')).toBe('2 items selected · 12 MB');
    expect(translateText('删除中…')).toBe('Deleting…');
    expect(translateText('额外扫描：')).toBe('Also scan:');
    expect(translateText('此文件夹为空')).toBe('This folder is empty');
    expect(
      translateText('无法访问 /x：文件或文件夹不存在（可能已被移动或删除）')
    ).toBe('Cannot access /x: File or folder does not exist (it may have been moved or deleted)');
    expect(translateText('无法读取目录 /x：文件夹不为空')).toBe(
      'Cannot read folder /x: The folder is not empty'
    );
    expect(translateText('无法删除「a」：磁盘空间不足')).toBe(
      'Cannot delete "a": Not enough disk space'
    );
    expect(translateText('无法访问路径：文件系统为只读，无法修改')).toBe(
      'Cannot access path: The file system is read-only and cannot be modified'
    );
    expect(
      translateText('部分内容无法删除（2 项受保护、在白名单中或被占用），请关闭占用程序后重试')
    ).toBe(
      'Some contents could not be deleted (2 protected, whitelisted, or in use); close programs using them and retry'
    );
    expect(translateText('包含受保护的系统路径，已跳过')).toBe(
      'Contains protected system path; skipped'
    );
  });

  it('uses localized templates and placeholders', () => {
    setLocale('en-US');
    expect(t('音频')).toBe('Audio');
    expect(t('（空）')).toBe('(Empty)');
    expect(t('没有可重新打开的标签页')).toBe('No closed tabs to reopen');
    expect(t('选择要对比的文本文件')).toBe('Choose a text file to compare');
    expect(t('复制连接')).toBe('Duplicate');
    expect(t('复制')).toBe('Copy');
    expect(t('全部显示')).toBe('Show All');
    expect(t('测试连接')).toBe('Test connection');
    expect(tf('该快捷键已被「{label}」占用', { label: 'Copy' })).toBe(
      'Shortcut already used by "Copy"'
    );
    expect(t('搜索中…')).toBeTruthy();
    expect(translateText('在文件管理器中显示')).toBe('Show in File Manager');
    expect(translateText('标签与备注')).toBe('Tags & comment');
    expect(translateText('文件标签')).toBe('File tags');
    expect(translateText('文件备注')).toBe('File comment');
    expect(translateText('备注保存在文件扩展属性中（仅本应用可见）')).toBe(
      "Comment is stored in the file's extended attributes (visible in this app only)"
    );
    expect(translateText('在文件资源管理器中显示')).toBe('Show in File Explorer');
    expect(translateText('备注保存在文件元数据中（仅本应用可见）')).toBe(
      "Comment is stored in the file's metadata (visible in this app only)"
    );

    setLocale('zh-TW');
    expect(translateText('✓ 详细信息')).toBe('✓ 詳細資訊');
    expect(translateText('将 2 项复制到')).toBe('將 2 項複製到');
    expect(t('音频')).toBe('音訊');
    expect(translateText('在文件管理器中显示')).toBe('在檔案管理器中顯示');
    expect(translateText('文件标签')).toBe('檔案標籤');

    setLocale('zh-CN');
    expect(translateText('✓ 详细信息')).toBe('✓ 详细信息');
  });
});
