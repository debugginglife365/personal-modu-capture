// 화면 동작 시험: 백엔드를 가짜로 두고 헤드리스 Chrome으로 조작한다.
// 실행: node tools/ui-test.js <캡처를 둘 폴더>
const { chromium } = require(process.env.PLAYWRIGHT || 'playwright-core');
const http = require('http'), fs = require('fs'), path = require('path');
const root = path.join(__dirname, '../ui'), out = process.argv[2] || '.';
fs.mkdirSync(out, { recursive: true });
const types = { '.js': 'text/javascript', '.css': 'text/css', '.html': 'text/html', '.woff2': 'font/woff2' };
const srv = http.createServer((q, r) => {
  if (q.url === '/favicon.ico') { r.statusCode = 204; return r.end(); }
  const f = path.join(root, q.url === '/' ? 'index.html' : path.basename(q.url));
  r.setHeader('content-type', types[path.extname(f)] || 'application/octet-stream');
  r.end(fs.readFileSync(f));
}).listen(8791, '127.0.0.1');
let failed = 0;
const check = (name, ok, extra = '') => { if (!ok) failed++; console.log(ok ? 'PASS' : 'FAIL', name, extra); };
(async () => {
  const b = await chromium.launch({ executablePath: '/usr/bin/google-chrome' });
  const p = await b.newPage({ viewport: { width: 1100, height: 740 } });
  p.setDefaultTimeout(8000);
  const errors = [];
  p.on('pageerror', e => errors.push(e.message));
  p.on('console', m => m.type() === 'error' && errors.push(m.text()));
  await p.addInitScript(() => {
    window.calls = []; const on = {};
    window.__TAURI__ = {
      event: { listen: (n, f) => { on[n] = f; } },
      core: { invoke: async function (cmd, arg) {
        calls.push([cmd, arg instanceof Uint8Array ? arg.length : arg]);
        if (cmd === 'get_hotkeys') return { keys: { region: 'Ctrl+Shift+X' }, ok: true };
        window.hist ||= {}; const h = window.hist;
        if (cmd === 'history_put') { const o = arguments[2].headers; (h[o.id] ||= {})[o.part] = arg; return; }
        if (cmd === 'history_list') return Object.keys(h).filter(k => !h[k].gone).sort().reverse().map(id => ({ id }));
        if (cmd === 'history_get') return h[arg.id][arg.part];
        if (cmd === 'history_prune') { if (arg.days === 0) Object.values(h).forEach(v => v.gone = true); return; }
        if (cmd === 'history_delete') { arg.ids.forEach(i => h[i].gone = true); return; }
        if (cmd === 'history_restore') { arg.ids.forEach(i => delete h[i].gone); return; }
        if (cmd === 'app_version') return '0.2.0';
        if (cmd === 'update_check') { await window.updWait; return window.upd === undefined ? '0.3.0' : window.upd; }
        if (cmd === 'update_install') return new Promise((_, no) => { window.updFail = no; });
        if (cmd === 'folders') return { save: 'C:\\Users\\tester\\Pictures\\모두의 캡쳐', history: 'C:\\Users\\tester\\AppData\\Local\\ModuCapture\\history' };
        if (cmd === 'folder_pick') return true;
        if (cmd === 'name_rule') return '캡쳐_{time}';
        if (cmd === 'save_image') return 'C:\\Users\\tester\\Pictures\\모두의 캡쳐\\캡쳐_100000.png';
        if (cmd === 'shot_windows') return [{ x: 200, y: 100, w: 800, h: 500 }, { x: 0, y: 0, w: 1600, h: 900 }];
        if (cmd === 'analyze') return { lines: [{ text: '이름: 홍길동', rect: [100, 210, 260, 40] }, { text: '전화: 010-0000-0000', rect: [100, 300, 380, 40] }],
          found: [{ kind: 'phone', label_ko: '전화번호', label_en: 'Phone', sure: true, preview: '010-****-**00', rects: [[200, 300, 280, 45]] },
            { kind: 'account', label_ko: '계좌번호', label_en: 'Bank account', sure: false, preview: '123-**-****90', rects: [[200, 390, 200, 45]] }],
          codes: ['https://example.com'], ocr_error: null, install_command: null };
        if (cmd === 'shot_png') {
          const c = document.createElement('canvas'); c.width = 1600; c.height = 900;
          const x = c.getContext('2d'); x.fillStyle = '#fff'; x.fillRect(0, 0, 1600, 900);
          x.fillStyle = '#222'; x.font = '40px sans-serif';
          ['고객 정보 (가짜 예시)', '이름: 홍길동', '전화: 010-0000-0000', '메모: 내일 다시 연락'].forEach((s, i) => x.fillText(s, 100, 150 + i * 90));
          return new Uint8Array(await (await new Promise(r => c.toBlob(r))).arrayBuffer());
        }
      } },
    };
    window.emit = (n, payload) => on[n]({ payload });
  });
  await p.goto('http://127.0.0.1:8791/');
  const shot = n => p.screenshot({ path: path.join(out, n + '.png') });
  const state = () => p.evaluate(() => ({ n: shapes.length, types: shapes.map(s => s.type), size: base && [base.width, base.height] }));
  const drag = async (a, c) => { await p.mouse.move(...a); await p.mouse.down(); await p.mouse.move(...c, { steps: 5 }); await p.mouse.up(); };
  const capture = async kind => { await p.evaluate(k => emit('captured', k), kind); if (kind !== 'full') await p.waitForSelector('#overlay:not([hidden])'); };
  await shot('empty');
  check('name rule loaded at start', await p.inputValue('#namerule') === '캡쳐_{time}');
  check('update button', await p.locator('#update').innerText() === '새 버전 0.3.0 설치');
  check('empty: no toolbar', await p.evaluate(() => getComputedStyle(document.querySelector('#bar')).display === 'none'));
  await capture('region');
  await drag([40, 60], [700, 450]);
  await p.waitForSelector('#canvas:not([hidden])'); await p.waitForTimeout(150);
  let s = await state(); check('region crop', s.size[0] === 960, JSON.stringify(s.size));
  await capture('full'); await p.waitForTimeout(200);
  s = await state(); check('full', s.size[0] === 1600, JSON.stringify(s.size));
  const copies = () => p.evaluate(() => calls.filter(x => x[0] === 'copy_image').length);
  check('auto copy on by default (region + full)', await copies() === 2, String(await copies()));
  await p.click('[data-act=settings]'); await p.click('[data-autocopy="0"]'); await shot('settings-autocopy'); await p.keyboard.press('Escape');
  await capture('full'); await p.waitForTimeout(200);
  check('auto copy off', await copies() === 2, String(await copies()));
  await p.click('[data-act=settings]'); await p.click('[data-autocopy="1"]'); await p.keyboard.press('Escape');
  await capture('full'); await p.waitForTimeout(200);
  check('auto copy back on', await copies() === 3, String(await copies()));
  await p.evaluate(() => { calls.length = 0; });
  const box = await p.locator('#canvas').boundingBox();
  const at = (fx, fy) => [box.x + box.width * fx, box.y + box.height * fy];
  const key = k => p.keyboard.press(k);
  await key('a'); await drag(at(.8, .2), at(.55, .3));
  await key('r'); await drag(at(.05, .08), at(.6, .2));
  await key('o'); await drag(at(.6, .6), at(.8, .8));
  await key('h'); await drag(at(.08, .26), at(.4, .26));
  await key('m'); await drag(at(.08, .42), at(.62, .52));
  await key('b'); await drag(at(.08, .7), at(.45, .8));
  await key('n'); await p.mouse.click(...at(.7, .45)); await p.mouse.click(...at(.8, .45));
  await key('t'); await p.mouse.click(...at(.55, .9)); await p.keyboard.type('확인 필요'); await key('Enter');
  s = await state(); check('9 shapes', s.n === 9, s.types.join());
  await shot('editor-light');
  await key('Control+z'); check('undo', (await state()).n === 8);
  await key('Control+y'); check('redo', (await state()).n === 9);
  await key('v'); await p.mouse.click(...at(.7, .7)); await key('Delete');
  s = await state(); check('delete selected', s.n === 8 && !s.types.includes('ellipse'), s.types.join());
  await p.click('[data-popup=cropmenu]'); await p.click('[data-cropmode=area]'); await drag(at(0, 0), at(.5, 1));
  s = await state(); check('crop', Math.abs(s.size[0] - 800) <= 3, JSON.stringify(s.size));
  await key('Control+z'); check('undo crop', (await state()).size[0] === 1600);
  await key('Control+c'); await key('Control+s'); await key('Control+Shift+S'); await p.waitForFunction(() => calls.filter(x => /copy_image|save_image/.test(x[0])).length >= 3).catch(() => {});
  const c = await p.evaluate(() => calls.filter(x => /copy_image|save_image/.test(x[0])));
  check('copy/save calls', c.length === 3 && c.every(x => x[1] > 1000), JSON.stringify(c));
  const before = (await state()).n;
  await p.click('[data-popup=redactmenu]'); await shot('redactmenu'); await p.click('#redactmenu [data-panel=redact]'); await p.waitForSelector('.redact-item'); await p.waitForTimeout(100); await shot('redact');
  await p.locator('.redact-item input').nth(1).uncheck(); await p.click('#side .btn.primary');
  s = await state(); check('redact selected only', s.n === before + 1 && s.types.at(-1) === 'solid', s.types.join());
  await p.click('[data-panel=ocr]'); await p.waitForSelector('.copytext'); await shot('ocr');
  await p.locator('#side .btn').first().click(); check('copy text', await p.evaluate(() => calls.some(x => x[0] === 'copy_text' && x[1].text.includes('홍길동\n전화'))));
  await shot('style');
  await p.click('[data-popup=moremenu]'); await shot('more'); await key('Escape');
  await p.click('[data-popup=redactmenu]'); await p.click('#redactmenu [data-tool=mosaic]'); check('grouped tool', await p.evaluate(() => tool === 'mosaic' && document.querySelector('[data-popup=redactmenu]').classList.contains('on')));
  await p.click('[data-popup=shapemenu]'); await shot('shapemenu'); await p.click('#shapemenu [data-tool=ellipse]'); check('shape group', await p.evaluate(() => tool === 'ellipse'));
  await p.click('[data-popup=capmenu]'); await p.click('#delay'); await shot('capmenu'); await p.click('#capmenu [data-cap=window]');
  check('window capture with delay', await p.evaluate(() => calls.some(x => x[0] === 'start_capture' && x[1].mode === 'window' && x[1].delay === 3)));
  await p.click('[data-act=settings]'); await p.click('[data-theme-set=dark]'); await p.click('[data-lang=en]'); await shot('settings');
  await key('Escape'); await shot('editor-dark-en');
  await p.click('[data-act=help]'); await shot('help'); await key('Escape');
  await p.setViewportSize({ width: 760, height: 480 }); await p.waitForTimeout(150); await shot('small');
  const dim = await p.evaluate(() => [document.querySelector('#bar').offsetHeight, document.querySelector('#top').scrollWidth, document.querySelector('#bar').scrollWidth, document.querySelector('#optrow').scrollWidth]);
  check('small window: nothing clipped', dim[0] < 56 && dim.slice(1).every(w => w <= 760), dim.join());
  await capture('region'); await key('r'); await p.waitForTimeout(250); check('R last region', (await state()).size[0] === 960);
  await capture('window'); await p.mouse.move(250, 120); await shot('window-pick'); await p.mouse.down(); await p.mouse.up(); await p.waitForTimeout(250);
  s = await state(); check('window pick', s.size[0] === 800 && s.size[1] === 500, JSON.stringify(s.size));
  // 편집 도구를 하나씩 끌어 그려 보고, 그림이 실제로 바뀌는지 본다
  await capture('full'); await p.waitForTimeout(200);
  const px = () => p.evaluate(() => { paint(); const c = document.createElement('canvas'); Draw.render(c, base, shapes); return c.toDataURL(); });
  const bb = await p.locator('#canvas').boundingBox();
  const changed = [];
  for (const [k, name] of [['u', 'blur'], ['e', 'erase'], ['s', 'spotlight'], ['i', 'invert'], ['g', 'magnify'], ['d', 'ruler']]) {
    const before = await px();
    await key(k); await drag([bb.x + 40, bb.y + 40], [bb.x + 260, bb.y + 200]);
    if (await px() === before || (await state()).types.at(-1) !== name) changed.push(name);
    if (name === 'magnify') await shot('tools');
    await key('Control+z');
  }
  check('edit tools change the image', !changed.length, changed.join());
  await key('k'); await p.mouse.click(bb.x + 5, bb.y + 5); await p.waitForTimeout(100);
  check('color picker', await p.evaluate(() => color === '#ffffff' && calls.some(x => x[0] === 'copy_text' && x[1].text === '#ffffff')));
  await key('j'); await p.mouse.click(bb.x + 100, bb.y + 100); check('sticker', (await state()).types.at(-1) === 'sticker');
  await p.click('[data-popup=moremenu]'); await p.click('#moremenu [data-act=imagetools]'); await shot('imagetools');
  await p.locator('#bglist .swatch').nth(3).click(); s = await state(); check('background', s.size[0] === 1728 && s.n === 0, JSON.stringify(s));
  await shot('background');
  await key('a'); const bx = await p.locator('#canvas').boundingBox();
  await drag([bx.x + 40, bx.y + 40], [bx.x + 200, bx.y + 120]);
  await p.click('[data-act=history]'); await p.waitForSelector('.tile img[src]'); await shot('history');
  const items = () => p.locator('.tile').count();
  const total = await items(); check('history keeps captures', total >= 3, String(total));
  await p.locator('.tile').first().click(); await p.waitForTimeout(300);
  s = await state(); check('reopen keeps annotation', s.n === 1 && s.types[0] === 'arrow' && s.size[0] === 1728, JSON.stringify(s));
  await p.click('[data-act=history]'); await p.waitForSelector('.tile');
  await p.locator('.tile-check input').nth(0).click(); await p.locator('.tile').nth(2).click({ modifiers: ['Shift'] });
  check('shift range', (await p.locator('.tile.on').count()) === 3);
  await key('Delete'); await p.waitForTimeout(100); check('delete', (await items()) === total - 3);
  await key('Control+z'); await p.waitForTimeout(200); check('restore', (await items()) === total);
  await key('Escape'); await p.click('[data-panel=ocr]'); await key('Escape');
  await p.click('#bar [data-act=pin]'); await p.waitForTimeout(100);
  check('pin', await p.evaluate(() => calls.some(x => x[0] === 'pin_open' && x[1] > 1000)));
  await p.click('[data-popup=pdfmenu]'); await shot('pdfmenu'); await p.click('[data-act=pdfadd]'); await p.waitForTimeout(150);
  check('send to pdf', await p.evaluate(() => calls.some(x => x[0] === 'send_pdf' && x[1] > 1000)));
  await p.click('[data-act=settings]'); await shot('settings2'); await p.click('[data-act=pickhist]'); await p.click('[data-act=opensave]'); await p.waitForTimeout(100);
  check('folder change/open', await p.evaluate(() => calls.some(x => x[0] === 'folder_pick' && x[1].kind === 'history') && calls.some(x => x[0] === 'folder_open' && x[1].kind === 'save')));
  await key('Escape');
  // 글 상자: 쓰고, 옮기고, 다시 고친다
  await capture('full'); await p.waitForTimeout(250);
  const tb = await p.locator('#canvas').boundingBox();
  await key('t'); await p.mouse.click(tb.x + 300, tb.y + 200); await p.keyboard.type('첫 줄'); await key('Shift+Enter'); await p.keyboard.type('둘째 줄'); await key('Enter');
  let txt = () => p.evaluate(() => shapes.find(s => s.type === 'text'));
  const t0 = await txt(); check('text box, two lines, selected', t0.text === '첫 줄\n둘째 줄' && await p.evaluate(() => selected >= 0 && tool === 'select'));
  await drag([tb.x + 320, tb.y + 210], [tb.x + 420, tb.y + 260]); const t1 = await txt(); check('text box moves', t1.x1 > t0.x1 + 50 && t1.y1 > t0.y1 + 20);
  await p.mouse.dblclick(tb.x + 420, tb.y + 260); await p.waitForSelector('#textinput:not([hidden])'); await p.locator('#textinput').fill('고친 글'); await key('Enter');
  check('text box edits in place', (await txt()).text === '고친 글' && (await state()).n === 1);
  // 형광펜: 글자 위에 칠해도 검은 글자는 검게 남는다
  const hl = await p.evaluate(() => { const b = document.createElement('canvas'); b.width = b.height = 40; const x = b.getContext('2d'); x.fillStyle = '#fff'; x.fillRect(0, 0, 40, 40); x.fillStyle = '#000'; x.fillRect(18, 18, 4, 4);
    const out = document.createElement('canvas'); Draw.render(out, b, [{ type: 'highlight', points: [[5, 20], [35, 20]], color: '#ffcc00', width: 4 }]); const g = out.getContext('2d'); return [[...g.getImageData(20, 20, 1, 1).data], [...g.getImageData(10, 20, 1, 1).data], [...g.getImageData(2, 20, 1, 1).data]]; });
  check('highlighter keeps text dark with flat ends', hl[0][0] < 30 && hl[1][2] < 60 && hl[2][2] === 255, JSON.stringify(hl));
  // 사용자 색
  await p.evaluate(() => { const i = document.querySelector('#addcolor'); i.value = '#8844cc'; i.dispatchEvent(new Event('change')); });
  check('custom color added', await p.evaluate(() => color === '#8844cc' && !!document.querySelector('[data-color="#8844cc"]'))); await shot('colors');
  await p.click('[data-popup=savedmenu]'); await p.locator('.custom').hover(); await p.click('.delcolor'); check('custom color removed', await p.evaluate(() => !document.querySelector('[data-color="#8844cc"]')));
  await key('Escape');
  // 단축키 바꾸기
  await p.click('[data-act=help]'); await p.click('[data-key="tool.arrow"]'); await key('Q'); await p.click('[data-key="global.region"]'); await key('Control+Alt+A'); await p.waitForTimeout(100); await shot('keys');
  await key('Escape'); await key('v'); await key('q');
  check('tool shortcut changed', await p.evaluate(() => tool === 'arrow'));
  check('global shortcut changed', await p.evaluate(() => calls.some(x => x[0] === 'set_hotkey' && x[1].action === 'region' && x[1].combo === 'Ctrl+Alt+A')));
  await p.click('[data-act=help]'); await p.click('[data-act=resetkeys]'); await p.waitForTimeout(100); await key('Escape'); await key('v'); await key('a');
  check('shortcuts reset', await p.evaluate(() => tool === 'arrow' && keymap['tool.arrow'] === 'A'));

  // 테두리 조절 자르기
  await capture('full'); await p.waitForTimeout(250);
  await p.click('[data-popup=cropmenu]'); await shot('cropmenu'); await p.click('[data-cropmode=edges]');
  let cb = await p.locator('#canvas').boundingBox();
  await drag([cb.x + 2, cb.y + cb.height / 2], [cb.x + cb.width * .25, cb.y + cb.height / 2]);
  await drag([cb.x + cb.width - 2, cb.y + cb.height - 2], [cb.x + cb.width * .75, cb.y + cb.height * .5]);
  await shot('cropedges');
  check('crop waits for apply', (await state()).size[0] === 1600);
  await key('Enter'); s = await state(); check('crop from edges', Math.abs(s.size[0] - 800) <= 16 && Math.abs(s.size[1] - 450) <= 10, JSON.stringify(s.size));
  await key('Control+z'); check('undo edge crop', (await state()).size[0] === 1600);
  await p.click('[data-popup=cropmenu]'); await p.click('[data-cropmode=edges]'); await key('Escape'); check('crop cancel', await p.evaluate(() => !cropBox && tool === 'select'));
  // 글자 크기와 모양
  await key('t'); cb = await p.locator('#canvas').boundingBox(); await p.mouse.click(cb.x + 200, cb.y + 150); await p.keyboard.type('크기 시험');
  await p.click('[data-popup=sizemenu]'); await p.click('#sizelist button:has-text("48")');
  await p.click('[data-flag=italic]'); await p.click('[data-flag=underline]'); await p.keyboard.type('!'); await key('Enter');
  let tx = await p.evaluate(() => shapes.at(-1)); check('text size and style', tx.text.includes('!') && tx.size === 48 && tx.italic && tx.underline && tx.bold, JSON.stringify(tx));
  await p.fill('#fontsize', '10'); await p.locator('#fontsize').press('Enter'); await p.click('[data-flag=bold]'); await p.click('[data-flag=strike]');
  tx = await p.evaluate(() => shapes.at(-1)); check('restyle selected text', tx.size === 10 && !tx.bold && tx.strike, JSON.stringify(tx));
  await p.fill('#fontsize', '64'); await p.locator('#fontsize').press('Enter'); await shot('textstyle');
  const fit = await p.evaluate(() => [document.querySelector('#optrow').scrollWidth, innerWidth]); check('text options fit', fit[0] <= fit[1], fit.join());

  // 글 상자 삭제: 쓰자마자, 빈 곳을 누른 뒤 다시 골라서, 두 번 눌러 고친 뒤
  await capture('full'); await p.waitForTimeout(250);
  cb = await p.locator('#canvas').boundingBox();
  const texts = () => p.evaluate(() => shapes.filter(s => s.type === 'text').length);
  const write = async () => { await key('t'); await p.mouse.click(cb.x + 150, cb.y + 120); await p.keyboard.type('지울 글'); await key('Enter'); };
  await write(); await key('Delete'); check('delete text right after typing', await texts() === 0);
  await write(); await p.mouse.click(cb.x + 500, cb.y + 300); await p.mouse.click(cb.x + 160, cb.y + 130); await key('Delete'); check('delete text after reselect', await texts() === 0);
  await key('t'); await p.mouse.click(cb.x + 150, cb.y + 120); await p.keyboard.type('지울 글'); await p.mouse.click(cb.x + 500, cb.y + 300); await key('v'); await p.mouse.click(cb.x + 160, cb.y + 130); await key('Delete'); check('delete text committed by click', await texts() === 0);
  await write(); await p.mouse.dblclick(cb.x + 160, cb.y + 130); await key('Enter'); await key('Delete'); check('delete text after edit', await texts() === 0);
  await write(); await p.click('[data-flag=italic]'); await key('Delete'); check('delete text after restyle', await texts() === 0);
  await key('t'); await p.mouse.click(cb.x + 150, cb.y + 120); await p.keyboard.type('지울 글'); await p.click('#deltext'); check('delete button while typing', await texts() === 0 && await p.evaluate(() => textinput.hidden));
  await write(); await shot('deltext'); await p.click('#deltext'); check('delete button on selected', await texts() === 0);
  await key('Control+z'); check('undo text delete', await texts() === 1); await key('Control+y');
  const y0 = (await p.locator('#canvas').boundingBox()).y; await write(); const y1 = (await p.locator('#canvas').boundingBox()).y; check('canvas does not jump', y0 === y1, `${y0} ${y1}`); await key('Delete');

  // 자유 캔버스: 그림을 더하고, 옮기고, 크기를 바꾼다. 가림은 그림을 따라간다
  await capture('full'); await p.waitForTimeout(250);
  const imgs = () => p.evaluate(() => shapes.filter(s => s.type === 'image').map(s => [Math.round(s.x1), Math.round(s.y1), Math.round(s.x2 - s.x1), Math.round(s.y2 - s.y1)]));
  await p.click('[data-popup=addmenu]'); await p.click('[data-act=addhistory]'); await p.waitForSelector('.pick img[src]'); await p.locator('.pick').first().click(); await p.waitForFunction(() => shapes.some(s => s.type === 'image'));
  s = await state(); check('add from history grows canvas', s.types.includes('image') && (s.size[0] > 1600 || s.size[1] > 900), JSON.stringify(s.size));
  const toScreen = async (x, y) => { const r = await p.locator('#canvas').boundingBox(); const w = await p.evaluate(() => canvas.width); return [r.x + x * r.width / w, r.y + y * r.width / w]; };
  let [ix, iy, iw, ih] = (await imgs())[0];
  await key('b'); await drag(await toScreen(ix + iw * .2, iy + ih * .2), await toScreen(ix + iw * .5, iy + ih * .4));
  const mask = () => p.evaluate(() => { const m = shapes.find(s => s.type === 'solid'); return [Math.round(Math.min(m.x1, m.x2)), Math.round(Math.min(m.y1, m.y2))]; });
  const m0 = await mask();
  await key('v'); await drag(await toScreen(ix + iw * .8, iy + ih * .8), await toScreen(ix + iw * .8 - 300, iy + ih * .8 + 200));
  const [jx, jy] = (await imgs())[0]; const m1 = await mask();
  check('image moves freely, mask follows', (await state()).size[0] > 1600 && Math.abs(jy - iy) > 100 && Math.abs((m1[0] - jx) - (m0[0] - ix)) < 6 && Math.abs((m1[1] - jy) - (m0[1] - iy)) < 6, JSON.stringify([ix, iy, jx, jy, m0, m1]));
  [ix, iy, iw, ih] = (await imgs())[0];
  await drag(await toScreen(ix + iw, iy + ih), await toScreen(ix + iw * .5, iy + ih * .5));
  const small = (await imgs())[0]; check('resize keeps ratio', Math.abs(small[2] - iw * .5) < 30 && Math.abs(small[3] / small[2] - ih / iw) < .02, JSON.stringify(small));
  await shot('canvas');
  await p.click('[data-act=back]'); await p.click('[data-act=front]');
  await key('Delete'); check('delete image', (await imgs()).length === 0);
  await key('Control+z'); check('undo delete image', (await imgs()).length === 1);
  await p.evaluate(async () => { const c = document.createElement('canvas'); c.width = 200; c.height = 100; const x = c.getContext('2d'); x.fillStyle = '#f00'; x.fillRect(0, 0, 200, 100);
    const file = new File([await new Promise(r => c.toBlob(r))], 'a.png', { type: 'image/png' }); const dt = new DataTransfer(); dt.items.add(file); document.dispatchEvent(new ClipboardEvent('paste', { clipboardData: dt, bubbles: true })); });
  await p.waitForFunction(() => shapes.filter(s => s.type === 'image').length === 2); check('paste image', true);
  const png = Buffer.from((await p.evaluate(() => { const c = document.createElement('canvas'); c.width = 120; c.height = 80; return c.toDataURL(); })).split(',')[1], 'base64');
  await p.setInputFiles('#addfile', { name: 'b.png', mimeType: 'image/png', buffer: png });
  await p.waitForFunction(() => shapes.filter(s => s.type === 'image').length === 3); check('add from file', true);
  await p.click('[data-act=history]'); await p.waitForSelector('.tile img[src]'); await p.locator('.tile').first().click(); await p.waitForTimeout(400);
  check('reopen canvas with images', (await imgs()).length === 3);
  await p.click('[data-popup=addmenu]'); await p.click('#addmenu [data-act=blank]'); await p.waitForTimeout(200); s = await state(); check('blank canvas', s.size[0] === 1600 && s.n === 0);

  await capture('scroll'); await shot('scrollpick'); await drag([100, 100], [600, 500]); await p.waitForTimeout(200);
  check('scroll capture call', await p.evaluate(() => calls.some(x => x[0] === 'scroll_capture' && x[1].w > 100 && x[1].h > 100)));
  await p.click('[data-act=settings]'); await p.fill('#namerule', '{date}_{time}'); await p.locator('#namerule').blur(); await key('Escape'); await p.waitForTimeout(100);
  check('name rule', await p.evaluate(() => calls.some(x => x[0] === 'set_name_rule' && x[1].rule === '{date}_{time}')));
  await capture('region'); await key('Escape'); await p.waitForTimeout(100);
  check('esc cancels', await p.evaluate(() => overlay.hidden && calls.some(x => x[0] === 'leave_overlay' && x[1].hide)));
  // 전부 지우기는 빨간 확인창을 거치고, 알림은 대화상자 위에 보인다. 테마 버튼은 설정과 따로 있다
  await p.setViewportSize({ width: 1100, height: 740 });
  const theme = () => p.evaluate(() => document.documentElement.dataset.theme);
  const stored = () => p.evaluate(async () => (await __TAURI__.core.invoke('history_list')).length);
  const toastOnTop = () => p.evaluate(() => { const e = document.querySelector('#toast'); const r = e.getBoundingClientRect(); return e.matches(':popover-open') && r.width > 0; });
  for (const want of ['light', 'dark']) {
    if (await theme() !== want) await p.click('#themebtn');
    check(`theme button ${want}`, await theme() === want);
    await shot(`top-${want}`);
    await p.click('[data-act=settings]'); await p.click('[data-act=histclear]'); await p.waitForSelector('#clearask[open]'); await shot(`clearask-${want}`);
    const n = await stored(); await p.click('#clearask form .btn:not(.danger)'); check(`cancel keeps captures ${want}`, await stored() === n && n > 0, String(n));
    await key('Escape');
  }
  await p.click('[data-act=settings]'); await p.click('[data-act=histclear]'); await p.click('[data-act=histclearok]'); await p.waitForSelector('#toast:popover-open'); await shot('cleared-toast');
  check('clear all after confirm', await p.evaluate(() => calls.some(x => x[0] === 'history_prune' && x[1].days === 0)));
  check('toast above dialog', await toastOnTop() && await p.locator('dialog#settings[open]').count() === 1);
  await key('Escape');
  // 업데이트: 설정 창 안에서 확인 → 설치 → 진행률
  await p.click('[data-act=settings]');
  const btn = p.locator('#checkbtn'), label = () => btn.innerText();
  check('settings shows install button', /0\.3\.0/.test(await label()) && await btn.evaluate(b => b.classList.contains('primary')));
  await btn.click(); await p.evaluate(() => emit('update-progress', 45));
  check('progress shown', /45%/.test(await label()) && await btn.isDisabled(), await label()); await shot('update-progress');
  await p.evaluate(() => updFail('network down')); await p.waitForTimeout(100);
  check('install failure shown', !(await btn.isDisabled()) && /network down/.test(await p.locator('#updatestate').innerText()));
  await p.evaluate(() => { newVersion = null; window.upd = null; window.updWait = new Promise(r => window.updGo = r); renderUpdate(); });
  await btn.click(); check('checking state', await btn.isDisabled()); await shot('update-checking');
  await p.evaluate(() => updGo()); await p.waitForTimeout(100);
  check('latest state', !(await btn.isDisabled()) && (await p.locator('#updatestate').innerText()).length > 0);
  await key('Escape');
  check('no page errors', !errors.length, JSON.stringify(errors));
  console.log(failed ? `${failed} FAILED` : 'ALL PASS');
  await b.close(); srv.close();
})().catch(e => { console.error(e.message.slice(0, 600)); process.exit(1); });
