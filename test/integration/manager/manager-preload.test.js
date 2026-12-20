const test = require('node:test');
const assert = require('node:assert/strict');
const { createManagerApi } = require('../../../src/integration/manager/manager-preload');

const flush = async () => { for (let i = 0; i < 8; i++) await new Promise(setImmediate); };
function fixture(dispatch, extra = {}) {
  let tick, unload, stopped = false;
  const calls = [];
  const api = createManagerApi({
    ipcRenderer: { invoke: async (channel, method, args) => { calls.push([channel, method, args]); return dispatch(method, args); } },
    setInterval: (callback) => { tick = callback; return { unref() {} }; },
    clearInterval: () => { stopped = true; },
    onUnload: (callback) => { unload = callback; },
    ...extra,
  });
  return { api, calls, async tick() { await tick?.(); await flush(); }, unload: () => unload(), stopped: () => stopped };
}

test('the preload exposes fixed account methods and preserves their argument shapes', async () => {
  const f = fixture(async (method, args) => ({ method, args }));
  assert.equal(f.api.invoke, undefined);
  assert.equal(f.api.getPassword, undefined);
  assert.deepEqual(await f.api.saveAccount({ password: 'synthetic-only' }), { method: 'saveAccount', args: [{ password: 'synthetic-only' }] });
  await f.api.addAccounts([{ gameName: 'Synthetic' }]);
  await f.api.pinAccount('synthetic-id', true, 'extra');
  await f.api.reorderAccounts(['b', 'a']);
  await f.api.minimizeRiot('close');
  await f.api.closeRiot();
  await f.api.dragRiot(10, 20);
  await f.api.installUpdate('2.99.0', 'https://example.invalid/x.exe');
  assert.equal(f.api.revealRiot, undefined);
  assert.equal(f.api.setModal, undefined);
  for (const name of ['copy', 'closeManager', 'patchAccount', 'forgetSession', 'showRiotClient', 'pickClientPath', 'openDataFolder']) assert.equal(f.api[name], undefined);
  assert.deepEqual(f.calls.map((call) => call.slice(1)), [
    ['saveAccount', [{ password: 'synthetic-only' }]],
    ['addAccounts', [[{ gameName: 'Synthetic' }]]],
    ['pinAccount', ['synthetic-id', true]],
    ['reorderAccounts', [['b', 'a']]],
    ['windowAction', ['minimize']], ['windowAction', ['close']], ['windowAction', ['drag']],
    ['installUpdate', []],
  ]);
  f.unload();
});

test('events start after the initialization cursor and only deliver allowed channels', async () => {
  let cursor;
  const f = fixture(async (method, args) => {
    if (method === 'init') return { eventCursor: 7 };
    if (method === 'events') { cursor = args[0]; return { cursor: 9, events: [
      { id: 6, channel: 'account-updated', payload: { id: 'old' } },
      { id: 8, channel: 'account-updated', payload: { id: 'new' } },
      { id: 9, channel: 'arbitrary-ipc', payload: { private: true } },
    ] }; }
  });
  await f.api.init();
  const updates = [];
  const off = f.api.onAccountUpdated((value) => updates.push(value));
  await f.tick();
  assert.equal(cursor, 7);
  assert.deepEqual(updates, [{ id: 'new' }]);
  off();
  f.unload();
  assert.equal(f.stopped(), true);
});

test('a short launch acknowledgement waits for the background operation result', async () => {
  let operation = { id: 'attempt', status: 'running' };
  const f = fixture(async (method) => {
    if (method === 'signIn') return { ok: true, operationId: 'attempt' };
    if (method === 'events') return { cursor: 0, events: [] };
    if (method === 'operation') return operation;
  });
  let resolved = false;
  const result = f.api.signIn('account', 'lol').then((value) => { resolved = true; return value; });
  await flush();
  assert.equal(resolved, false);
  operation = { id: 'attempt', status: 'succeeded' };
  await f.tick();
  assert.deepEqual(await result, { ok: true, gameStarted: true });
  f.unload();
});

test('finished operation events preserve failure and cancellation without retrying credentials', async () => {
  for (const status of ['failed', 'cancelled']) {
    let events = [];
    const f = fixture(async (method) => {
      if (method === 'signIn') return { ok: true, operationId: 'attempt' };
      if (method === 'events') return { cursor: events.length, events };
      if (method === 'operation') return { id: 'attempt', status: 'running' };
    });
    const pending = f.api.signIn('account', 'val');
    await flush();
    events = [{ id: 1, channel: 'sign-in-operation', payload: { id: 'attempt', status, text: 'Synthetic outcome' } }];
    await f.tick();
    assert.deepEqual(await pending, { ok: false, error: 'Synthetic outcome', cancelled: status === 'cancelled' });
    assert.equal(f.calls.filter((call) => call[1] === 'signIn').length, 1);
    f.unload();
  }
});

test('a long sign-in keeps waiting for the backend, which alone says whether it failed', async () => {
  let operation = { id: 'attempt', status: 'running', text: 'Aguardando a atualização do VALORANT terminar…' };
  const realNow = Date.now;
  let clock = realNow();
  Date.now = () => clock;
  try {
    const f = fixture(async (method) => {
      if (method === 'signIn') return { ok: true, operationId: 'attempt' };
      if (method === 'events') return { cursor: 0, events: [] };
      if (method === 'operation') return operation;
    });
    let resolved = false;
    const pending = f.api.signIn('account', 'val').then((value) => { resolved = true; return value; });
    for (let i = 0; i < 5; i++) { clock += 30 * 60000; await f.tick(); }
    assert.equal(resolved, false);
    operation = { id: 'attempt', status: 'failed', text: 'A atualização do jogo não terminou a tempo. Abra o Riot Client para conferir' };
    await f.tick();
    assert.deepEqual(await pending, { ok: false, error: 'A atualização do jogo não terminou a tempo. Abra o Riot Client para conferir', cancelled: false });
    f.unload();
  } finally { Date.now = realNow; }
});

test('closing the view releases waits without cancelling the backend or writing a text', async () => {
  const f = fixture(async (method) => {
    if (method === 'signIn') return { ok: true, operationId: 'attempt' };
    if (method === 'events') return { cursor: 0, events: [] };
    if (method === 'operation') return { id: 'attempt', status: 'running' };
  });
  const pending = f.api.signIn('account', 'lol');
  await flush();
  await f.tick();
  f.unload();
  assert.deepEqual(await pending, { ok: false, cancelled: false, unknown: true });
  assert.equal(f.calls.some((call) => call[1] === 'cancelSignIn'), false);
  await assert.rejects(f.api.init(), /view is closed/);
});

test('a wait whose operation is no longer the current one ends without inventing a cause', async () => {
  let events = [];
  const f = fixture(async (method) => {
    if (method === 'signIn') return { ok: true, operationId: 'attempt' };
    if (method === 'events') return { cursor: events.length, events };
    if (method === 'operation') return { id: 'newer', status: 'running' };
  });
  events = [{ id: 1, channel: 'sign-in-operation', payload: { id: 'older', status: 'failed', text: 'Antigo' } }];
  const pending = f.api.signIn('account', 'lol');
  await flush();
  assert.deepEqual(await pending, { ok: false, cancelled: false, unknown: true });
  f.unload();
});

test('a stale event from an older operation does not end the current wait', async () => {
  let events = [{ id: 1, channel: 'sign-in-operation', payload: { id: 'older', status: 'failed', text: 'Antigo' } }];
  let operation = { id: 'attempt', status: 'running' };
  const f = fixture(async (method) => {
    if (method === 'signIn') return { ok: true, operationId: 'attempt' };
    if (method === 'events') return { cursor: events.length, events };
    if (method === 'operation') return operation;
  });
  let resolved = false;
  const pending = f.api.signIn('account', 'lol').then((value) => { resolved = true; return value; });
  await f.tick();
  assert.equal(resolved, false);
  operation = { id: 'attempt', status: 'failed' };
  await f.tick();
  assert.deepEqual(await pending, { ok: false, error: '', cancelled: false });
  f.unload();
});

test('the preload writes no screen text of its own', () => {
  const fs = require('node:fs');
  const source = fs.readFileSync(require.resolve('../../../src/integration/manager/manager-preload'), 'utf8');
  assert.equal(/error: '[A-Za-z]/.test(source), false);
  for (const text of ['taking longer', 'did not finish', 'did not accept', 'was closed']) assert.equal(source.includes(text), false, text);
  assert.equal(source.includes('signInTimeoutMs'), false);
});

test('a hidden view stops asking for events unless a sign-in is waiting and asks right away when it shows again', async () => {
  let hidden = true, visibility, operation = { id: 'attempt', status: 'running' };
  const f = fixture(async (method) => {
    if (method === 'init') return { eventCursor: 3 };
    if (method === 'events') return { cursor: 3, events: [] };
    if (method === 'signIn') return { ok: true, operationId: 'attempt' };
    if (method === 'operation') return operation;
  }, { hidden: () => hidden, onVisibility: (callback) => { visibility = callback; } });
  const asked = () => f.calls.filter((call) => call[1] === 'events').length;
  visibility();
  await flush();
  assert.equal(asked(), 0);
  await f.api.init();
  for (let i = 0; i < 3; i++) await f.tick();
  assert.equal(asked(), 0);
  const result = f.api.signIn('account', 'lol');
  await flush();
  const during = asked();
  assert.ok(during >= 1);
  await f.tick();
  assert.equal(asked(), during + 1);
  operation = { id: 'attempt', status: 'succeeded' };
  await f.tick();
  assert.deepEqual(await result, { ok: true, gameStarted: true });
  const after = asked();
  await f.tick();
  assert.equal(asked(), after);
  hidden = false;
  visibility();
  await flush();
  assert.equal(asked(), after + 1);
  await f.tick();
  assert.equal(asked(), after + 2);
  hidden = true;
  visibility();
  await f.tick();
  assert.equal(asked(), after + 2);
  f.unload();
  hidden = false;
  visibility();
  await flush();
  assert.equal(asked(), after + 2);
});

test('the update status arrives on its own channel and again after a resynchronization', async () => {
  let round = 0;
  const f = fixture(async (method) => {
    if (method === 'init') return { eventCursor: 0, update: { version: '2.40.0', installing: false } };
    if (method === 'events') return ++round === 1
      ? { cursor: 1, events: [{ id: 1, channel: 'update-status', payload: { version: '2.40.0', installing: true } }] }
      : { cursor: 5, reset: true, events: [] };
  });
  await f.api.init();
  const statuses = [];
  f.api.onUpdateStatus((value) => statuses.push(value));
  await f.tick();
  await f.tick();
  assert.deepEqual(statuses, [{ version: '2.40.0', installing: true }, { version: '2.40.0', installing: false }]);
  f.unload();
});
