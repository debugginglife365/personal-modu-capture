// 단축키: 모두 바꿀 수 있다. 앱 안 단축키는 여기, 전역 단축키(global.*)는 Rust가 등록한다.
'use strict';
const KEY_DEFAULTS = {
  newcap: 'Ctrl+N', copy: 'Ctrl+C', save: 'Ctrl+S', saveas: 'Ctrl+Shift+S', undo: 'Ctrl+Z', redo: 'Ctrl+Y', remove: 'Delete',
  history: 'Ctrl+H', pin: 'Ctrl+P', redact: 'Ctrl+R', ocr: 'Ctrl+T',
  'tool.select': 'V', 'tool.arrow': 'A', 'tool.rect': 'R', 'tool.ellipse': 'O', 'tool.line': 'L', 'tool.pen': 'P', 'tool.highlight': 'H', 'tool.text': 'T', 'tool.number': 'N',
  'tool.mosaic': 'M', 'tool.solid': 'B', 'tool.crop': 'C', 'tool.blur': 'U', 'tool.erase': 'E', 'tool.spotlight': 'S', 'tool.invert': 'I', 'tool.magnify': 'G', 'tool.ruler': 'D', 'tool.picker': 'K', 'tool.sticker': 'J',
};
const GLOBALS = ['region', 'window', 'full', 'scroll'];
let keymap = { ...KEY_DEFAULTS, ...JSON.parse(localStorage.getItem('keys') || '{}') };
let globals = { region: 'Ctrl+Shift+X' }, recording = null;

// 한글 입력 상태에서도 같게, 글자 키는 물리 위치(code)로 읽는다
function combo(e) {
  if (['Control', 'Shift', 'Alt', 'Meta'].includes(e.key)) return '';
  const code = e.code || e.key;
  const key = code.replace(/^(Key|Digit)/, '');
  return [(e.ctrlKey || e.metaKey) && 'Ctrl', e.altKey && 'Alt', e.shiftKey && 'Shift', key].filter(Boolean).join('+');
}
const actionOf = c => Object.keys(keymap).find(a => keymap[a] === c);
const keyLabel = a => keymap[a] || '';

const keyName = id => id.startsWith('global.') ? `${t(id.slice(7))} (${t('anywhere')})` : id.startsWith('tool.') ? t(id.slice(5)) : t(id === 'remove' ? 'k_delete' : id);

function renderKeys() {
  const ids = [...GLOBALS.map(g => `global.${g}`), ...Object.keys(KEY_DEFAULTS)];
  $('#keylist').replaceChildren(...ids.map(id => {
    const tr = document.createElement('tr');
    tr.insertCell().textContent = keyName(id);
    const value = id.startsWith('global.') ? globals[id.slice(7)] : keymap[id];
    const b = el('button', { className: 'keybtn' + (recording === id ? ' on' : ''), textContent: recording === id ? t('presskey') : value || t('nokey') });
    b.dataset.key = id;
    tr.insertCell().append(b);
    return tr;
  }));
}

async function assign(id, c) {
  if (id.startsWith('global.')) {
    const name = id.slice(7);
    // 전역 단축키는 다른 프로그램을 방해하지 않게 조합 키나 기능 키만 받는다
    if (c && !/\+|^F\d+$|^PrintScreen$/.test(c)) throw new Error(t('needmod'));
    await invoke('set_hotkey', { action: name, combo: c });
    globals[name] = c;
    if (name === 'region') hotkey = [c, !!c];
    return;
  }
  const other = c && actionOf(c);
  if (other && other !== id) { keymap[other] = ''; toast(t('taken')(keyName(other))); }
  keymap[id] = c;
  localStorage.setItem('keys', JSON.stringify(keymap));
}

// 단축키 창에서 키를 기다리는 동안 받는다. Esc는 취소, Backspace는 지우기
function recordKey(e) {
  if (!recording) return false;
  e.preventDefault(); e.stopPropagation();
  const c = combo(e);
  if (!c) return true;
  const id = recording;
  recording = null;
  const done = () => { applyLang(); };
  if (c === 'Escape') done();
  else if (['Enter', 'Tab'].includes(c) || c === 'Shift+Slash') { toast(t('reserved')); done(); }
  else assign(id, c === 'Backspace' ? '' : c).catch(err => toast(t('failed')(err.message || err))).finally(done);
  return true;
}
addEventListener('keydown', recordKey, true);
// PrintScreen은 keydown이 오지 않는 OS가 있다
addEventListener('keyup', e => { if (recording && e.code === 'PrintScreen') recordKey(e); }, true);
addEventListener('click', e => {
  const b = e.target.closest('[data-key]');
  if (b) { recording = b.dataset.key; renderKeys(); }
});
async function resetKeys() {
  recording = null;
  keymap = { ...KEY_DEFAULTS };
  localStorage.removeItem('keys');
  for (const g of GLOBALS) await assign(`global.${g}`, g === 'region' ? 'Ctrl+Shift+X' : '').catch(err => toast(t('failed')(err)));
  applyLang();
}

// Mac에서는 저장은 Ctrl로 두고 화면에만 ⌘로 보여 준다
if (navigator.platform.startsWith('Mac')) {
  const mac = s => s.replace(/Ctrl\+/g, '⌘');
  const fix = n => {
    if (n.nodeType === 3) { if (n.data.includes('Ctrl+')) n.data = mac(n.data); return; }
    if (n.nodeType !== 1) return;
    if (n.dataset?.tip?.includes('Ctrl+')) n.dataset.tip = mac(n.dataset.tip);
    n.childNodes.forEach(fix);
  };
  new MutationObserver(list => list.forEach(m => {
    if (m.type === 'childList') m.addedNodes.forEach(fix); else fix(m.target);
  })).observe(document.body, { subtree: true, childList: true, characterData: true, attributes: true, attributeFilter: ['data-tip'] });
  fix(document.body);
}
