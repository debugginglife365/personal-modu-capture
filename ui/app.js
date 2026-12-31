'use strict';
const $ = s => document.querySelector(s);
const invoke = (...a) => window.__TAURI__.core.invoke(...a);
const canvas = $('#canvas'), overlay = $('#overlay'), textinput = $('#textinput');

const TEXT = {
  ko: { region: '영역 캡처', full: '전체 화면', size: '굵기', undo: '되돌리기', redo: '다시', saveas: '다른 이름', save: '저장', copy: '복사', theme: '밝기', help: '단축키', keys: '단축키', close: '닫기',
    brand: '편집기', autocopy: '캡처하면 바로 복사', on: '켜기', pdfto: '모두의 PDF로 보내기', pdfnew: '새 PDF로 만들기', pdfadd: '열린 PDF에 추가', pdfsent: '모두의 PDF로 보냈습니다', pdflaunched: '모두의 PDF를 열고 보냈습니다', nopdf: '모두의 PDF가 설치돼 있지 않습니다', oldpdf: '모두의 PDF를 0.2.14 이상으로 업데이트해 주세요', scrollsmall: '선택한 부분이 너무 납작합니다. 위아래로 더 길게 끌어 주세요', scrollsingle: '스크롤되지 않아 한 화면만 담았습니다. 스크롤되는 부분만 골라 다시 해 보세요', screensfull: '전체 캡처 (모니터 여러 대)', screenspick: '영역·창 선택 (모니터 여러 대)', onemon: '마우스 모니터', allmon: '모든 모니터', shape: '도형', savedcolors: '저장한 색', newcaphint: '지금 화면을 닫고 새로 캡처', addhint: '지금 캔버스에 더하기', addto: '추가', addregion: '영역 캡처해 더하기', addhistory: '히스토리에서', addfile: '파일에서', blank: '새 빈 캔버스', pastehint: 'Ctrl+V로 붙여넣기', front: '맨 앞으로', toback: '맨 뒤로', imagetip: '모서리로 크기 조절 · Shift 자유 비율', deltext: '글 상자 삭제', crop_edges: '테두리 조절', crop_area: '영역 끌기', applycrop: '자르기 적용', cancel: '취소', fontsize: '글자 크기', bold: '굵게 (Ctrl+B)', italic: '기울임 (Ctrl+I)', underline: '밑줄 (Ctrl+U)', strikeline: '취소선', croptip: '모서리나 변을 끌어 좁힌 뒤 Enter', anywhere: '어디서나', presskey: '키를 누르세요…', nokey: '없음', taken: n => `'${n}'에 있던 키를 옮겼습니다`, reserved: 'Enter, Tab, ?는 쓸 수 없습니다', needmod: '전역 단축키는 Ctrl·Alt·Shift 조합이나 F1~F12, PrintScreen만 됩니다', resetkeys: '기본값으로', keyhelp: '바꿀 키를 누른 뒤 새 키를 입력합니다. Backspace는 지우기, Esc는 취소입니다.', scroll: '스크롤 캡처', namerule: '파일 이름', scrollguide: '스크롤할 영역을 끌어서 선택하세요 · 고정 머리말은 빼고 고르면 좋습니다 · Esc 취소', blur: '블러', erase: '지우기', spotlight: '강조(주변 어둡게)', invert: '색 반전', magnify: '돋보기', ruler: '자', picker: '색 추출', sticker: '스티커', imagetools: '보정 · 배경 꾸미기', combine: '이미지 합치기', picked: h => `${h} 색을 골라 복사했습니다`, bright: '밝기', contrast: '대비', apply_: '적용', background: '배경 꾸미기', padding: '여백', below: '아래에 붙이기(끄면 오른쪽)', nocombine: '합칠 다른 캡처가 히스토리에 없습니다.', change: '변경', open: '열기', histfolder: '히스토리 폴더', moved: '폴더를 바꿨습니다', history: '히스토리', pin: '화면에 고정', back: '편집기로', all: '전체 선택', none_: '전체 해제', openfolder: '폴더 열기', delete: '삭제', histemptytitle: '아직 보관한 캡처가 없습니다', histsetting: '히스토리 보관(일)', off: '끄기', histclear: '보관한 캡처', clearall: '전부 지우기', nostored: '보관한 캡처가 없습니다', clearask: '진짜로 모두 지울까요?', clearwarn: n => `보관한 캡처 ${n.toLocaleString()}개를 지웁니다. 지운 캡처는 되살릴 수 없습니다.`, todark: '어두운 화면으로', tolight: '밝은 화면으로', cleared: '보관한 캡처를 모두 지웠습니다', deleted: n => `${n}개를 지웠습니다. Ctrl+Z로 되살립니다.`, histkeep: d => `캡처는 가리기 전 원본까지 이 PC에 ${d}일 동안 보관합니다.`, histdisabled: '히스토리를 꺼서 새 캡처는 보관하지 않습니다.', version: '버전', check: '업데이트 확인', latest: '최신 버전입니다.', update: v => `새 버전 ${v} 설치`, checking: '확인 중…', downloading: p => p == null ? '내려받는 중…' : `내려받는 중 ${p}%`, installing: '설치합니다. 끝나면 다시 켜집니다.', newcap: '새 캡처', window: '창', color: '색상', more: '더 보기', shape: '도형', redact: '자동 가림', ocr: '글자 인식 · QR', settings: '설정', language: '언어', system: '시스템', light: '라이트', dark: '다크', folder: '저장 위치', emptytitle: '무엇을 캡처할까요?',
    delay: n => n ? `지연: ${n}초` : '지연: 없음', reading: '읽는 중…', found: '찾은 항목', review: '기기 안에서 찾은 항목을 확인하세요', none: '찾은 개인정보가 없습니다.', unsure: '추정', style: '가림 방식', apply: '선택 항목 가리기', applied: n => `${n}곳을 가렸습니다`, caution: '자동 인식은 빠뜨릴 수 있습니다. 공유 전에 확인하세요.', result: '인식 결과', copytext: '텍스트 복사', notext: '읽은 글자가 없습니다.', qr: 'QR · 바코드', winguide: '창을 눌러 선택 · Tab 영역 · Enter 전체 · Esc 취소',
    select: '선택', arrow: '화살표', rect: '사각형', ellipse: '원', line: '선', pen: '펜', highlight: '형광펜', text: '글자', number: '번호', mosaic: '모자이크', solid: '검정 가림', crop: '자르기',
    hint: k => `${k}를 누르면 어디서나 영역을 캡처합니다.`, nohint: k => `${k}를 다른 프로그램이 쓰고 있어 단축키를 켜지 못했습니다.`,
    copied: '복사했습니다', saved: p => `저장했습니다: ${p}`, failed: e => `실패했습니다: ${e}`,
    guide: '끌어서 영역 선택 · Tab 창 · Enter 전체 · R 직전 영역 · Esc 취소', mosaicWarn: '모자이크는 복원될 수 있습니다. 중요한 정보는 검정 가림을 쓰세요.',
    k_capture: '영역 캡처(어디서나)', k_delete: '선택한 도형 삭제', k_tool: '도구 고르기', k_esc: '선택 해제 / 창 숨기기' },
  en: { region: 'Region', full: 'Full screen', size: 'Width', undo: 'Undo', redo: 'Redo', saveas: 'Save as', save: 'Save', copy: 'Copy', theme: 'Theme', help: 'Shortcuts', keys: 'Shortcuts', close: 'Close',
    brand: 'Editor', autocopy: 'Copy right after capture', on: 'On', pdfto: 'Send to ModuPDF', pdfnew: 'New PDF', pdfadd: 'Add to open PDF', pdfsent: 'Sent to ModuPDF', pdflaunched: 'Opened ModuPDF with the capture', nopdf: 'ModuPDF is not installed', oldpdf: 'Update ModuPDF to 0.2.14 or later', scrollsmall: 'The selection is too flat. Drag it taller', scrollsingle: 'The area did not scroll, so only one screen was captured. Select just the scrolling part', screensfull: 'Full capture (multiple monitors)', screenspick: 'Area and window picking (multiple monitors)', onemon: 'Mouse monitor', allmon: 'All monitors', shape: 'Shapes', savedcolors: 'Saved colors', newcaphint: 'Start over with a new capture', addhint: 'Add to the current canvas', addto: 'Add', addregion: 'Capture a region to add', addhistory: 'From history', addfile: 'From file', blank: 'New blank canvas', pastehint: 'Paste with Ctrl+V', front: 'Bring to front', toback: 'Send to back', imagetip: 'Corners resize · Shift: free', deltext: 'Delete text', crop_edges: 'Adjust edges', crop_area: 'Drag an area', applycrop: 'Apply crop', cancel: 'Cancel', fontsize: 'Font size', bold: 'Bold (Ctrl+B)', italic: 'Italic (Ctrl+I)', underline: 'Underline (Ctrl+U)', strikeline: 'Strikethrough', croptip: 'Drag corners or edges, then press Enter', anywhere: 'anywhere', presskey: 'Press keys…', nokey: 'None', taken: n => `Moved the key from '${n}'`, reserved: 'Enter, Tab and ? are reserved', needmod: 'Global shortcuts need Ctrl/Alt/Shift, F1–F12 or PrintScreen', resetkeys: 'Reset', keyhelp: 'Click a key, then press the new one. Backspace clears, Esc cancels.', scroll: 'Scrolling capture', namerule: 'File name', scrollguide: 'Drag over the area to scroll · Esc cancel', blur: 'Blur', erase: 'Erase', spotlight: 'Spotlight', invert: 'Invert', magnify: 'Magnifier', ruler: 'Ruler', picker: 'Color picker', sticker: 'Sticker', imagetools: 'Adjust · background', combine: 'Combine images', picked: h => `Picked and copied ${h}`, bright: 'Brightness', contrast: 'Contrast', apply_: 'Apply', background: 'Background', padding: 'Padding', below: 'Add below (off: to the right)', nocombine: 'No other capture in history to combine.', change: 'Change', open: 'Open', histfolder: 'History folder', moved: 'Folder changed', history: 'History', pin: 'Pin to screen', back: 'Editor', all: 'Select all', none_: 'Clear', openfolder: 'Open folder', delete: 'Delete', histemptytitle: 'No captures yet', histsetting: 'Keep history (days)', off: 'Off', histclear: 'Stored captures', clearall: 'Delete all', nostored: 'No stored captures', clearask: 'Delete everything?', clearwarn: n => `${n.toLocaleString()} stored captures will be deleted. This cannot be undone.`, todark: 'Switch to dark', tolight: 'Switch to light', cleared: 'All stored captures were deleted', deleted: n => `Deleted ${n}. Press Ctrl+Z to restore.`, histkeep: d => `Captures, including unredacted originals, stay on this PC for ${d} days.`, histdisabled: 'History is off. New captures are not stored.', version: 'Version', check: 'Check for updates', latest: 'You are up to date.', update: v => `Install ${v}`, checking: 'Checking…', downloading: p => p == null ? 'Downloading…' : `Downloading ${p}%`, installing: 'Installing. The app will restart.', newcap: 'New capture', window: 'Window', color: 'Color', more: 'More tools', shape: 'Shapes', redact: 'Auto redact', ocr: 'Text · QR', settings: 'Settings', language: 'Language', system: 'System', light: 'Light', dark: 'Dark', folder: 'Save location', emptytitle: 'What would you like to capture?',
    delay: n => n ? `Delay: ${n}s` : 'Delay: none', reading: 'Reading…', found: 'Detected items', review: 'Review items found on this device', none: 'No personal data found.', unsure: 'likely', style: 'Redaction style', apply: 'Redact selected', applied: n => `Redacted ${n} areas`, caution: 'Detection can miss items. Review before sharing.', result: 'Recognized text', copytext: 'Copy text', notext: 'No text found.', qr: 'QR · Barcode', winguide: 'Click a window · Tab region · Enter full · Esc cancel',
    select: 'Select', arrow: 'Arrow', rect: 'Rectangle', ellipse: 'Ellipse', line: 'Line', pen: 'Pen', highlight: 'Highlight', text: 'Text', number: 'Number', mosaic: 'Pixelate', solid: 'Black out', crop: 'Crop',
    hint: k => `Press ${k} anywhere to capture a region.`, nohint: k => `${k} is used by another program, so the shortcut is off.`,
    copied: 'Copied', saved: p => `Saved: ${p}`, failed: e => `Failed: ${e}`,
    guide: 'Drag to select · Tab window · Enter full · R last region · Esc cancel', mosaicWarn: 'Pixelation can be reversed. Use black out for sensitive data.',
    k_capture: 'Capture region (anywhere)', k_delete: 'Delete selected shape', k_tool: 'Pick a tool', k_esc: 'Deselect / hide window' },
};
// [이름, 단축키, 아이콘]
const TOOLS = [['select', 'V', 'select'], ['arrow', 'A', 'arrow'], ['rect', 'R', 'shape'], ['ellipse', 'O', 'shape'], ['line', 'L', 'line'], ['pen', 'P', 'pen'], ['highlight', 'H', 'highlight'], ['text', 'T', 'text'], ['number', 'N', 'number'], ['mosaic', 'M', 'mosaic'], ['solid', 'B', 'solid'], ['crop', 'C', 'crop'], ['blur', 'U', 'blur'], ['erase', 'E', 'erase'], ['spotlight', 'S', 'spotlight'], ['invert', 'I', 'invert'], ['magnify', 'G', 'magnify'], ['ruler', 'D', 'ruler'], ['picker', 'K', 'picker'], ['sticker', 'J', 'sticker']];
// 용도별 묶음. {id, tools}는 눌러서 펼치는 버튼이다.
const GROUPS = [['select', 'crop'], ['arrow', { id: 'shape', tools: ['rect', 'ellipse', 'line'] }, 'pen', 'highlight'], ['text', 'number', { id: 'sticker', tools: [] }],
  [{ id: 'redact', tools: ['solid', 'mosaic', 'blur', 'erase'] }], ['ocr', 'pin'], ['undo', 'redo']];
const MORE = ['spotlight', 'invert', 'magnify', 'ruler', 'picker'];
const svg = n => `<svg viewBox="0 0 24 24" aria-hidden="true">${icons[n]}</svg>`;
const COLORS = ['#ff3b30', '#ff9500', '#ffcc00', '#34c759', '#007aff', '#000000', '#ffffff'];

const store = { get: k => localStorage.getItem(k), set: (k, v) => localStorage.setItem(k, v) };
let lang = store.get('lang') || (navigator.language.startsWith('ko') ? 'ko' : 'en');
let tool = 'arrow', color = COLORS[0], width = +(store.get('width') || 4);
let base = null, shapes = [], selected = -1, undoStack = [], redoStack = [], drag = null, hotkey = ['Ctrl+Shift+X', true];
let shotCanvas = null, sel = null, shotWins = [], mode = 'region', hover = null;
let newVersion = null;
let delay = +(store.get('delay') || 0), analysis = null, panel = null, unchecked = new Set(), style = 'solid', folders = { save: '', history: '' };
const t = k => TEXT[lang][k];

const toolName = id => t(id === 'rect' ? 'rect' : id);
function applyLang() {
  document.documentElement.lang = lang;
  themeButton();
  document.querySelectorAll('[data-i]').forEach(e => e.textContent = t(e.dataset.i));
  document.querySelectorAll('[data-tipkey]').forEach(e => { e.dataset.tip = t(e.dataset.tipkey); e.setAttribute('aria-label', e.dataset.tip); });
  document.querySelectorAll('#bar .toolgroup > [data-tool], #bar .toolgroup > .popup-wrap > [data-tool]').forEach(e => { e.dataset.tip = `${toolName(e.dataset.tool)} ${keyLabel('tool.' + e.dataset.tool)}`.trim(); e.setAttribute('aria-label', e.dataset.tip); });
  document.querySelectorAll('#bar .popup.menu [data-tool] span').forEach(e => e.textContent = `${toolName(e.parentElement.dataset.tool)}`);
  document.querySelectorAll('#redactmenu [data-act=redact] span').forEach(e => e.textContent = t('redact'));
  document.querySelectorAll('[data-lang]').forEach(e => e.classList.toggle('on', e.dataset.lang === lang));
  $('#hint').textContent = (hotkey[1] ? t('hint') : t('nohint'))(hotkey[0]);
  $('#delay').textContent = t('delay')(delay);
  $('#delaynote').textContent = t('delay')(delay);
  $('#hotkeytext').textContent = hotkey[0];
  $('#foldertext').textContent = folders.save;
  $('#histfoldertext').textContent = folders.history;
  renderUpdate();
  document.querySelectorAll('#moremenu [data-act] span').forEach(e => e.textContent = t(e.parentElement.dataset.act));
  document.querySelectorAll('[data-tipkey]').forEach(e => { const k = keyLabel(e.dataset.tipkey); if (k && e.closest('#bar')) e.dataset.tip = `${t(e.dataset.tipkey)} ${k}`; });
  renderKeys();
  document.querySelectorAll('[data-autocopy]').forEach(e => e.classList.toggle('on', (e.dataset.autocopy === '1') === autoCopy()));
  document.querySelectorAll('[data-days]').forEach(e => e.classList.toggle('on', +e.dataset.days === +(store.get('histDays') ?? 7)));
  renderSide();
}

let toastTimer;
function toast(msg) {
  const e = $('#toast');
  e.textContent = msg;
  // 다시 열어야 나중에 열린 대화상자보다도 위로 올라온다
  e.hidePopover(); e.showPopover();
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => e.hidePopover(), 4000);
}

function setTool(name) {
  commitText();
  tool = name; selected = -1;
  startCrop();
  document.querySelectorAll('[data-tool]').forEach(e => e.classList.toggle('on', e.dataset.tool === name));
  markGroups();
  if (name === 'mosaic' || name === 'blur') toast(t('mosaicWarn'));
  paint();
}

function paint() {
  if (!base) return;
  const list = editing >= 0 ? shapes.filter((_, i) => i !== editing) : shapes;
  Draw.render(canvas, base, drag && drag.shape ? [...list, drag.shape] : list);
  $('#dims').textContent = `${base.width.toLocaleString()} × ${base.height.toLocaleString()}`;
  const ctx = canvas.getContext('2d');
  const scale = canvas.width / (canvas.getBoundingClientRect().width || canvas.width);
  ctx.save(); ctx.strokeStyle = '#007aff'; ctx.lineWidth = scale; ctx.setLineDash([6 * scale, 4 * scale]);
  if (selected >= 0 && shapes[selected]) {
    const b = Draw.bounds(shapes[selected]);
    ctx.strokeRect(b.x - 4 * scale, b.y - 4 * scale, b.w + 8 * scale, b.h + 8 * scale);
  }
  if (drag && drag.crop) { const b = Draw.box(drag.crop); ctx.strokeRect(b.x, b.y, b.w, b.h); }
  ctx.restore();
  paintHandles(ctx, scale);
  syncImageBar();
  if (cropBox) paintCrop(ctx, scale);
  if (typeof syncTextBar === 'function') syncTextBar();
}

// 되돌리기는 (바탕 그림, 도형 목록) 한 벌을 통째로 기억한다. 자르기도 같은 방식으로 되돌린다.
function change(next, nextBase = base) {
  undoStack.push({ base, shapes });
  if (undoStack.length > 100) undoStack.shift();
  redoStack = []; shapes = next; if (nextBase !== base) { base = nextBase; dropAnalysis(); startCrop(); } paint(); queueHistory();
}
function step(from, to) {
  if (!from.length) return;
  to.push({ base, shapes });
  const before = base;
  ({ base, shapes } = from.pop());
  if (before !== base) { dropAnalysis(); startCrop(); }
  selected = -1; paint(); queueHistory();
}

function point(e, el = canvas) {
  const r = el.getBoundingClientRect();
  return [(e.clientX - r.left) * el.width / r.width, (e.clientY - r.top) * el.height / r.height];
}

let editing = -1;  // 고치고 있는 글 상자의 번호

function measureText(text, shape) {
  const ctx = canvas.getContext('2d');
  ctx.save(); ctx.font = Draw.font(shape);
  const lines = text.split('\n');
  const w = Math.max(...lines.map(l => ctx.measureText(l).width));
  ctx.restore();
  return { w, h: lines.length * Draw.textStyle(shape).size * 1.3 };
}

function openText(shape, index) {
  const c = canvas.getBoundingClientRect(), r = $('#stage').getBoundingClientRect(), k = c.width / canvas.width;
  textinput.dataset.shape = JSON.stringify(shape);
  editing = index;
  textinput.value = shape.text || '';
  textinput.hidden = false;
  textinput.style.left = `${Math.max(0, Math.min(c.left - r.left + shape.x1 * k - 9, r.width - 240))}px`;
  textinput.style.top = `${Math.max(0, c.top - r.top + shape.y1 * k - 5)}px`;
  styleInput(shape);
  textinput.rows = Math.max(1, textinput.value.split('\n').length);
  textinput.focus();
  textinput.select();
  paint();
  syncTextBar();
}

function cancelText() { textinput.hidden = true; editing = -1; paint(); }

function commitText() {
  if (textinput.hidden) return;
  const value = textinput.value.replace(/\s+$/, '');
  textinput.hidden = true;
  const i = editing; editing = -1;
  const s = JSON.parse(textinput.dataset.shape);
  if (!value.trim()) { if (i >= 0) change(shapes.filter((_, n) => n !== i)); return; }
  const next = { ...s, text: value, ...measureText(value, s) };
  if (i >= 0 && JSON.stringify(shapes[i]) === JSON.stringify({ ...next, w: shapes[i].w, h: shapes[i].h })) { paint(); return; }
  change(i >= 0 ? shapes.map((x, n) => n === i ? next : x) : [...shapes, next]);
  // 바로 옮길 수 있게 선택해 둔다
  setTool('select');
  selected = i >= 0 ? i : shapes.length - 1;
  paint();
}

// 글 상자를 두 번 누르면 다시 고친다
canvas.addEventListener('dblclick', e => {
  const [x, y] = point(e), i = Draw.hit(shapes, x, y, 8);
  if (i >= 0 && shapes[i].type === 'text') { drag = null; openText(shapes[i], i); }
});

canvas.addEventListener('pointerdown', e => {
  if (e.button !== 0) return;
  const [x, y] = point(e);
  if (!textinput.hidden) { commitText(); return; }
  if (tool === 'text') {
    e.preventDefault();
    const i = Draw.hit(shapes, x, y, 8);
    // 이미 있는 글을 누르면 옮길 수 있게 잡고, 빈 곳이면 새로 쓴다
    if (i >= 0 && shapes[i].type === 'text') { setTool('select'); selected = i; canvas.setPointerCapture(e.pointerId); drag = { from: [x, y], orig: shapes }; paint(); }
    else openText({ type: 'text', x1: x, y1: y, color, width, ...textStyle }, -1);
    return;
  }
  if (tool === 'number') {
    const n = shapes.filter(s => s.type === 'number').reduce((m, s) => Math.max(m, s.n), 0) + 1;
    change([...shapes, { type: 'number', x1: x, y1: y, n, color, width }]);
    return;
  }
  if (tool === 'crop' && cropBox) { cropDown(e, x, y); return; }
  if (tool === 'picker') { pickColor(x, y).catch(err => toast(t('failed')(err))); return; }
  if (tool === 'sticker') { change([...shapes, { type: 'sticker', x1: x, y1: y, text: sticker, color, width }]); return; }
  canvas.setPointerCapture(e.pointerId);
  if (tool === 'select') {
    const corner = cornerAt(x, y);
    if (corner) { drag = { from: [x, y], orig: shapes, corner }; paint(); return; }
    selected = Draw.hit(shapes, x, y, 8);
    if (selected >= 0) drag = { from: [x, y], orig: shapes };
  } else if (tool === 'crop') {
    drag = { crop: { x1: x, y1: y, x2: x, y2: y } };
  } else if (tool === 'pen' || tool === 'highlight') {
    drag = { shape: { type: tool, points: [[x, y]], color: tool === 'highlight' && color === COLORS[0] ? '#ffcc00' : color, width } };
  } else {
    drag = { shape: { type: tool, x1: x, y1: y, x2: x, y2: y, color, width } };
  }
  paint();
});

canvas.addEventListener('pointermove', e => {
  if (cropDrag) { cropMove(...point(e)); return; }
  if (!drag) return;
  const [x, y] = point(e);
  if (drag.orig) {
    drag.moved = true;
    const old = drag.orig[selected];
    const now = drag.corner ? resized(old, drag.corner, x, y, e.shiftKey) : Draw.move(old, x - drag.from[0], y - drag.from[1]);
    shapes = follow(drag.orig, selected, old, now);
  } else {
    const s = drag.shape || drag.crop;
    if (s.points) { if (e.shiftKey) s.points = [s.points[0], [x, s.points[0][1]]]; else s.points.push([x, y]); } else { s.x2 = x; s.y2 = y; }
  }
  paint();
});

function endDrag() {
  cropDrag = null;
  if (!drag) return;
  const d = drag; drag = null;
  if (d.orig) {
    if (d.moved) {
      const next = grow(shapes, base);
      const images = shapes[selected]?.type === 'image';
      shapes = d.orig; change(next.shapes, next.base);
      if (images) dropAnalysis();
    }
  } else if (d.crop) {
    if (!cropTo(Draw.box(d.crop))) paint();
  } else {
    const b = Draw.bounds(d.shape);
    if (b.w > 2 || b.h > 2) change([...shapes, d.shape]); else paint();
  }
}
canvas.addEventListener('pointerup', endDrag);
canvas.addEventListener('pointercancel', endDrag);

function cut(src, x, y, w, h) {
  const c = document.createElement('canvas');
  c.width = w; c.height = h;
  c.getContext('2d').drawImage(src, x, y, w, h, 0, 0, w, h);
  return c;
}

function edit(image, isNew = true) {
  // "캔버스에 추가"로 찍은 캡처는 지금 캔버스에 올린다
  // 새로 찍은 캡처는 설정이 켜져 있으면(기본) 바로 클립보드에 넣는다
  if (isNew && autoCopy()) copyShot(image);
  if (isNew && appendNext && base) { appendNext = false; addImage(image).catch(e => toast(t('failed')(e))); return; }
  if (isNew) { flushHistory(); closeHistory(); }
  base = image; shapes = []; undoStack = []; redoStack = []; selected = -1; drag = null;
  textinput.hidden = true;
  document.body.classList.add('has-shot');
  $('#empty').hidden = true; canvas.hidden = false;
  dropAnalysis();
  startCrop();
  if (isNew) histNew();
  paint();
}

const autoCopy = () => store.get('autocopy') !== '0';
async function copyShot(image) {
  try {
    const png = await new Promise(r => image.toBlob(r, 'image/png'));
    await invoke('copy_image', new Uint8Array(await png.arrayBuffer()));
    toast(t('copied'));
  } catch (e) { toast(t('failed')(e)); }
}

// ---- 영역 선택 ----
function paintOverlay() {
  const ctx = overlay.getContext('2d');
  ctx.drawImage(shotCanvas, 0, 0);
  ctx.fillStyle = 'rgba(0,0,0,.4)';
  ctx.fillRect(0, 0, overlay.width, overlay.height);
  const scale = overlay.width / window.innerWidth;
  ctx.font = `${14 * scale}px Pretendard, sans-serif`;
  let label = t(mode === 'window' ? 'winguide' : mode === 'scroll' ? 'scrollguide' : 'guide'), lx = shotFocus[0] + shotFocus[2] / 2, ly = shotFocus[1] + 32 * scale;
  if (tooSmall) label = t('scrollsmall');
  const box = mode === 'window' ? hover : sel;
  if (box) {
    const b = Draw.box(box);
    if (b.w >= 1 && b.h >= 1) {
      ctx.drawImage(shotCanvas, b.x, b.y, b.w, b.h, b.x, b.y, b.w, b.h);
      ctx.strokeStyle = '#0a84ff'; ctx.lineWidth = 2 * scale; ctx.strokeRect(b.x, b.y, b.w, b.h);
      if (!tooSmall) label = `${Math.round(b.w)} × ${Math.round(b.h)}`;
      lx = b.x + b.w / 2; ly = b.y > 40 * scale ? b.y - 20 * scale : b.y + b.h + 20 * scale;
    }
  }
  ctx.textAlign = 'center'; ctx.textBaseline = 'middle';
  const w = ctx.measureText(label).width + 24 * scale;
  ctx.fillStyle = 'rgba(0,0,0,.8)'; ctx.fillRect(lx - w / 2, ly - 14 * scale, w, 28 * scale);
  ctx.fillStyle = '#fff'; ctx.fillText(label, lx, ly);
}

function windowAt(x, y) {
  const w = shotWins.find(w => x >= w.x && x < w.x + w.w && y >= w.y && y < w.y + w.h);
  if (!w) return null;
  return { x1: Math.max(0, w.x), y1: Math.max(0, w.y), x2: Math.min(shotCanvas.width, w.x + w.w), y2: Math.min(shotCanvas.height, w.y + w.h) };
}

// 안내 글을 띄울 자리(마우스가 있던 모니터)와 스크롤 영역이 작다는 표시
let shotFocus = [0, 0, 0, 0], tooSmall = false;

async function onCaptured(kind) {
  const bytes = await invoke('shot_png');
  const bmp = await createImageBitmap(new Blob([bytes], { type: 'image/png' }));
  shotCanvas = cut(bmp, 0, 0, bmp.width, bmp.height);
  $('#help').close(); $('#settings').close(); closePopups();
  if (kind === 'full') {
    closeOverlay(); edit(shotCanvas);
  } else {
    sel = null; hover = null; mode = kind;
    tooSmall = false;
    shotWins = await invoke('shot_windows');
    shotFocus = await invoke('shot_focus') || [0, 0, shotCanvas.width, shotCanvas.height];
    overlay.width = shotCanvas.width; overlay.height = shotCanvas.height;
    overlay.hidden = false;
    document.body.classList.add('selecting');
    paintOverlay();
  }
  await invoke('show_ready');
}

function closeOverlay() {
  overlay.hidden = true;
  document.body.classList.remove('selecting');
  sel = null;
}

async function finishSelection(b) {
  const x = Math.round(b.x), y = Math.round(b.y), w = Math.round(b.w), h = Math.round(b.h);
  if (mode === 'scroll') {
    // 낮은 영역은 화면끼리 겹치지 않아 이어 붙일 수 없다. 창을 닫지 말고 다시 고르게 한다
    if (w < 40 || h < 200) { tooSmall = true; sel = null; paintOverlay(); return; }
    await invoke('leave_overlay', { hide: true });
    closeOverlay();
    await invoke('scroll_capture', { x, y, w, h, lang }).catch(e => toast(t('failed')(e)));
    return;
  }
  store.set('last', JSON.stringify({ x, y, w, h }));
  const image = cut(shotCanvas, x, y, w, h);
  await invoke('leave_overlay', { hide: false });
  closeOverlay(); edit(image);
  await invoke('show_ready');
}

async function cancelSelection() {
  appendNext = false;
  await invoke('leave_overlay', { hide: true });
  closeOverlay();
}

overlay.addEventListener('pointerdown', e => {
  if (e.button === 2) { cancelSelection(); return; }
  const [x, y] = point(e, overlay);
  if (mode === 'window') {
    const b = windowAt(x, y);
    if (b) finishSelection(Draw.box(b));
    return;
  }
  overlay.setPointerCapture(e.pointerId);
  tooSmall = false;
  sel = { x1: x, y1: y, x2: x, y2: y };
});
overlay.addEventListener('pointermove', e => {
  if (mode === 'window') { hover = windowAt(...point(e, overlay)); paintOverlay(); return; }
  if (!sel) return;
  [sel.x2, sel.y2] = point(e, overlay);
  paintOverlay();
});
overlay.addEventListener('pointerup', () => {
  if (!sel) return;
  const b = Draw.box(sel);
  if (b.w >= 4 && b.h >= 4) finishSelection(b); else { sel = null; paintOverlay(); }
});
overlay.addEventListener('contextmenu', e => e.preventDefault());

function selectionKey(e) {
  if (e.key === 'Escape') cancelSelection();
  else if (mode === 'scroll') return;
  else if (e.key === 'Tab') { mode = mode === 'window' ? 'region' : 'window'; sel = hover = null; paintOverlay(); }
  else if (e.key === 'Enter') finishSelection({ x: 0, y: 0, w: shotCanvas.width, h: shotCanvas.height });
  else if (e.code === 'KeyR') {
    const l = JSON.parse(store.get('last') || 'null');
    if (l && l.x + l.w <= shotCanvas.width && l.y + l.h <= shotCanvas.height) finishSelection(l);
  }
}

// ---- 내보내기 ----
async function exportPng() {
  commitText();
  const out = document.createElement('canvas');
  Draw.render(out, base, shapes);
  const blob = await new Promise(r => out.toBlob(r, 'image/png'));
  return new Uint8Array(await blob.arrayBuffer());
}

async function sendPdf(mode) {
  if (!base) return;
  closePopups();
  try {
    const r = await invoke('send_pdf', await exportPng(), { headers: { mode } });
    toast(t(r === 'launched' ? 'pdflaunched' : 'pdfsent'));
  } catch (e) { toast(e === 'nopdf' || e === 'oldpdf' ? t(e) : t('failed')(e)); }
}

// ---- 자동 가림과 글자 인식 ----
function dropAnalysis() { analysis = null; panel = null; unchecked.clear(); renderSide(); }

async function openPanel(name) {
  if (!base) return;
  panel = panel === name ? null : name;
  if (panel) setTool('select');
  renderSide();
  if (!panel || analysis) return;
  const image = base;
  analysis = 'loading'; renderSide();
  const out = document.createElement('canvas');
  await Promise.all(shapes.filter(s => s.type === 'image').map(s => Draw.load(s.data)));
  Draw.render(out, image, shapes.filter(s => s.type === 'image'));
  const blob = await new Promise(r => out.toBlob(r, 'image/png'));
  try {
    const result = await invoke('analyze', new Uint8Array(await blob.arrayBuffer()));
    if (image === base) analysis = result;  // 그사이 자르거나 새로 캡처했으면 버린다
  } catch (e) {
    analysis = null; panel = null; throw e;
  } finally { renderSide(); }
}

const el = (tag, props = {}, ...kids) => { const e = Object.assign(document.createElement(tag), props); e.append(...kids); return e; };

function checkbox(checked, onchange) {
  const c = el('input', { type: 'checkbox', checked });
  c.addEventListener('change', () => onchange(c.checked));
  return c;
}

// 펼침 버튼은 그 안의 도구를 쓰는 중이면 켜진 모습이 된다
function markGroups() {
  document.querySelectorAll('.grouptrigger').forEach(b => b.classList.toggle('on', !!b.parentElement.querySelector('.popup .on')));
}

function renderSide() {
  const side = $('#side');
  side.hidden = !panel;
  document.querySelectorAll('[data-panel]').forEach(b => b.classList.toggle('on', b.dataset.panel === panel));
  markGroups();
  if (!panel) { requestAnimationFrame(paint); return; }
  const kids = [el('h3', { textContent: t(panel === 'redact' ? 'redact' : 'ocr') })];
  if (!analysis || analysis === 'loading') kids.push(el('p', { textContent: t('reading') }));
  else if (analysis.ocr_error && panel === 'redact') kids.push(el('p', { textContent: t('failed')(analysis.ocr_error) }));
  else if (panel === 'redact') kids.push(...redactPanel());
  else kids.push(...textPanel());
  if (analysis && analysis !== 'loading' && analysis.install_command) kids.push(el('div', { className: 'copytext', textContent: analysis.install_command }));
  side.replaceChildren(...kids);
  requestAnimationFrame(paint);
}

function redactPanel() {
  const found = analysis.found;
  if (!found.length) return [el('p', { textContent: t('none') }), el('p', { textContent: t('caution') })];
  const kids = [el('p', { textContent: t('review') }), el('div', { className: 'row' }, el('b', { textContent: t('found') }), el('b', { textContent: found.length.toLocaleString() }))];
  for (const kind of new Set(found.map(f => f.kind))) {
    const items = found.map((f, i) => [f, i]).filter(([f]) => f.kind === kind);
    const on = items.filter(([, i]) => !unchecked.has(i)).length;
    const all = checkbox(on === items.length, v => { items.forEach(([, i]) => v ? unchecked.delete(i) : unchecked.add(i)); renderSide(); });
    all.indeterminate = on > 0 && on < items.length;
    kids.push(el('label', { className: 'redact-type' }, all, el('b', { textContent: items[0][0][`label_${lang}`] }), el('span', { textContent: items.length.toLocaleString() })));
    for (const [f, i] of items) {
      kids.push(el('label', { className: 'redact-item' }, checkbox(!unchecked.has(i), v => { v ? unchecked.delete(i) : unchecked.add(i); renderSide(); }),
        el('span', { textContent: f.sure ? f.preview : `${f.preview} (${t('unsure')})` })));
    }
  }
  const seg = el('div', { className: 'seg' }, ...['solid', 'mosaic'].map(s => {
    const b = el('button', { textContent: t(s), className: s === style ? 'on' : '' });
    b.addEventListener('click', e => { e.stopPropagation(); style = s; if (s === 'mosaic') toast(t('mosaicWarn')); renderSide(); });
    return b;
  }));
  const apply = el('button', { className: 'btn primary', textContent: t('apply'), disabled: found.every((_, i) => unchecked.has(i)) });
  apply.addEventListener('click', () => {
    const add = found.filter((_, i) => !unchecked.has(i)).flatMap(f => f.rects).map(([x, y, w, h]) => ({ type: style, x1: x - 2, y1: y - 2, x2: x + w + 2, y2: y + h + 2, color, width }));
    change([...shapes, ...add]);
    toast(t('applied')(add.length));
  });
  kids.push(el('p', { textContent: t('style') }), seg, el('p', { textContent: t('caution') }), apply);
  return kids;
}

// 상자를 줄로 묶어 읽는 순서의 글로 만든다
function readText(lines) {
  const rows = [];
  for (const l of [...lines].sort((a, b) => a.rect[1] - b.rect[1])) {
    const mid = l.rect[1] + l.rect[3] / 2;
    const row = rows.find(r => Math.abs(r.mid - mid) < l.rect[3] / 2);
    if (row) row.items.push(l); else rows.push({ mid, items: [l] });
  }
  return rows.map(r => r.items.sort((a, b) => a.rect[0] - b.rect[0]).map(l => l.text).join(' ')).join('\n');
}

function textPanel() {
  const block = (title, text, empty) => {
    if (!text) return [el('p', { textContent: empty })];
    const b = el('button', { className: 'btn', textContent: t('copytext') });
    b.addEventListener('click', () => invoke('copy_text', { text }).then(() => toast(t('copied')), e => toast(t('failed')(e))));
    return [el('p', { textContent: title }), el('div', { className: 'copytext', textContent: text }), b];
  };
  const kids = analysis.ocr_error ? [el('p', { textContent: t('failed')(analysis.ocr_error) })] : block(t('result'), readText(analysis.lines), t('notext'));
  if (analysis.codes.length) kids.push(...block(t('qr'), analysis.codes.join('\n'), ''));
  return kids;
}

// ---- 동작 ----
let updateBusy = null, updatePct = null;
function renderUpdate() {
  const label = updateBusy === 'checking' ? t('checking')
    : updateBusy ? (updatePct === 100 ? t('installing') : t('downloading')(updatePct))
    : newVersion ? t('update')(newVersion) : t('check');
  const b = $('#checkbtn'), top = $('#update');
  b.textContent = label; top.textContent = label;
  b.disabled = top.disabled = !!updateBusy;
  b.classList.toggle('primary', !!newVersion);
  top.hidden = !newVersion;
}

function applyTheme() {
  const set = store.get('theme') || 'system';
  document.documentElement.dataset.theme = set === 'system' ? (matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light') : set;
  document.querySelectorAll('[data-theme-set]').forEach(b => b.classList.toggle('on', b.dataset.themeSet === set));
  themeButton();
}
// 버튼에는 누르면 바뀔 화면을 그린다: 어두울 때 해, 밝을 때 달
function themeButton() {
  const b = $('#themebtn'), dark = document.documentElement.dataset.theme === 'dark';
  b.innerHTML = svg(dark ? 'sun' : 'moon');
  b.dataset.tip = t(dark ? 'tolight' : 'todark'); b.setAttribute('aria-label', b.dataset.tip);
}

async function loadFolders() { folders = await invoke('folders'); applyLang(); }
async function pickFolder(kind) {
  if (kind === 'history') await flushHistory();
  if (await invoke('folder_pick', { kind })) { await loadFolders();
    toast(t('moved')); }
}

function closePopups() { document.querySelectorAll('.popup').forEach(p => p.hidden = true); }

const capture = kind => { closePopups(); return invoke('start_capture', { mode: kind, delay }); };

const ACTIONS = {
  region: () => capture('region'),
  undo: () => step(undoStack, redoStack),
  redo: () => step(redoStack, undoStack),
  copy: async () => { if (!base) return; await invoke('copy_image', await exportPng()); toast(t('copied')); },
  save: async () => { if (!base) return; toast(t('saved')(await invoke('save_image', await exportPng()))); },
  saveas: async () => { if (!base) return; const p = await invoke('save_image_as', await exportPng()); if (p) toast(t('saved')(p)); },
  delay: () => { delay = { 0: 3, 3: 5, 5: 10 }[delay] || 0; store.set('delay', delay); applyLang(); },
  // 설정의 버튼 하나가 확인 → 설치 → 진행률로 바뀐다
  check: async () => {
    if (newVersion) return ACTIONS.install();
    $('#updatestate').textContent = '';
    updateBusy = 'checking'; renderUpdate();
    try { newVersion = await invoke('update_check'); if (!newVersion) $('#updatestate').textContent = t('latest'); }
    catch (e) { $('#updatestate').textContent = t('failed')(e); }
    updateBusy = null; renderUpdate();
  },
  install: async () => {
    updateBusy = 'downloading'; updatePct = null; $('#updatestate').textContent = ''; renderUpdate();
    try { await invoke('update_install'); }
    catch (e) { updateBusy = null; renderUpdate(); $('#updatestate').textContent = t('failed')(e); toast(t('failed')(e)); }
  },
  redact: () => openPanel('redact'),
  ocr: () => openPanel('ocr'),
  pin: async () => { if (base) await invoke('pin_open', await exportPng()); },
  history: () => openHistory(),
  histback: () => closeHistory(),
  histall: () => { histItems.forEach(i => histPicked.add(i.id)); markHistory(); },
  histnone: () => { histPicked.clear(); markHistory(); },
  histcopy: () => copyPicked(),
  histfolder: () => invoke('folder_open', { kind: 'history' }),
  histdelete: () => deletePicked(),
  imagetools: () => openImageDialog(),
  addregion: () => { closePopups(); appendNext = !!base; return capture('region'); },
  addhistory: () => openCombine(),
  addfile: () => { closePopups(); $('#addfile').click(); },
  blank: () => { closePopups(); edit(whiteCanvas(1600, 900)); },
  front: () => reorder(true),
  back: () => reorder(false),
  applycrop: () => applyCrop(),
  cancelcrop: () => setTool('select'),
  combine: () => openCombine(),
  opensave: () => invoke('folder_open', { kind: 'save' }),
  openhist: () => invoke('folder_open', { kind: 'history' }),
  picksave: () => pickFolder('save'),
  pickhist: () => pickFolder('history'),
  pdfnew: () => sendPdf('new'),
  pdfadd: () => sendPdf('add'),
  theme: () => { store.set('theme', document.documentElement.dataset.theme === 'dark' ? 'light' : 'dark'); applyTheme(); },
  histclear: async () => {
    await flushHistory();
    const n = (await invoke('history_list')).length;
    if (!n) return toast(t('nostored'));
    $('#cleartext').textContent = t('clearwarn')(n);
    $('#clearask').showModal();
  },
  histclearok: async () => { $('#clearask').close(); clearTimeout(histTimer); histId = null; histTrash = []; await invoke('history_prune', { days: 0 }); histItems = []; histPicked.clear(); if (!$('#history').hidden) renderHistory(); toast(t('cleared')); },
  settings: () => { closePopups(); $('#settings').showModal(); },
  help: () => { closePopups(); recording = null; renderKeys(); $('#help').showModal(); },
  resetkeys: () => resetKeys(),
};
const run = name => Promise.resolve(ACTIONS[name]()).catch(e => toast(t('failed')(e)));

document.addEventListener('click', e => {
  const wrap = e.target.closest('.popup-wrap');
  const b = e.target.closest('button');
  const opener = b && b.dataset.popup;
  document.querySelectorAll('.popup').forEach(p => { if (p.id !== opener && !(wrap && wrap.contains(p))) p.hidden = true; });
  if (!b) return;
  const d = b.dataset;
  if (opener) { const p = $(`#${opener}`); p.hidden = !p.hidden; if (!p.hidden) keepInside(p); }
  if (d.act) { if (d.act !== 'undo' && d.act !== 'redo') commitText(); run(d.act); }
  if (d.cap) capture(d.cap).catch(err => toast(t('failed')(err)));
  if (d.tool && !opener) { setTool(d.tool); closePopups(); }
  if (d.cropmode) { cropMode = d.cropmode; store.set('cropMode', cropMode); setTool('crop'); closePopups(); }
  if (d.autocopy !== undefined) { store.set('autocopy', d.autocopy); applyLang(); }
  if (d.days !== undefined) { store.set('histDays', d.days); if (d.days === '0') { clearTimeout(histTimer); histId = null; } applyLang(); }
  if (d.screen) { screens[d.screen] = d.all === '1'; paintScreens(); invoke('set_screens', { fullAll: screens.full_all, pickAll: screens.pick_all }).catch(e => toast(t('failed')(e))); }
  if (d.lang) { lang = d.lang; store.set('lang', lang); applyLang(); }
  if (d.themeSet) { store.set('theme', d.themeSet); applyTheme(); }
  if (d.delcolor) { saveColors(customColors().filter(c => c !== d.delcolor)); return; }
  if (d.color) {
    color = d.color;
    showColor();
    if (selected >= 0) change(shapes.map((s, i) => i === selected ? { ...s, color } : s));
  }
  b.blur();
});

// 창 오른쪽을 넘는 팝업은 왼쪽으로 당긴다
function keepInside(p) {
  p.style.left = '0';
  const over = p.getBoundingClientRect().right - window.innerWidth + 8;
  if (over > 0) p.style.left = `${-over}px`;
}

function showColor() {
  document.querySelectorAll('[data-color]').forEach(x => x.classList.toggle('on', x.dataset.color === color));
}

document.addEventListener('keydown', e => {
  if (!overlay.hidden) { e.preventDefault(); selectionKey(e); return; }
  if (e.target === textinput) {
    const flag = (e.ctrlKey || e.metaKey) && { KeyB: 'bold', KeyI: 'italic', KeyU: 'underline' }[e.code];
    if (flag) { e.preventDefault(); setTextStyle({ [flag]: !JSON.parse(textinput.dataset.shape)[flag] }); return; }
    // Enter로 끝내고 Shift+Enter로 줄을 바꾼다
    if (e.key === 'Enter' && !e.shiftKey && !e.isComposing) { e.preventDefault(); commitText(); }
    if (e.key === 'Escape') cancelText();
    return;
  }
  if (document.querySelector('dialog[open]') || /^(INPUT|TEXTAREA)$/.test(e.target.tagName) && e.target.type !== 'checkbox' && e.target.type !== 'range') return;
  if (!$('#history').hidden) { historyKey(e); return; }
  if (cropBox && e.key === 'Enter') { e.preventDefault(); applyCrop(); return; }
  if (cropBox && e.key === 'Escape') { setTool('select'); return; }
  if (e.key === '?') { run('help'); return; }
  if (e.key === 'Escape') {
    if (document.querySelector('.popup:not([hidden])')) closePopups();
    else if (panel) { panel = null; renderSide(); }
    else if (selected >= 0) { selected = -1; paint(); }
    else invoke('leave_overlay', { hide: true });
    return;
  }
  const c = combo(e), act = actionOf(c) || (c === 'Backspace' && keymap.remove === 'Delete' ? 'remove' : '') || (c === 'Ctrl+Shift+Z' ? 'redo' : '');
  if (!act) return;
  if (act.startsWith('tool.')) { if (base) setTool(act.slice(5)); return; }
  if (act === 'remove') {
    if (selected >= 0) { const i = selected; selected = -1; change(shapes.filter((_, n) => n !== i)); }
    return;
  }
  // 패널에서 글자를 끌어 선택했으면 그 글자를 복사한다
  if (act === 'copy' && !getSelection().isCollapsed) return;
  e.preventDefault();
  run(act === 'newcap' ? 'region' : act);
});

// 툴팁은 버튼 위에, 위에 자리가 없으면 아래에 둔다
document.addEventListener('pointerover', e => {
  const el = e.target.closest('[data-tip]'), tip = $('#tip');
  tip.hidePopover();
  if (!el) return;
  tip.textContent = el.dataset.tip; tip.showPopover();
  const r = el.getBoundingClientRect(), h = tip.offsetHeight;
  tip.style.left = `${Math.min(r.left, window.innerWidth - tip.offsetWidth - 4)}px`;
  tip.style.top = `${r.top - h - 4 < 0 ? r.bottom + 4 : r.top - h - 4}px`;
});

document.querySelectorAll('[data-icon]').forEach(e => e.innerHTML = svg(e.dataset.icon));

function barButton(id) {
  const tool = TOOLS.find(x => x[0] === id);
  const b = el('button', { className: 'icon', innerHTML: svg(tool ? tool[2] : id) });
  if (tool) b.dataset.tool = id;
  else { b.dataset.act = id; b.dataset.tipkey = id; if (id === 'ocr') b.dataset.panel = id; }
  return b;
}

function menuItem(id, icon) {
  return el('button', { type: 'button', innerHTML: svg(icon) }, el('span'));
}

function barGroup({ id, tools }) {
  const trigger = el('button', { className: 'icon grouptrigger', innerHTML: svg(id === 'redact' ? 'redact' : id) + `<span class="chev">${svg('down')}</span>` });
  trigger.dataset.popup = `${id}menu`;
  trigger.dataset.tipkey = id;
  const menu = el('div', { className: 'popup menu', id: `${id}menu`, hidden: true });
  if (id === 'redact') {
    const auto = menuItem('redact', 'redact');
    auto.dataset.act = 'redact'; auto.dataset.panel = 'redact';
    menu.append(auto);
  }
  for (const name of tools) {
    const b = menuItem(name, TOOLS.find(x => x[0] === name)[2]);
    b.dataset.tool = name;
    menu.append(b);
  }
  if (id === 'sticker') menu.append(el('div', { id: 'stickers' }));
  return el('div', { className: 'popup-wrap' }, trigger, menu);
}

$('#tools').replaceChildren(...GROUPS.map(g => el('div', { className: 'toolgroup' }, ...g.map(x => typeof x === 'string' ? barButton(x) : barGroup(x)))));
$('#moremenu').replaceChildren(el('b', { textContent: '' }), ...MORE.map(id => {
  const b = menuItem(id, TOOLS.find(x => x[0] === id)[2]);
  b.dataset.tool = id;
  return b;
}));
$('#moremenu b').dataset.i = 'more';
for (const act of ['imagetools']) {
  const b = el('button', { innerHTML: svg(act) }, el('span'));
  b.dataset.act = act;
  $('#moremenu').append(b);
}
// 자르기 버튼은 두 방식을 고르는 메뉴를 연다
const cropButton = $('#tools [data-tool=crop]');
cropButton.dataset.popup = 'cropmenu';
const cropWrap = el('div', { className: 'popup-wrap' });
cropButton.replaceWith(cropWrap);
cropWrap.append(cropButton, el('div', { className: 'popup menu', id: 'cropmenu', hidden: true }, ...['edges', 'area'].map(m => {
  const b = el('button', { type: 'button' });
  b.dataset.cropmode = m; b.dataset.i = `crop_${m}`;
  return b;
})));
for (const act of ['imagetools']) {
  const b = el('button', { innerHTML: svg(act) }, el('span'));
  b.dataset.act = act;
  $('#moremenu').append(b);
}
const customColors = () => JSON.parse(store.get('colors') || '[]');
function renderColors() {
  const swatch = c => { const b = el('button', { className: 'swatch', ariaLabel: c }); b.dataset.color = c; b.style.background = c; return b; };
  const add = el('input', { type: 'color', id: 'addcolor', value: color, ariaLabel: 'add color' });
  add.addEventListener('change', () => {
    const c = add.value;
    if (![...COLORS, ...customColors()].includes(c)) saveColors([...customColors(), c].slice(-14));
    color = c; showColor();
    if (selected >= 0) change(shapes.map((s, i) => i === selected ? { ...s, color } : s));
  });
  $('#colors').replaceChildren(...COLORS.map(swatch), el('label', { className: 'addcolor' }, add));
  // 직접 만든 색은 따로 펼쳐 본다. 옵션 줄의 너비가 늘지 않는다
  $('#savedwrap').hidden = !customColors().length;
  $('#saved').replaceChildren(...customColors().map(c => {
    const del = el('button', { className: 'delcolor', innerHTML: svg('close'), ariaLabel: `delete ${c}` });
    del.dataset.delcolor = c;
    return el('span', { className: 'custom' }, swatch(c), del);
  }));
  showColor();
}
function saveColors(list) { store.set('colors', JSON.stringify(list)); renderColors(); }
renderColors();
showColor();
$('#size').value = width;
$('#sizeout').textContent = `${width} px`;
$('#size').addEventListener('input', e => { width = +e.target.value; store.set('width', width); $('#sizeout').textContent = `${width} px`; });
// 선택한 글 상자나 도형의 크기도 같이 바꾼다
$('#size').addEventListener('change', () => {
  if (selected >= 0) change(shapes.map((s, i) => i === selected && s.type !== 'text' ? { ...s, width } : s));
});
window.addEventListener('resize', () => overlay.hidden ? paint() : paintOverlay());

applyTheme();
applyLang();
setTool('arrow');
window.__TAURI__.event.listen('captured', e => onCaptured(e.payload).catch(err => { closeOverlay(); invoke('leave_overlay', { hide: false }); invoke('show_ready'); toast(t('failed')(err)); }));
window.__TAURI__.event.listen('update-progress', e => { updatePct = e.payload; renderUpdate(); });
window.__TAURI__.event.listen('scroll-single', () => toast(t('scrollsingle')));
window.__TAURI__.event.listen('capture-error', e => toast(t('failed')(e.payload)));
// 모니터 범위 설정은 전역 단축키가 Rust에서 읽으므로 Rust에 저장한다
let screens = { full_all: false, pick_all: true };
const paintScreens = () => document.querySelectorAll('[data-screen]').forEach(e => e.classList.toggle('on', screens[e.dataset.screen] === (e.dataset.all === '1')));
invoke('screens').then(s => { if (s) screens = s; paintScreens(); });
invoke('get_hotkeys').then(h => { globals = h.keys; hotkey = [h.keys.region || '', h.ok]; applyLang(); });
window.__TAURI__.event.listen('hotkeys-changed', () => invoke('get_hotkeys').then(h => { globals = h.keys; hotkey = [h.keys.region || '', h.ok]; applyLang(); }));
loadFolders();
invoke('name_rule').then(v => $('#namerule').value = v);
$('#namerule').addEventListener('change', e => invoke('set_name_rule', { rule: e.target.value }).catch(err => toast(t('failed')(err))));
invoke('app_version').then(v => $('#version').textContent = v);
// 켤 때 한 번 확인한다. 실패하면(오프라인 등) 조용히 넘어가고 설정에서 다시 확인할 수 있다.
invoke('update_check').then(v => { newVersion = v; applyLang(); }, () => {});
// 기간이 지난 히스토리와 휴지통을 비운다. 0(끄기)은 전부 지우기가 아니라 새로 보관하지 않는 것이다
addEventListener('load', () => invoke('history_prune', { days: +(store.get('histDays') ?? 7) || 36500 }).catch(() => {}));
