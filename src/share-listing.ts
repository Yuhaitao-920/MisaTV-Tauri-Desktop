/**
 * 网盘公开分享树遍历规则（对齐上游 yagami-hue/MisaTV a2a82a2）：
 * lib/services/drive/share_listing.dart readShareTree —— 根目录与嵌套文件夹共用
 * 请求预算；分页令牌与文件 ID 由各家解析；只保留视频，按文件夹/文件名自然排序。
 * 这里只做与 IO 无关的遍历/预算/去重/排序规则，fetch 由调用方注入。
 */

import { compareDriveNames } from './drive-rules';

export interface ShareNode {
  id: string;
  name: string;
  token?: string;
  isDirectory?: boolean;
  video?: boolean;
  size?: number;
}

export interface SharePage {
  nodes: ShareNode[];
  next?: string;
  title?: string;
}

export interface ShareEntry<T = ShareNode> {
  file: T;
  folder: string;
}

export interface ShareListing<T = ShareNode> {
  title: string;
  entries: Array<ShareEntry<T>>;
  truncated: boolean;
}

/** 视频扩展名（与上游 isVideoFile 一致）。 */
export function isVideoFile(name: string): boolean {
  return /\.(mp4|mkv|avi|mov|flv|wmv|webm|m4v|ts|rmvb|rm|3gp|mpg|mpeg|m3u8)(?:\?|$)/i.test(name.trim());
}

export interface ReadShareTreeOptions<T> {
  label: string;
  root: string;
  fetch: (dir: string, token: string, cursor: string) => SharePage | Promise<SharePage>;
  canceled?: () => boolean;
  videosOnly?: boolean;
  maxPages?: number;
  maxCursors?: number;
  toEntry?: (node: ShareNode, folder: string) => T;
  onError?: (message: string) => never;
}

/**
 * 广度优先遍历分享树。预算用尽/游标重复时置 truncated 并停止，不抛错。
 * 去重按节点 id，文件夹按路径入队（visited 用目录 id）。
 */
export async function readShareTree<T = ShareNode>(
  opts: ReadShareTreeOptions<T>,
): Promise<ShareListing<T>> {
  const videosOnly = opts.videosOnly ?? true;
  const maxPages = opts.maxPages ?? 60;
  const maxCursors = opts.maxCursors ?? 10;
  const toEntry = opts.toEntry ?? ((n: ShareNode) => n as unknown as T);
  const fail = opts.onError ?? ((m: string): never => { throw new Error(m); });

  const queue: Array<[string, string, string]> = [[opts.root, '', '']];
  const visited = new Set<string>();
  const files = new Map<string, ShareEntry<T>>();
  let title = '';
  let truncated = false;
  let pages = 0;

  outer:
  for (let i = 0; i < queue.length; i++) {
    const [dir, token, path] = queue[i];
    if (visited.has(dir)) continue;
    visited.add(dir);
    const cursors = new Set<string>();
    let cursor = '';
    do {
      if (opts.canceled?.()) fail('已取消读取分享');
      if (pages++ >= maxPages) { truncated = true; break outer; }
      if (cursors.size >= maxCursors || cursors.has(cursor)) { truncated = true; break; }
      cursors.add(cursor);
      const page = await opts.fetch(dir, token, cursor);
      if (!title && page.title) title = page.title;
      for (const node of page.nodes) {
        if (!node.id) continue;
        if (node.isDirectory) {
          queue.push([node.id, node.token ?? '', path ? `${path} / ${node.name}` : node.name]);
        } else if (!videosOnly || node.video || isVideoFile(node.name)) {
          files.set(node.id, { file: toEntry(node, path), folder: path });
        }
      }
      cursor = page.next ?? '';
    } while (cursor);
  }

  let entries = Array.from(files.values());
  if (videosOnly) {
    if (!entries.length) {
      fail(truncated ? '已读取的目录中没有视频，请尝试分享更小的文件夹' : '分享中没有可播放的视频');
    }
    entries.sort((a, b) => {
      const dir = compareDriveNames(a.folder, b.folder);
      return dir !== 0 ? dir : compareDriveNames(String((a.file as ShareNode).name ?? ''), String((b.file as ShareNode).name ?? ''));
    });
  }
  if (!title && entries.length) title = entries[0].folder;
  return {
    title: title || `${opts.label}分享`,
    entries,
    truncated,
  };
}
