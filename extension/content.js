// Passively reads visible profile & post stats on threads.com/threads.net and forwards them locally to PulseHUD.

function parseCompactCount(raw) {
  if (!raw) return 0;
  const text = String(raw).replace(/\u00a0/g, ' ').trim();
  const m = text.match(/([\d.,]+)\s*([KkМмMmТт])?/);
  if (!m) return 0;
  const num = parseFloat(m[1].replace(',', '.').replace(/\s+/g, ''));
  if (!Number.isFinite(num)) return 0;
  const suf = (m[2] || '').toUpperCase();
  if (suf === 'K' || suf === 'К' || suf === 'Т') return Math.round(num * 1000);
  if (suf === 'M' || suf === 'М') return Math.round(num * 1_000_000);
  return Math.round(num);
}

function extractSnapshot() {
  const pathParts = window.location.pathname.split('/').filter(Boolean);
  let handle = '';
  if (pathParts[0] && pathParts[0].startsWith('@')) {
    handle = pathParts[0].slice(1);
  } else {
    const profileLink = document.querySelector('a[href^="/@"]');
    if (profileLink) {
      const h = (profileLink.getAttribute('href') || '').split('/')[1] || '';
      if (h.startsWith('@')) handle = h.slice(1);
    }
  }

  let followers = 0;
  const bodyText = document.body?.innerText || '';
  const fMatch = bodyText.match(/([\d.,]+\s*[KkМмMm]?)\s*(?:followers|подписчик)/i);
  if (fMatch) followers = parseCompactCount(fMatch[1]);

  const seen = new Set();
  const posts = [];
  const anchors = document.querySelectorAll('a[href*="/post/"]');

  anchors.forEach((a) => {
    const href = a.getAttribute('href') || '';
    const postIdMatch = href.match(/\/post\/([A-Za-z0-9_-]+)/);
    if (!postIdMatch) return;
    const id = postIdMatch[1];
    if (seen.has(id)) return;

    const card = a.closest('article') || a.closest('[data-pressable-container="true"]') || a.parentElement?.parentElement?.parentElement;
    if (!card) return;
    seen.add(id);

    const timeEl = card.querySelector('time');
    const published_at = timeEl?.getAttribute('datetime') || new Date().toISOString();
    const cardText = (card.innerText || '').trim();
    const viewsMatch = cardText.match(/([\d.,]+\s*[KkМмMm]?)\s*(?:views|просмотр)/i);

    // Best-effort engagement counts from aria-labels or buttons
    let likes = 0;
    let replies = 0;
    let reposts = 0;
    let shares = 0;

    card.querySelectorAll('[aria-label], button').forEach((el) => {
      const lbl = (el.getAttribute('aria-label') || el.textContent || '').trim();
      if (/like|нравит/i.test(lbl) && !likes) likes = parseCompactCount(lbl);
      if (/repl|comment|ответ/i.test(lbl) && !replies) replies = parseCompactCount(lbl);
      if (/repost|репост/i.test(lbl) && !reposts) reposts = parseCompactCount(lbl);
      if (/share|поделит/i.test(lbl) && !shares) shares = parseCompactCount(lbl);
    });

    const lines = cardText
      .split('\n')
      .map((s) => s.trim())
      .filter((s) => s.length > 8 && !/^\d+[hmчмдd]?$/i.test(s));

    posts.push({
      id,
      permalink: `https://www.threads.com${href.startsWith('/') ? href : '/' + href}`,
      text: (lines[0] || `Post ${id}`).slice(0, 220),
      published_at,
      views: viewsMatch ? parseCompactCount(viewsMatch[1]) : 0,
      likes,
      replies,
      reposts,
      quotes: 0,
      shares,
    });
  });

  if (!handle && posts.length === 0) return null;

  return {
    handle: handle || 'threads_user',
    followers,
    collected_at: new Date().toISOString(),
    posts: posts.slice(0, 40),
  };
}

let timer = null;
function scheduleSend() {
  if (timer) clearTimeout(timer);
  timer = setTimeout(() => {
    const snap = extractSnapshot();
    if (snap) {
      chrome.runtime.sendMessage({ type: 'THREADS_SNAPSHOT', payload: snap });
    }
  }, 1800);
}

const observer = new MutationObserver(() => scheduleSend());
if (document.body) {
  observer.observe(document.body, { childList: true, subtree: true });
}
scheduleSend();

chrome.runtime.onMessage.addListener((msg, _sender, sendResponse) => {
  if (msg?.type === 'EXTRACT_NOW') {
    const snap = extractSnapshot();
    sendResponse({ ok: Boolean(snap), payload: snap });
  }
});
