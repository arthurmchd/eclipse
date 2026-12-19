const CHANNEL = 'ram-manager:invoke';
const EVENT_CHANNELS = new Set(['account-updated', 'refresh-progress', 'next-refresh', 'sign-in-status', 'sign-in-operation', 'update-status']);

function createManagerApi({ ipcRenderer, setInterval: repeat = setInterval, clearInterval: clear = clearInterval, pollMs = 500, onUnload, hidden = () => false, onVisibility } = {}) {
  const listeners = new Map(), waiting = new Map();
  let cursor = 0, timer = null, polling = false, disposed = false;
  const invoke = (method, args = []) => {
    if (disposed) return Promise.reject(new Error('The account view is closed'));
    return ipcRenderer.invoke(CHANNEL, method, args);
  };
  function publish(channel, payload) {
    if (channel === 'sign-in-operation') complete(payload);
    for (const callback of listeners.get(channel) || []) { try { callback(payload); } catch {} }
  }
  function complete(operation, current = false) {
    const id = operation?.id || operation?.operationId;
    if (typeof id !== 'string' || !id) return;
    for (const [waited, item] of waiting) {
      if (!current || waited === id) continue;
      waiting.delete(waited);
      item.resolve({ ok: false, cancelled: false, unknown: true });
    }
    const item = waiting.get(id);
    if (!item || !['succeeded', 'failed', 'cancelled'].includes(operation.status)) return;
    waiting.delete(id);
    item.resolve(operation.status === 'succeeded'
      ? { ok: true, gameStarted: true }
      : { ok: false, error: operation.text || operation.error || '', cancelled: operation.status === 'cancelled' });
  }
  async function poll() {
    if (polling || disposed || (hidden() && !waiting.size)) return;
    polling = true;
    try {
      const result = await invoke('events', [cursor]);
      if (disposed) return;
      if (result && Array.isArray(result.events) && Number.isSafeInteger(result.cursor) && result.cursor >= cursor) {
        for (const event of result.events) {
          if (Number.isSafeInteger(event?.id) && event.id > cursor && EVENT_CHANNELS.has(event.channel)) publish(event.channel, event.payload);
        }
        cursor = result.cursor;
        if (result.reset) {
          const data = await invoke('init');
          for (const account of data.accounts || []) publish('account-updated', account);
          publish('next-refresh', data.nextRefresh);
          publish('sign-in-operation', data.operation);
          publish('update-status', data.update);
        }
      }
      if (waiting.size) complete(await invoke('operation'), true);
    } catch {}
    finally { polling = false; }
  }
  function start() {
    if (!timer && !disposed) { timer = repeat(poll, pollMs); timer.unref?.(); }
  }
  const on = (channel) => (callback) => {
    if (typeof callback !== 'function') return () => {};
    if (!listeners.has(channel)) listeners.set(channel, new Set());
    listeners.get(channel).add(callback);
    start();
    return () => listeners.get(channel)?.delete(callback);
  };
  function dispose() {
    disposed = true;
    if (timer) clear(timer);
    timer = null;
    listeners.clear();
    for (const item of waiting.values()) item.resolve({ ok: false, cancelled: false, unknown: true });
    waiting.clear();
  }
  onUnload?.(dispose);
  onVisibility?.(() => { if (timer && !hidden()) poll(); });
  const api = {
    async init() {
      const data = await invoke('init');
      if (Number.isSafeInteger(data?.eventCursor) && data.eventCursor >= 0) cursor = Math.max(cursor, data.eventCursor);
      start();
      return data;
    },
    saveAccount: (input) => invoke('saveAccount', [input]),
    addAccounts: (list) => invoke('addAccounts', [list]),
    pinAccount: (id, pinned) => invoke('pinAccount', [id, pinned]),
    reorderAccounts: (ids) => invoke('reorderAccounts', [ids]),
    deleteAccount: (id) => invoke('deleteAccount', [id]),
    refresh: (ids) => invoke('refresh', ids === undefined ? [] : [ids]),
    runningGames: () => invoke('runningGames'),
    async signIn(id, game) {
      const accepted = await invoke('signIn', [id, game]);
      if (accepted?.ok === false) return accepted;
      if (accepted?.ok !== true || typeof accepted.operationId !== 'string' || !accepted.operationId || accepted.operationId.length > 256) return { ok: false, error: '' };
      return new Promise((resolve) => {
        waiting.set(accepted.operationId, { resolve });
        start();
        poll();
      });
    },
    cancelSignIn: () => invoke('cancelSignIn'),
    installUpdate: () => invoke('installUpdate'),
    saveSettings: (input) => invoke('saveSettings', [input]),
    minimizeRiot: () => invoke('windowAction', ['minimize']),
    closeRiot: () => invoke('windowAction', ['close']),
    dragRiot: () => invoke('windowAction', ['drag']),
    onAccountUpdated: on('account-updated'),
    onRefreshProgress: on('refresh-progress'),
    onNextRefresh: on('next-refresh'),
    onSignInStatus: on('sign-in-status'),
    onSignInOperation: on('sign-in-operation'),
    onUpdateStatus: on('update-status'),
  };
  return Object.freeze(api);
}

if (typeof module === 'object' && module.exports) module.exports = { createManagerApi };
