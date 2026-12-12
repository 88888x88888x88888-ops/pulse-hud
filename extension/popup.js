const tokenEl = document.getElementById('token');
const portEl = document.getElementById('port');
const statusEl = document.getElementById('status');

chrome.storage.local.get(['token', 'port', 'lastStatus', 'lastSyncAt', 'lastCount', 'lastError'], (st) => {
  if (st.token) tokenEl.value = st.token;
  portEl.value = st.port || 18420;
  if (st.lastStatus === 'ok') {
    statusEl.textContent = `OK · Постов: ${st.lastCount || 0} · ${new Date(st.lastSyncAt).toLocaleTimeString()}`;
  } else if (st.lastError) {
    statusEl.textContent = `Ошибка: ${st.lastError}`;
  }
});

document.getElementById('save').addEventListener('click', async () => {
  await chrome.storage.local.set({
    token: tokenEl.value.trim(),
    port: Number(portEl.value) || 18420,
  });
  statusEl.textContent = 'Настройки сохранены.';
});

document.getElementById('sync').addEventListener('click', async () => {
  await chrome.storage.local.set({
    token: tokenEl.value.trim(),
    port: Number(portEl.value) || 18420,
  });

  const [tab] = await chrome.tabs.query({ active: true, currentWindow: true });
  if (!tab?.id || !(tab.url || '').includes('threads.')) {
    statusEl.textContent = 'Откройте свой профиль или вкладку на threads.com.';
    return;
  }

  chrome.tabs.sendMessage(tab.id, { type: 'EXTRACT_NOW' }, (res) => {
    if (chrome.runtime.lastError || !res?.ok) {
      statusEl.textContent = 'Не удалось прочитать страницу Threads. Прокрутите ленту и повторите.';
      return;
    }
    chrome.runtime.sendMessage({ type: 'THREADS_SNAPSHOT', payload: res.payload }, (bgRes) => {
      statusEl.textContent = bgRes?.ok
        ? `Отправлено в PulseHUD (${res.payload.posts.length} постов).`
        : `PulseHUD недоступен: ${bgRes?.error || 'проверьте порт/токен'}`;
    });
  });
});
