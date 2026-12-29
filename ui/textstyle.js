// 글자 크기와 모양(굵게, 기울임, 밑줄, 취소선)
'use strict';
const TEXT_SIZES = [10, 12, 14, 16, 18, 24, 32, 48, 64, 96];
const TEXT_FLAGS = ['bold', 'italic', 'underline', 'strike'];
let textStyle = { size: 24, bold: true, italic: false, underline: false, strike: false, ...JSON.parse(localStorage.getItem('textStyle') || '{}') };

// 지금 손대는 글 상자: 입력 중인 것, 아니면 선택한 것
function activeText() {
  if (!textinput.hidden) return JSON.parse(textinput.dataset.shape);
  return shapes[selected]?.type === 'text' ? shapes[selected] : null;
}

function syncTextBar() {
  const s = activeText();
  $('#textbar').hidden = !base || !(s || tool === 'text');
  if ($('#textbar').hidden) return;
  $('#deltext').hidden = !s;
  const now = s ? { ...textStyle, ...Draw.textStyle(s) } : textStyle;
  if (document.activeElement !== $('#fontsize')) $('#fontsize').value = now.size;
  TEXT_FLAGS.forEach(f => $(`[data-flag="${f}"]`).classList.toggle('on', !!now[f]));
}

function styleInput(s) {
  const k = canvas.getBoundingClientRect().width / canvas.width;
  Object.assign(textinput.style, {
    color: s.color, fontSize: `${Math.max(11, Draw.textStyle(s).size * k)}px`, fontWeight: s.bold === false ? 400 : 700,
    fontStyle: s.italic ? 'italic' : 'normal', textDecoration: [s.underline && 'underline', s.strike && 'line-through'].filter(Boolean).join(' '),
  });
}

function setTextStyle(patch) {
  textStyle = { ...textStyle, ...patch };
  localStorage.setItem('textStyle', JSON.stringify(textStyle));
  if (!textinput.hidden) {
    const s = { ...JSON.parse(textinput.dataset.shape), ...patch };
    textinput.dataset.shape = JSON.stringify(s);
    styleInput(s);
    textinput.focus();
  } else if (shapes[selected]?.type === 'text') {
    change(shapes.map((s, i) => i === selected ? { ...s, ...patch, ...measureText(s.text, { ...s, ...patch }) } : s));
  }
  syncTextBar();
}

const clampSize = v => Math.min(400, Math.max(6, Math.round(+v) || textStyle.size));
$('#fontsize').addEventListener('change', e => setTextStyle({ size: clampSize(e.target.value) }));
$('#fontsize').addEventListener('keydown', e => { if (e.key === 'Enter') { e.preventDefault(); setTextStyle({ size: clampSize(e.target.value) }); e.target.blur(); } });
$('#sizelist').replaceChildren(...TEXT_SIZES.map(n => {
  const b = el('button', { textContent: n });
  b.addEventListener('click', () => { closePopups(); setTextStyle({ size: n }); });
  return b;
}));
// 버튼을 눌러도 입력 중인 글에서 커서가 빠지지 않게 한다
$('#textbar').addEventListener('mousedown', e => { if (e.target.closest('button')) e.preventDefault(); });
TEXT_FLAGS.forEach(f => $(`[data-flag="${f}"]`).addEventListener('click', () => setTextStyle({ [f]: !($(`[data-flag="${f}"]`).classList.contains('on')) })));

// 입력 중이든 선택한 상태든 글 상자를 지운다. 되돌리기로 살릴 수 있다
function deleteText() {
  const i = textinput.hidden ? selected : editing;
  if (!textinput.hidden) { textinput.hidden = true; editing = -1; }
  if (i >= 0 && shapes[i]?.type === 'text') { selected = -1; change(shapes.filter((_, n) => n !== i)); }
  else paint();
}
$('#deltext').addEventListener('click', deleteText);
