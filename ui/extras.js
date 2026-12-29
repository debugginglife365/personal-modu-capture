// 색 추출, 스티커 고르기, 그림 전체를 바꾸는 작업(보정, 합치기, 배경 꾸미기)
'use strict';
const STICKERS = ['✅', '❌', '❗', '❓', '⭐', '👍', '👉', '❤️'];
let sticker = STICKERS[0];
const BACKGROUNDS = [['#f2f2f7'], ['#1c1c1e'], ['#ffffff'], ['#0a84ff', '#64d2ff'], ['#ff9f0a', '#ff453a'], ['#30d158', '#0a84ff']];

async function pickColor(x, y) {
  const flat = document.createElement('canvas');
  Draw.render(flat, base, shapes);
  const [r, g, b] = flat.getContext('2d').getImageData(Math.floor(x), Math.floor(y), 1, 1).data;
  const hex = '#' + [r, g, b].map(v => v.toString(16).padStart(2, '0')).join('');
  color = hex; showColor();
  await invoke('copy_text', { text: hex });
  toast(t('picked')(hex));
}

// 지금 보이는 모습을 새 바탕으로 만든다(주석은 그림에 합쳐지고, 되돌리기로 풀 수 있다)
function flatten() {
  const flat = document.createElement('canvas');
  Draw.render(flat, base, shapes);
  return flat;
}

function canvasOf(w, h) { const c = document.createElement('canvas'); c.width = w; c.height = h; return c; }

function adjustImage(brightness, contrast) {
  const c = canvasOf(base.width, base.height), x = c.getContext('2d');
  x.filter = `brightness(${brightness}%) contrast(${contrast}%)`;
  x.drawImage(base, 0, 0);
  change(shapes, c);
}

function decorate(colors, pad) {
  const src = flatten(), c = canvasOf(src.width + pad * 2, src.height + pad * 2), x = c.getContext('2d');
  if (colors.length > 1) {
    const g = x.createLinearGradient(0, 0, c.width, c.height);
    colors.forEach((v, i) => g.addColorStop(i / (colors.length - 1), v));
    x.fillStyle = g;
  } else x.fillStyle = colors[0];
  x.fillRect(0, 0, c.width, c.height);
  x.save(); x.shadowColor = 'rgba(0,0,0,.3)'; x.shadowBlur = pad / 2; x.shadowOffsetY = pad / 6;
  x.beginPath(); x.roundRect(pad, pad, src.width, src.height, 12); x.fillStyle = '#ffffff'; x.fill(); x.restore();
  x.save(); x.beginPath(); x.roundRect(pad, pad, src.width, src.height, 12); x.clip(); x.drawImage(src, pad, pad); x.restore();
  change([], c);
}

// 다른 캡처(히스토리)를 아래나 오른쪽에 붙인다
async function combine(id, down) {
  const other = await createImageBitmap(await histImage(id, 'image'));
  const src = flatten();
  const c = down ? canvasOf(Math.max(src.width, other.width), src.height + other.height) : canvasOf(src.width + other.width, Math.max(src.height, other.height));
  const x = c.getContext('2d');
  x.fillStyle = '#ffffff'; x.fillRect(0, 0, c.width, c.height);
  x.drawImage(src, 0, 0);
  x.drawImage(other, down ? 0 : src.width, down ? src.height : 0);
  change([], c);
}

function openImageDialog() {
  if (!base) return;
  closePopups(); commitText();
  $('#bright').value = 100; $('#contrast').value = 100;
  $('#imagetools').showModal();
}

async function openCombine() {
  if (!base) return;
  closePopups(); commitText();
  await flushHistory();
  const ids = (await invoke('history_list')).map(i => i.id).filter(id => id !== histId).slice(0, 24);
  const box = $('#combinelist');
  box.replaceChildren(...ids.map(id => {
    const img = el('img', { alt: histWhen(id) });
    histImage(id, 'image').then(b => { img.onload = () => URL.revokeObjectURL(img.src); img.src = URL.createObjectURL(b); });
    const b = el('button', { className: 'pick', ariaLabel: histWhen(id) }, img);
    b.addEventListener('click', () => { $('#combine').close(); combine(id, $('#combinedown').checked).catch(e => toast(t('failed')(e))); });
    return b;
  }));
  if (!ids.length) box.append(el('p', { textContent: t('nocombine') }));
  $('#combine').showModal();
}

$('#bglist').replaceChildren(...BACKGROUNDS.map(colors => {
  const b = el('button', { className: 'swatch', ariaLabel: colors.join(' ') });
  b.style.background = colors.length > 1 ? `linear-gradient(135deg, ${colors.join(',')})` : colors[0];
  b.addEventListener('click', () => { $('#imagetools').close(); decorate(colors, +$('#pad').value); });
  return b;
}));
$('#applyadjust').addEventListener('click', () => { $('#imagetools').close(); adjustImage(+$('#bright').value, +$('#contrast').value); });
$('#stickers').replaceChildren(...STICKERS.map(v => {
  const b = el('button', { className: 'stickerbtn', textContent: v });
  b.addEventListener('click', e => { e.stopPropagation(); sticker = v; closePopups(); setTool('sticker'); });
  return b;
}));
