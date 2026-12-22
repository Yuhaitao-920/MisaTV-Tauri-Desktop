/**
 * 特别鸣谢（1:1 对齐上游 `ui/widgets/special_thanks.dart`）：
 * GitHub 贡献者头像墙（内置快照 + 在线拉取并集合并 + 仓库拥有者置顶）+ AI 鸣谢。
 */
import { fetchText } from './api';

export interface GithubContributor {
  login: string;
  avatarUrl: string;
  profileUrl: string;
}

export interface AiCredit {
  name: string;
  url: string;
}

export const K_REPO_OWNER = 'yagami-hue';
const CONTRIBUTORS_API = 'https://api.github.com/repos/yagami-hue/MisaTV/contributors?per_page=100&anon=0';

/** 内置快照：离线 / GitHub 接口不可用时至少显示这份名单。 */
export const BUILTIN_CONTRIBUTORS: GithubContributor[] = [
  { login: 'zxb691222238', avatarUrl: 'https://avatars.githubusercontent.com/u/165345155?v=4', profileUrl: 'https://github.com/zxb691222238' },
  { login: 'yagami-hue', avatarUrl: 'https://avatars.githubusercontent.com/u/296063919?v=4', profileUrl: 'https://github.com/yagami-hue' },
  { login: 'tinyhan9', avatarUrl: 'https://avatars.githubusercontent.com/u/198709718?v=4', profileUrl: 'https://github.com/tinyhan9' },
  { login: 'Wowo82', avatarUrl: 'https://avatars.githubusercontent.com/u/122849992?v=4', profileUrl: 'https://github.com/Wowo82' },
  { login: 'cola-prince', avatarUrl: 'https://avatars.githubusercontent.com/u/41108397?v=4', profileUrl: 'https://github.com/cola-prince' },
  { login: 'Yuhaitao-920', avatarUrl: 'https://avatars.githubusercontent.com/u/178809214?v=4', profileUrl: 'https://github.com/Yuhaitao-920' },
];

/** 鸣谢的 AI（排名不分先后）：点击打开各自官网。 */
export const AI_CREDITS: AiCredit[] = [
  { name: 'Deepseek', url: 'https://www.deepseek.com' },
  { name: 'Claude', url: 'https://claude.ai' },
  { name: 'GPT', url: 'https://chatgpt.com' },
  { name: 'Gemini', url: 'https://gemini.google.com' },
  { name: 'MiniMax', url: 'https://www.minimaxi.com' },
  { name: 'Qwen', url: 'https://tongyi.aliyun.com' },
  { name: 'GLM', url: 'https://chatglm.cn' },
  { name: 'Kimi', url: 'https://kimi.moonshot.cn' },
];

function esc(s: string): string {
  return s.replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[c]!);
}

/** 解析 GitHub contributors API 响应。 */
export function parseContributors(raw: string): GithubContributor[] {
  let data: unknown;
  try { data = JSON.parse(raw); } catch { return []; }
  if (!Array.isArray(data)) return [];
  const out: GithubContributor[] = [];
  for (const item of data) {
    if (!item || typeof item !== 'object') continue;
    const obj = item as Record<string, unknown>;
    const login = String(obj.login ?? '').trim();
    if (!login) continue;
    const avatarUrl = String(obj.avatar_url ?? '').trim();
    const profileUrl = String(obj.html_url ?? '').trim() || `https://github.com/${login}`;
    out.push({ login, avatarUrl, profileUrl });
  }
  return out;
}

/**
 * 合并接口结果与内置快照：按 login 去重取并集，接口结果在前，
 * 仓库拥有者固定排第一（对齐上游 mergeContributors）。
 */
export function mergeContributors(
  fetched: GithubContributor[],
  builtin: GithubContributor[] = BUILTIN_CONTRIBUTORS,
): GithubContributor[] {
  const seen = new Set<string>();
  const out: GithubContributor[] = [];
  const add = (c: GithubContributor) => {
    const key = c.login.trim().toLowerCase();
    if (!key || seen.has(key)) return;
    seen.add(key);
    out.push(c);
  };
  for (const c of fetched) add(c);
  for (const c of builtin) add(c);
  const owner = out.findIndex((c) => c.login.trim().toLowerCase() === K_REPO_OWNER);
  if (owner > 0) {
    const [c] = out.splice(owner, 1);
    out.unshift(c);
  }
  return out;
}

function avatarHtml(c: GithubContributor): string {
  const first = esc(Array.from(c.login)[0] ?? '?');
  return `<span class="thanks-avatar">
    ${c.avatarUrl
      ? `<img src="${esc(c.avatarUrl)}" alt="${esc(c.login)}" loading="lazy" onerror="this.style.display='none';this.nextElementSibling.style.display='grid'" />`
      : ''}
    <span class="thanks-avatar__fallback" ${c.avatarUrl ? 'style="display:none"' : ''}>${first}</span>
  </span>`;
}

/** 打开「特别鸣谢」贡献者墙。 */
export function showSpecialThanksSheet(onOpenUrl: (url: string) => void): void {
  const el = document.createElement('div');
  el.className = 'overlay';
  const render = (list: GithubContributor[]) => {
    const grid = el.querySelector<HTMLElement>('#thanks-grid');
    if (!grid) return;
    grid.innerHTML = list.map((c) => `
      <button class="thanks-chip" data-url="${esc(c.profileUrl)}" title="${esc(c.login)}">
        ${avatarHtml(c)}<span>${esc(c.login)}</span>
      </button>`).join('');
    grid.querySelectorAll<HTMLElement>('[data-url]').forEach((b) => {
      b.addEventListener('click', () => onOpenUrl(b.dataset.url ?? ''));
    });
  };
  el.innerHTML = `
    <div class="dialog" style="width:min(680px,94vw);max-height:86vh;overflow:auto">
      <h2>特别鸣谢</h2>
      <p>GitHub 上本项目的贡献者 · 排名不分先后</p>
      <div class="thanks-grid" id="thanks-grid"></div>
      <div class="panel__title" style="margin-top:16px">鸣谢的 AI</div>
      <div class="thanks-grid" id="thanks-ai">
        ${AI_CREDITS.map((a) => `<button class="thanks-chip" data-url="${esc(a.url)}"><span>${esc(a.name)}</span></button>`).join('')}
      </div>
      <div class="dialog__actions"><button class="btn-ghost" data-close>关闭</button></div>
    </div>`;
  document.body.appendChild(el);
  el.querySelector('[data-close]')?.addEventListener('click', () => el.remove());
  el.querySelectorAll<HTMLElement>('#thanks-ai [data-url]').forEach((b) => {
    b.addEventListener('click', () => onOpenUrl(b.dataset.url ?? ''));
  });
  render(BUILTIN_CONTRIBUTORS);
  // 在线拉取后与内置快照取并集，离线失败时保留内置名单。
  void fetchText(CONTRIBUTORS_API)
    .then((raw) => {
      const fetched = parseContributors(raw);
      if (fetched.length) render(mergeContributors(fetched));
    })
    .catch(() => { /* 离线保留内置快照 */ });
}
