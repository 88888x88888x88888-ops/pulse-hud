const DEFAULT_PORT = 18420;

async function postSnapshot(payload) {
  const { port = DEFAULT_PORT, token = '' } = await chrome.storage.local.get(['port', 'token']);
  if (!token) {
    await chrome.storage.local.set({ lastStatus: 'missing_token' });
    return { ok: false, error: 'Missing PulseHUD pairing token' };
  }

  try {
    const res = await fetch(`http://127.0.0.1:${port}/api/threads/ingest`, {
      method: 'POST',
      headers: {
        'Content-Type': 'application/json',
        'X-PulseHUD-Token': token,
      },
      body: JSON.stringify(payload),
    });
    const text = await res.text();
    if (!res.ok) {
      await chrome.storage.local.set({ lastStatus: `error:${res.status}`, lastError: text });
      return { ok: false, error: text };
    }
    await chrome.storage.local.set({
      lastStatus: 'ok',
      lastSyncAt: new Date().toISOString(),
      lastCount: payload.posts?.length || 0,
      lastError: '',
    });
    return { ok: true };
  } catch (err) {
    await chrome.storage.local.set({
      lastStatus: 'offline',
      lastError: String(err),
    });
    return { ok: false, error: String(err) };
  }
}

chrome.runtime.onMessage.addListener((msg, _sender, sendResponse) => {
  if (msg?.type === 'THREADS_SNAPSHOT' && msg.payload) {
    postSnapshot(msg.payload).then(sendResponse);
    return true;
  }
});
