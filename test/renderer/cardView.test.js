const test = require('node:test');
const assert = require('node:assert/strict');
const path = require('node:path');
const { pathToFileURL } = require('node:url');
const { RENDERER_DIR } = require('../../src/paths');

const load = (file) => import(pathToFileURL(path.join(RENDERER_DIR, file)).href);

const lolAccount = {
  id: '1', gameName: 'Hextech Fox', tagLine: 'EUW',
  stats: { lol: { level: 412, iconId: 4895, solo: { tier: 'DIAMOND', division: 'II', lp: 57, wins: 98, losses: 87 }, flex: null } },
};

test('the card layout is plates unless list was saved', async () => {
  const { layoutOf, LAYOUTS } = await load('cardView.js');
  assert.deepEqual(LAYOUTS, ['plates', 'list']);
  assert.equal(layoutOf({ cardLayout: 'list' }), 'list');
  for (const settings of [{}, { cardLayout: 'plates' }, { cardLayout: 'grid' }, null, undefined]) assert.equal(layoutOf(settings), 'plates');
});

test('a LoL account becomes the same plain fields for any layout', async () => {
  const { accountView } = await load('cardView.js');
  const { TEXT } = await load('cardsText.js');
  const view = accountView(lolAccount, 'lol', TEXT.pt);
  assert.deepEqual([view.id, view.name, view.tag, view.level], ['1', 'Hextech Fox', 'EUW', 412]);
  assert.match(view.avatar, /profile-icons\/4895\.jpg$/);
  assert.equal(view.accent, '#7b8ff7');
  assert.deepEqual(
    [view.main.name, view.main.tier, view.main.points, view.main.winrate, view.main.games, view.main.wins, view.main.record, view.main.played],
    ['Solo/Duo', 'Diamante II', '57 PdL', 53, 185, 98, '98V 87D', '53% · 185 partidas'],
  );
  assert.match(view.main.crest, /^assets\/rank-diamond\.png$/);
  assert.equal(view.others.length, 1);
  assert.deepEqual([view.others[0].name, view.others[0].ranked, view.others[0].tier, view.others[0].points, view.others[0].played, view.others[0].winrate], ['Flex', false, 'Sem classificação', 'Sem partidas', '', null]);
  assert.equal(accountView({ ...lolAccount, stats: { lol: { ...lolAccount.stats.lol, iconId: -1 } } }, 'lol', TEXT.en).avatar, '');
  assert.equal(accountView(lolAccount, 'lol', TEXT.en).main.played, '53% · 185 games');
});

test('a VALORANT account has one queue with RR progress and the last change', async () => {
  const { accountView } = await load('cardView.js');
  const { TEXT } = await load('cardsText.js');
  const account = { id: '2', gameName: 'Tidal Wave', tagLine: 'BR1', stats: { val: { tier: 18, tierName: 'Diamond 1', rr: 45, level: 120, lastChange: 21, card: 'e9c8d760-4d06-4037-4882-6bab3610d9aa' } } };
  const view = accountView(account, 'val', TEXT.pt);
  assert.equal(view.others.length, 0);
  assert.equal(view.level, 120);
  assert.match(view.avatar, /playercards\/e9c8d760-4d06-4037-4882-6bab3610d9aa\/smallart\.png$/);
  assert.deepEqual([view.main.name, view.main.tier, view.main.points, view.main.progress, view.main.change, view.main.changeTitle], ['Competitivo', 'Diamante 1', '45 RR', 45, 21, 'Última partida: +21 RR']);
  const unrated = accountView({ id: '3', gameName: 'X', tagLine: 'Y', stats: { val: { tier: 0, level: 3 } } }, 'val', TEXT.pt);
  assert.deepEqual([unrated.main.ranked, unrated.main.tier, unrated.main.progress, unrated.main.change], [false, 'Sem classificação', 0, null]);
});

test('the climb to Grandmaster or Challenger comes with the queue', async () => {
  const { accountView } = await load('cardView.js');
  const { TEXT } = await load('cardsText.js');
  const account = { id: '4', gameName: 'A', tagLine: 'B', stats: { lol: { solo: { tier: 'MASTER', division: '', lp: 215, wins: 10, losses: 5, cutoffs: { grandmaster: 300, challenger: 900 } } } } };
  const { climb } = accountView(account, 'lol', TEXT.pt).main;
  assert.deepEqual([climb.tier, climb.label], ['Grão-Mestre', 'faltam 85 PdL']);
  assert.match(climb.crest, /^assets\/rank-grandmaster\.png$/);
});

test('the launch bar names the selected account with its main rank and server', async () => {
  const { selectionView } = await load('cardView.js');
  const { TEXT } = await load('cardsText.js');
  const regions = { euw1: { label: 'EUW' } };
  const account = { ...lolAccount, region: 'euw1', hasPassword: true };
  assert.deepEqual(selectionView(account, 'lol', regions, TEXT.pt), { name: 'Hextech Fox #EUW', detail: 'Diamante II · EUW' });
  assert.deepEqual(selectionView(account, 'lol', regions, TEXT.en), { name: 'Hextech Fox #EUW', detail: 'Diamond II · EUW' });
  assert.deepEqual(selectionView(account, 'val', regions, TEXT.pt), { name: 'Hextech Fox #EUW', detail: 'Sem classificação · EUW' });
  assert.deepEqual(selectionView(account, 'riot', regions, TEXT.pt), { name: 'Hextech Fox #EUW', detail: 'Só entrar na conta · EUW' });
  assert.deepEqual(selectionView({ ...account, region: 'xx9' }, 'riot', regions, TEXT.en), { name: 'Hextech Fox #EUW', detail: 'Only sign in · xx9' });
});

test('the launch bar asks for a password or an account before playing', async () => {
  const { selectionView } = await load('cardView.js');
  const { TEXT } = await load('cardsText.js');
  assert.deepEqual(selectionView({ ...lolAccount, region: 'euw1', hasPassword: false }, 'lol', {}, TEXT.pt), { name: 'Hextech Fox #EUW', detail: TEXT.pt.addPassword });
  assert.deepEqual(selectionView(null, 'lol', {}, TEXT.pt), { name: TEXT.pt.selectAccount, detail: '' });
  assert.deepEqual(selectionView(undefined, 'val', {}, TEXT.en), { name: TEXT.en.selectAccount, detail: '' });
});

test('TFT shows Ranked and Double Up with League tiers and the League level and icon', async () => {
  const { accountView, GAME_QUEUES } = await load('cardView.js');
  const { TEXT } = await load('cardsText.js');
  assert.deepEqual(GAME_QUEUES.tft, ['ranked', 'doubleUp']);
  const account = { ...lolAccount, stats: { ...lolAccount.stats, tft: { ranked: { tier: 'GOLD', division: 'I', lp: 30, wins: 12, losses: 10 }, doubleUp: null } } };
  const view = accountView(account, 'tft', TEXT.pt);
  assert.deepEqual([view.main.name, view.main.tier, view.main.points, view.main.progress, view.main.climb], ['Ranqueada', 'Ouro I', '30 PdL', null, null]);
  assert.deepEqual([view.others[0].name, view.others[0].tier], ['Dupla', 'Sem classificação']);
  assert.equal(view.level, 412);
  assert.match(view.avatar, /profile-icons\/4895\.jpg$/);
  assert.equal(accountView(account, 'tft', TEXT.en).others[0].name, 'Double Up');
});

test('the launch bar names 2XKO and Runeterra, which have no rank in Eclipse', async () => {
  const { selectionView, GAME_NAMES } = await load('cardView.js');
  const { TEXT } = await load('cardsText.js');
  const account = { ...lolAccount, region: 'euw1', hasPassword: true };
  const regions = { euw1: { label: 'EUW' } };
  assert.deepEqual(Object.keys(GAME_NAMES), ['lol', 'val', 'tft', '2xko', 'lor', 'riot']);
  assert.equal(selectionView(account, '2xko', regions, TEXT.pt).detail, '2XKO · EUW');
  assert.equal(selectionView(account, 'lor', regions, TEXT.en).detail, 'Legends of Runeterra · EUW');
  assert.equal(selectionView(account, 'tft', regions, TEXT.pt).detail, 'Sem classificação · EUW');
});

test('a tab without its own rank says which game the rank comes from', async () => {
  const { queueLabel } = await load('cardView.js');
  const { TEXT } = await load('cardsText.js');
  assert.deepEqual(queueLabel('lol', 'lol', 'solo', TEXT.pt), { label: 'Solo/Duo', title: '', column: 'Solo/Duo' });
  assert.deepEqual(queueLabel('riot', 'lol', 'solo', TEXT.pt), { label: 'Elo do League', title: 'Solo/Duo · League of Legends', column: 'Solo/Duo · League' });
  assert.deepEqual(queueLabel('2xko', 'val', 'competitive', TEXT.en), { label: 'VALORANT rank', title: 'Competitive · VALORANT', column: 'Competitive · VALORANT' });
});

test('League and TFT plates show the default level border until the equipped border is read from the game', async () => {
  const { TEXT } = await load('cardsText.js');
  const { accountView } = await load('cardView.js');
  const plain = { id: 'a', gameName: 'A', tagLine: 'BR1', stats: { lol: { level: 10, iconId: 1 }, val: { tier: 9, tierName: 'Silver 1', level: 45 } } };
  assert.match(accountView(plain, 'lol', TEXT.pt).border.src, /theme-1-border\.png$/);
  assert.match(accountView(plain, 'tft', TEXT.pt).border.src, /theme-1-border\.png$/);
  assert.equal(accountView(plain, 'val', TEXT.pt).border, null);
  const read = { ...plain, stats: { lol: { level: 143, iconId: 1, border: { kind: 'ranked', tier: 'GOLD' } }, val: { ...plain.stats.val, border: 'level' } } };
  assert.equal(accountView(read, 'lol', TEXT.pt).border.kind, 'ranked');
  assert.match(accountView(read, 'tft', TEXT.pt).border.src, /gold\.png$/);
  const chosen = { ...plain, stats: { lol: { level: 143, iconId: 1, border: { kind: 'level', theme: 2 } } } };
  assert.match(accountView(chosen, 'lol', TEXT.pt).border.src, /theme-2-border\.png$/);
  const odd = { ...plain, stats: { lol: { level: 143, iconId: 1, border: { kind: 'ranked', tier: '../x' } } } };
  assert.match(accountView(odd, 'lol', TEXT.pt).border.src, /theme-6-border\.png$/);
  assert.match(accountView(read, 'val', TEXT.pt).border.src, /levelborders\/9c4afb15-40d7-3557-062a-4bb198cb9958\//);
  assert.equal(accountView({ ...plain, stats: { lol: { iconId: 1 } } }, 'lol', TEXT.pt).border, null);
});

test('League and TFT plates hang the banner read from the League, or the default banner, and VALORANT plates use the tall card art', async () => {
  const { TEXT } = await load('cardsText.js');
  const { accountView } = await load('cardView.js');
  const account = { id: 'a', gameName: 'A', tagLine: 'BR1', stats: { lol: { level: 10, iconId: 1, banner: 'gold', solo: { tier: 'DIAMOND', division: 'I', lp: 1, wins: 1, losses: 1 } }, tft: { ranked: { tier: 'SILVER', division: 'I', lp: 1, wins: 1, losses: 1 } }, val: { tier: 9, tierName: 'Silver 1', level: 45, card: '70cecca0-4b4b-9ad4-1652-bebe785ef8e8' } } };
  assert.match(accountView(account, 'lol', TEXT.pt).banner, /bannerskins\/gold\.png$/);
  assert.match(accountView(account, 'tft', TEXT.pt).banner, /bannerskins\/gold\.png$/);
  const unread = { ...account, stats: { ...account.stats, lol: { ...account.stats.lol, banner: undefined } } };
  assert.match(accountView(unread, 'lol', TEXT.pt).banner, /bannerskins\/default\.png$/);
  assert.match(accountView(unread, 'tft', TEXT.pt).banner, /bannerskins\/default\.png$/);
  assert.equal(accountView(account, 'lol', TEXT.pt).art, null);
  const val = accountView(account, 'val', TEXT.pt);
  assert.equal(val.banner, null);
  assert.match(val.art, /playercards\/70cecca0-4b4b-9ad4-1652-bebe785ef8e8\/largeart\.png$/);
});

test('start with Windows is sent only when it exists and the box changed', async () => {
  const { startupChange } = await load('cardView.js');
  assert.equal(startupChange(false, true), true);
  assert.equal(startupChange(true, false), false);
  assert.equal(startupChange(true, true), undefined);
  assert.equal(startupChange(false, false), undefined);
  assert.equal(startupChange(null, true), undefined);
  assert.equal(startupChange(undefined, false), undefined);
});

test('an account without rank still gets the unranked icon of its game', async () => {
  const { accountView } = await load('cardView.js');
  const { TEXT } = await load('cardsText.js');
  const val = accountView({ id: '3', gameName: 'Sage Main', tagLine: 'BR1', stats: { val: { tier: 0, level: 20 } } }, 'val', TEXT.pt).main;
  assert.equal(val.ranked, false);
  assert.match(val.crest, /^https:\/\/media\.valorant-api\.com\/competitivetiers\/[0-9a-f-]+\/0\/largeicon\.png$/);
  const fresh = accountView({ id: '4', gameName: 'New', tagLine: 'BR1', stats: {} }, 'val', TEXT.pt).main;
  assert.equal(fresh.crest, val.crest);
  const lol = accountView({ id: '5', gameName: 'Fox', tagLine: 'EUW', stats: { lol: { level: 30, solo: null, flex: null } } }, 'lol', TEXT.pt).main;
  assert.equal(lol.ranked, false);
  assert.match(lol.crest, /ranked-mini-crests\/unranked\.svg$/);
});

test('the page is always dark and has no theme switch', async () => {
  const fs = require('node:fs');
  const html = fs.readFileSync(path.join(RENDERER_DIR, 'cards.html'), 'utf8');
  const css = fs.readFileSync(path.join(RENDERER_DIR, 'cards.css'), 'utf8');
  assert.doesNotMatch(html, /page-theme/);
  assert.doesNotMatch(css, /data-page|page-theme/);
  assert.match(css, /^:root \{ --backdrop: #111316;/);
  const view = await load('cardView.js');
  for (const name of ['PAGE_THEMES', 'pageThemeOf', 'otherPageTheme']) assert.equal(view[name], undefined, name);
  const { TEXT } = await load('cardsText.js');
  for (const text of [TEXT.pt, TEXT.en]) for (const key of ['darkPage', 'lightPage']) assert.equal(text[key], undefined, key);
});

test('the Riot tab shows the account and the main rank of every game it is marked for', async () => {
  const { riotView, RIOT_GAMES, RIOT_ACCENT } = await load('cardView.js');
  const { TEXT } = await load('cardsText.js');
  const account = { ...lolAccount, stats: { ...lolAccount.stats, val: { tier: 18, tierName: 'Diamond 1', rr: 45, card: 'e9c8d760-4d06-4037-4882-6bab3610d9ea' } } };
  const view = riotView(account, ['lol', 'val', '2xko'], 'EUW', TEXT.pt);
  assert.deepEqual(RIOT_GAMES, ['lol', 'val', 'tft']);
  assert.deepEqual([view.id, view.name, view.tag, view.region, view.accent], ['1', 'Hextech Fox', 'EUW', 'EUW', RIOT_ACCENT]);
  assert.match(view.avatar, /profile-icons\/4895\.jpg$/);
  assert.deepEqual(view.ranks.map(rank => [rank.game, rank.shown, rank.ranked, rank.tier, rank.points]), [
    ['lol', true, true, 'Diamante II', '57 PdL'],
    ['val', true, true, 'Diamante 1', '45 RR'],
    ['tft', false, false, 'Sem classificação', ''],
  ]);
  assert.match(view.ranks[0].icon, /^assets\/game-lol\.png$/);
  const valOnly = riotView({ id: '2', gameName: 'Sage', tagLine: 'BR1', stats: { val: { tier: 0, card: 'e9c8d760-4d06-4037-4882-6bab3610d9ea' } } }, ['val'], '', TEXT.pt);
  assert.match(valOnly.avatar, /playercards\/e9c8d760-4d06-4037-4882-6bab3610d9ea\/smallart\.png$/);
  assert.equal(riotView({ id: '3', gameName: 'New', tagLine: 'NA1', stats: {} }, ['lol'], 'NA', TEXT.pt).avatar, '');
});

test('the LoL plate has the profile splash behind it and the TFT plate puts the companion, or else the icon, on the board', async () => {
  const { accountView } = await load('cardView.js');
  const { TEXT } = await load('cardsText.js');
  const look = { ...lolAccount, stats: { ...lolAccount.stats, lol: { ...lolAccount.stats.lol, splash: 'characters/ahri/skins/base/images/ahri_splash_centered_0.jpg', companion: 'tooltip_choncc_classic_tier1' } } };
  const lol = accountView(look, 'lol', TEXT.pt);
  assert.match(lol.splash, /\/assets\/characters\/ahri\/skins\/base\/images\/ahri_splash_tile_0\.jpg$/);
  assert.equal(lol.board, null);
  assert.match(accountView(look, 'tft', TEXT.pt).board, /\/loadouts\/companions\/tooltip_choncc_classic_tier1\.png$/);
  assert.equal(accountView(look, 'tft', TEXT.pt).splash, null);
  assert.match(accountView(lolAccount, 'tft', TEXT.pt).board, /profile-icons\/4895\.jpg$/);
  assert.equal(accountView(lolAccount, 'lol', TEXT.pt).splash, null);
  assert.equal(accountView({ ...lolAccount, stats: { lol: { ...lolAccount.stats.lol, iconId: -1 } } }, 'tft', TEXT.pt).board, null);
});

test('only a running sign-in greys the cards and marks the account being signed in', async () => {
  const { signingState } = await load('cardView.js');
  assert.deepEqual(signingState({ status: 'running', accountId: 'a' }, 'a'), { running: true, playing: true });
  assert.deepEqual(signingState({ status: 'running', accountId: 'a' }, 'b'), { running: true, playing: false });
  assert.deepEqual(signingState({ status: 'running', accountId: 'a' }), { running: true, playing: false });
  for (const status of ['succeeded', 'failed', 'cancelled']) assert.deepEqual(signingState({ status, accountId: 'a' }, 'a'), { running: false, playing: false });
  assert.deepEqual(signingState(null, 'a'), { running: false, playing: false });
});

test('the update bar shows a valid version, waits for the sign-in and hides until the next version', async () => {
  const { updateView } = await load('cardView.js');
  const { TEXT } = await load('cardsText.js');
  const text = TEXT.pt;
  assert.deepEqual(updateView(null, {}, text), { hidden: true });
  for (const version of ['2.33.0-beta', '../x', 2330, '']) assert.deepEqual(updateView({ version, installing: false }, {}, text), { hidden: true }, String(version));
  assert.deepEqual(updateView({ version: '2.33.0', installing: false }, {}, text), { hidden: false, title: 'Eclipse 2.33.0 disponível', hint: text.updateHint, button: 'Atualizar agora', disabled: false, dismissable: true });
  const waiting = updateView({ version: '2.33.0', installing: false }, { busy: true }, text);
  assert.equal(waiting.disabled, true);
  assert.equal(waiting.hint, text.updateAfterSignIn);
  assert.deepEqual(updateView({ version: '2.33.0', installing: false }, { dismissed: '2.33.0' }, text), { hidden: true });
  assert.equal(updateView({ version: '2.34.0', installing: false }, { dismissed: '2.33.0' }, text).hidden, false);
  const installing = updateView({ version: '2.33.0', installing: true }, { dismissed: '2.33.0' }, text);
  assert.deepEqual([installing.hidden, installing.disabled, installing.dismissable, installing.button, installing.hint], [false, true, false, 'Atualizando…', text.updateInstalling]);
  assert.equal(updateView({ version: '2.33.0', installing: false }, {}, TEXT.en).title, 'Eclipse 2.33.0 available');
});

test('the launch bar has the same white as the Riot sign-in panel that the cover matches', () => {
  const fs = require('node:fs');
  const { OVERLAY_COVER_FILE } = require('../../src/paths');
  const cards = fs.readFileSync(path.join(RENDERER_DIR, 'cards.css'), 'utf8');
  const cover = fs.readFileSync(path.join(path.dirname(OVERLAY_COVER_FILE), 'cover.css'), 'utf8');
  const panel = cover.match(/html, body \{[^}]*background: (#[0-9a-f]{6})/)[1];
  assert.equal(panel, '#fcfcfc');
  assert.equal(cards.match(/\.launch-bar \{[^}]*background: (#[0-9a-f]{6})/)[1], panel);
});

test('unselected game icons are dark so they stand out on the white launch bar', () => {
  const fs = require('node:fs');
  const css = fs.readFileSync(path.join(RENDERER_DIR, 'cards.css'), 'utf8');
  const dark = 'filter: grayscale(1) brightness(.2); opacity: .85;';
  assert.ok(css.includes(`#games img { width: 30px; height: 30px; object-fit: contain; ${dark}`));
  assert.ok(css.includes(`#games button:not([aria-pressed=true]):not(:hover) img { ${dark} }`));
  assert.ok(css.includes('.account-dialog label.game-pick img { width: 24px; height: 24px; object-fit: contain; filter: grayscale(1); opacity: .3;'));
  const html = fs.readFileSync(path.join(RENDERER_DIR, 'cards.html'), 'utf8');
  assert.match(html, /data-game="lol"[^>]*><img src="assets\/game-lol\.png"/);
  assert.ok(fs.existsSync(path.join(RENDERER_DIR, 'assets', 'game-lol.png')));
  assert.ok(!fs.existsSync(path.join(RENDERER_DIR, 'assets', 'game-lol.svg')));
});

test('the Riot avatar puts white behind the cut-out fist of the Riot icon', () => {
  const fs = require('node:fs');
  const css = fs.readFileSync(path.join(RENDERER_DIR, 'cards.css'), 'utf8');
  assert.ok(css.includes('.plate .riot-avatar span.portrait { background: url("assets/riot.png") center / 64px no-repeat, radial-gradient(circle, #ffffff 0 22px, #d32f2f 22px); }'));
});

test('the Riot icon is drawn larger so its circle, inside a transparent margin, matches the other game icons', () => {
  const fs = require('node:fs');
  const css = fs.readFileSync(path.join(RENDERER_DIR, 'cards.css'), 'utf8');
  assert.ok(css.includes('#games [data-game=riot] img { width: 34px; height: 34px; }'));
  assert.ok(css.includes('#games [data-game=riot] img { width: 30px; height: 30px; }'));
});

test('the League tab draws the Play button of the League client from its own images and only there', () => {
  const fs = require('node:fs');
  const css = fs.readFileSync(path.join(RENDERER_DIR, 'cards.css'), 'utf8');
  const images = [...css.matchAll(/url\(assets\/(lol-play[^)]*\.png)\)/g)].map(match => match[1]);
  assert.deepEqual([...new Set(images)].sort(), ['lol-play-disabled.png', 'lol-play-frame-disabled.png', 'lol-play-frame.png', 'lol-play-hover.png', 'lol-play-pressed.png', 'lol-play.png']);
  for (const image of images) assert.ok(fs.existsSync(path.join(RENDERER_DIR, 'assets', image)), image);
  const rules = css.split('\n').filter(line => line.includes('lol-play'));
  assert.ok(rules.every(line => line.includes('body[data-theme=lol] #play')));
  assert.ok(css.includes('body[data-theme=lol] #play::after { content: \'\'; position: absolute;'));
  assert.ok(css.includes('background: url(assets/game-lol.png) center / contain no-repeat;'));
  assert.ok(css.includes('body[data-theme=lol] #play > span { display: none; }'));
  assert.ok(css.includes('body[data-theme=lol] #play:disabled { opacity: 1;'));
});

test('a card with a cut corner opens its clip while signing in so the badge and the red ring are not cut', () => {
  const fs = require('node:fs');
  const css = fs.readFileSync(path.join(RENDERER_DIR, 'cards.css'), 'utf8');
  assert.match(css, /\.signing \{ position: absolute; z-index: 4; top: -13px;/);
  for (const theme of ['val', '"2xko"']) {
    assert.ok(css.includes(`body[data-theme=${theme}] .plate-card { clip-path: polygon(`), theme);
    const start = `body[data-theme=${theme}] #cards.is-signing .plate-card.is-playing { clip-path: polygon(evenodd, -60px -60px, `;
    const at = css.indexOf(start);
    assert.ok(at >= 0, theme);
    const rule = css.slice(at, css.indexOf('}', at));
    assert.ok(rule.includes('calc(100% + 60px) calc(100% + 60px)'), theme);
  }
  assert.ok(css.includes('body[data-theme=val] #cards.is-signing .plate-card.is-playing::after { top: 2px; right: -5px; width: 22px; height: 8px; transform-origin: center; transform: rotate(45deg); background: #d53235; }'));
  assert.ok(css.includes('body[data-theme="2xko"] #cards.is-signing .plate-card.is-playing::before { top: 2px; left: -5px; }'));
  assert.ok(css.includes('body[data-theme="2xko"] #cards.is-signing .plate-card.is-playing::after { right: -5px; bottom: 2px; }'));
});

test('the TFT tab draws the Play button of the TFT hub from its own images and only there', () => {
  const fs = require('node:fs');
  const css = fs.readFileSync(path.join(RENDERER_DIR, 'cards.css'), 'utf8');
  const images = [...css.matchAll(/url\(assets\/(tft-play[^)]*\.png)\)/g)].map(match => match[1]);
  assert.deepEqual([...new Set(images)].sort(), ['tft-play-disabled.png', 'tft-play-hover.png', 'tft-play-pressed.png', 'tft-play.png']);
  for (const image of images) assert.ok(fs.existsSync(path.join(RENDERER_DIR, 'assets', image)), image);
  assert.ok(css.split('\n').filter(line => line.includes('tft-play')).every(line => line.includes('body[data-theme=tft] #play')));
  assert.ok(css.includes('body[data-theme=tft] #play > span { display: none; }'));
  assert.ok(css.includes('body[data-theme=tft] #play:disabled { opacity: 1;'));
});

test('the VALORANT tab draws the red button of the VALORANT site with its open frame, corner square and slanted sweep', () => {
  const fs = require('node:fs');
  const css = fs.readFileSync(path.join(RENDERER_DIR, 'cards.css'), 'utf8');
  assert.ok(css.includes('body[data-theme=val] #play { --frame: rgba(15, 25, 35, .45); --fill: #ff4655; --sweep: #0f1923; --corner: #0f1923;'));
  assert.ok(css.includes('linear-gradient(var(--frame), var(--frame)) left top / 1px calc(50% - 4px) no-repeat'));
  assert.ok(css.includes('body[data-theme=val] #play::before { content: \'\'; position: absolute; z-index: -1; inset: 6px; background: var(--sweep); clip-path: polygon(0 0, 0 0, -14px 100%, -14px 100%);'));
  assert.ok(css.includes('body[data-theme=val] #play:not(:disabled):hover::before { clip-path: polygon(0 0, calc(100% + 14px) 0, 100% 100%, 0 100%); }'));
  assert.ok(css.includes('body[data-theme=val] #play::after { content: \'\'; position: absolute; right: 6px; bottom: 6px; width: 6px; height: 6px;'));
  assert.ok(css.includes('body[data-theme=val] #play.is-cancel { --fill: #0f1923; --sweep: #ff4655; --corner: #ff4655; }'));
  assert.ok(css.includes('body[data-theme=val] #play > span { display: none; }'));
});

test('the game Play buttons drop the red glow that the plain Play button gets on hover', () => {
  const fs = require('node:fs');
  const css = fs.readFileSync(path.join(RENDERER_DIR, 'cards.css'), 'utf8');
  assert.ok(css.includes('#play:not(:disabled):not(.is-cancel):hover { box-shadow: 0 0 18px'));
  assert.ok(css.includes('body:is([data-theme=lol], [data-theme=val], [data-theme=tft]) #play:not(:disabled):not(.is-cancel):hover { box-shadow: none; }'));
});

test('the cards refuse a Riot ID without a tag, a repeated account and a sign-in while Eclipse updates', () => {
  const fs = require('node:fs');
  const js = fs.readFileSync(path.join(RENDERER_DIR, 'cards.js'), 'utf8');
  assert.ok(js.includes("if (split < 1 || !riotId.slice(split + 1).trim()) { markInvalid(form, 'riotId'); throw new Error(t().riotIdInvalid); }"));
  assert.ok(js.includes('const twin = duplicateOf(state.accounts, input, previous);'));
  assert.ok(js.includes('if (duplicates.length) throw new Error(text.batchDuplicate(duplicates[0].line, duplicates[0].name));'));
  assert.ok(js.includes("const updating = () => state.update?.installing === true;"));
  assert.ok(js.includes("$('#play').disabled = running ? cancelling : busy() || updating() || !selected?.hasPassword;"));
  assert.equal((js.match(/if \(busy\(\) \|\| updating\(\) \|\| /g) || []).length, 2);
});

test('the refresh interval cannot be left empty and the empty footer text wraps instead of being cut', () => {
  const fs = require('node:fs');
  const html = fs.readFileSync(path.join(RENDERER_DIR, 'cards.html'), 'utf8');
  assert.ok(html.includes('<input name="refreshMinutes" type="number" min="0" max="10080" required>'));
  const css = fs.readFileSync(path.join(RENDERER_DIR, 'cards.css'), 'utf8');
  assert.ok(css.includes('.selection:has(#selected-label[hidden]) strong { white-space: normal; }'));
});

test('the stylesheet only loads images the page policy accepts, so the TFT board grid is a file and not inline data', () => {
  const fs = require('node:fs');
  const css = fs.readFileSync(path.join(RENDERER_DIR, 'cards.css'), 'utf8');
  const html = fs.readFileSync(path.join(RENDERER_DIR, 'cards.html'), 'utf8');
  assert.match(html, /img-src 'self' blob: https:\/\/raw\.communitydragon\.org https:\/\/media\.valorant-api\.com;/);
  assert.equal(css.includes('data:'), false);
  for (const [, url] of css.matchAll(/url\(([^)]*)\)/g)) {
    const clean = url.replace(/^["']|["']$/g, '');
    if (clean.startsWith('var(') || clean.startsWith('https://raw.communitydragon.org/')) continue;
    assert.ok(fs.existsSync(path.join(RENDERER_DIR, clean)), clean);
  }
  assert.ok(css.includes('.hero-board::before { content: \'\'; position: absolute; inset: -20px; background-image: url(assets/tft-board-grid.svg);'));
});

test('a cancel shows Cancelling at once and turns the button off until the sign-in really stops', async () => {
  const fs = require('node:fs');
  const js = fs.readFileSync(path.join(RENDERER_DIR, 'cards.js'), 'utf8');
  assert.ok(js.includes('if (!running) state.cancelling = false;'));
  assert.ok(js.includes('<span class="signing-ring"></span>${esc(state.cancelling ? text.cancelling : text.signingIn)}</span>'));
  assert.ok(js.includes("$('#play').innerHTML = cancelling ? esc(text.cancelling) : running ? esc(text.cancel) : busy()"));
  assert.ok(js.includes(['    if (state.cancelling) return;', '    state.cancelling = true;', '    render();', '    return api.cancelSignIn()'].join('\n')));
  const { TEXT } = await import(pathToFileURL(path.join(RENDERER_DIR, 'cardsText.js')).href);
  assert.equal(TEXT.pt.cancelling, 'Cancelando…');
  assert.equal(TEXT.en.cancelling, 'Cancelling…');
});

test('the attention bar shows the reason the sign-in gave and hides when nothing is pending', async () => {
  const { attentionView } = await load('cardView.js');
  const { TEXT } = await load('cardsText.js');
  const twoFactor = { status: 'running', needsAttention: true, attentionReason: 'two_factor', text: 'A Riot pede seu código de 2FA. Digite-o na tela da Riot' };
  assert.deepEqual(attentionView(twoFactor, TEXT.pt), { hidden: false, text: 'A Riot pede seu código de 2FA. Digite-o na tela da Riot' });
  assert.deepEqual(attentionView({ ...twoFactor, text: '  ' }, TEXT.pt), { hidden: false, text: TEXT.pt.attention });
  for (const operation of [null, undefined, { ...twoFactor, status: 'failed' }, { ...twoFactor, needsAttention: false }, { ...twoFactor, needsAttention: 'true' }]) {
    assert.deepEqual(attentionView(operation, TEXT.en), { hidden: true, text: '' });
  }
  for (const text of [TEXT.pt, TEXT.en]) assert.equal(/verifica/i.test(text.attention), false, text.attention);
});

test('a failure from the account service is shown as the host gave it, or the generic text when it gave none', async () => {
  const { failureText } = await load('cardView.js');
  assert.equal(failureText('Espere o login terminar para mudar esta conta', 'Não foi possível salvar.'), 'Espere o login terminar para mudar esta conta');
  for (const error of [undefined, null, '', '   ', new Error('The account view is closed'), { message: 'x' }, 42]) assert.equal(failureText(error, 'Genérico'), 'Genérico');
});

test('the cards notice line is only cleared by the user and every service failure goes through the host text', () => {
  const fs = require('node:fs');
  const js = fs.readFileSync(path.join(RENDERER_DIR, 'cards.js'), 'utf8');
  const updated = js.split('\n').find((line) => line.startsWith('api.onAccountUpdated('));
  assert.ok(updated);
  assert.equal(updated.includes('notice('), false);
  for (const line of js.split('\n').filter((item) => /^api\.on[A-Z]/.test(item))) assert.equal(line.includes('notice()'), false, line);
  assert.ok(js.includes("const attention = attentionView(state.operation, text);"));
  assert.equal(js.includes("$('#status-text').textContent = text.attention;"), false);
  assert.equal(/catch \{ [^}]*Failed/.test(js), false);
  assert.ok(js.includes("if (!result.ok && !result.cancelled && !result.unknown) notice(result.error || t().signInFailed);"));
  assert.ok(js.includes("else if (!result) notice(failureText(failure, t().actionFailed));"));
});

test('the account dialog follows the Riot sign-in screen and keeps the fields the form logic reads', () => {
  const fs = require('node:fs');
  const html = fs.readFileSync(path.join(RENDERER_DIR, 'cards.html'), 'utf8');
  const css = fs.readFileSync(path.join(RENDERER_DIR, 'cards.css'), 'utf8');
  const js = fs.readFileSync(path.join(RENDERER_DIR, 'cards.js'), 'utf8');
  const dialog = html.slice(html.indexOf('<dialog id="account-dialog"'), html.indexOf('</dialog>', html.indexOf('<dialog id="account-dialog"')));
  for (const name of ['riotId', 'username', 'password', 'batch', 'region', 'gamesAll']) assert.match(dialog, new RegExp(`name="${name}"`), name);
  assert.equal((dialog.match(/name="games" value=/g) || []).length, 5);
  for (const id of ['account-title', 'use-seen', 'game-picks', 'add-mode', 'delete-account', 'reveal-password']) assert.match(dialog, new RegExp(`id="${id}"`), id);
  assert.match(dialog, /<label class="riot-field single-field"><input name="riotId"[^>]*><span data-t="riotId">/);
  assert.match(dialog, /<button type="submit" class="riot-submit" aria-label="Salvar conta" data-t-aria="saveAccount"/);
  assert.match(dialog, /<button type="button" id="reveal-password" class="reveal" aria-pressed="false"/);
  assert.ok(!dialog.includes('mode-tabs') && !dialog.includes('form-grid'));
  assert.ok(css.includes('.account-dialog .riot-field:not(:focus-within) input:placeholder-shown + span { transform: translateY(15px); }'));
  assert.ok(css.includes('.account-dialog .riot-field:focus-within { border-color: var(--riot-ink); background: #fff; }'));
  assert.ok(css.includes('--riot-red: #d53235;') && css.includes('--riot-motion: .1s ease-out;'));
  assert.ok(css.includes('width: 64px; height: 64px;') && css.includes('border-radius: 20px;'));
  assert.ok(css.includes('.account-dialog .riot-secret.is-caps .caps { display: flex; }'));
  assert.ok(html.indexOf('<p class="form-error"') < html.indexOf('<div class="riot-fields">'));
  assert.ok(css.includes('.account-dialog .riot-submit:disabled {'));
  assert.ok(css.includes('#add-mode button[aria-pressed=true] { display: none; }'));
  assert.ok(js.includes("submit.disabled = submit.classList.contains('is-busy') || !form.checkValidity();"));
  assert.ok(js.includes("$('#account-dialog').addEventListener('close', () => showPassword(false));"));
  assert.ok(js.includes("form.elements.batch.required = batch;"));
  assert.ok(js.includes('setGames(form, account ? gamesOf(account) : []);'));
  assert.ok(!dialog.slice(dialog.indexOf('id="game-picks"')).includes(' checked'));
  assert.ok(js.includes('return games.length ? games : ACCOUNT_GAMES.slice();'));
});

test('the toolbar, the view bar and the filter panel use the Riot label style on the dark page', () => {
  const fs = require('node:fs');
  const css = fs.readFileSync(path.join(RENDERER_DIR, 'cards.css'), 'utf8');
  const html = fs.readFileSync(path.join(RENDERER_DIR, 'cards.html'), 'utf8');
  const label = 'font-size: 10px; font-weight: 800; letter-spacing: .8px; text-transform: uppercase;';
  const box = 'height: 34px; border: 2px solid rgba(255, 255, 255, .12); border-radius: 4px;';
  const rule = (selector) => css.split('\n').find((line) => line.startsWith(`${selector} {`)) || '';
  for (const selector of ['#filters', '.toolbar select', '.toolbar .search input']) assert.ok(rule(selector).includes(box), selector);
  for (const selector of ['#filters', '.toolbar select', '.toolbar .add-account', '.filter-chip', '.refresh-info']) assert.ok(rule(selector).includes(label), selector);
  assert.ok(rule('.toolbar .add-account').includes('border: 2px solid #d53235; border-radius: 4px; background: #d53235;'));
  assert.ok(rule('.toolbar .add-account:hover::before').includes('opacity: .15;'));
  assert.ok(rule('.filter-chip[aria-pressed=true], .filter-chip[aria-pressed=true]:hover').includes('border-color: #d53235;'));
  assert.ok(!css.includes('border-radius: 20px; background: var(--accent)'));
  assert.ok(!/\.toolbar[^{]*\{[^}]*border-radius: 20px/.test(css));
  assert.match(html, /<select id="sort"[^>]*><\/select><svg class="chev"/);
});

