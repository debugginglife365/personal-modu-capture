'use strict';
const invoke = (...a) => window.__TAURI__.core.invoke(...a);
const img = document.getElementById('img');
let bytes, opacity = 1;
invoke('pin_image').then(b => {
  bytes = new Uint8Array(b);
  img.src = URL.createObjectURL(new Blob([bytes], { type: 'image/png' }));
});
const close = () => invoke('pin_close');
document.getElementById('close').addEventListener('click', close);
// 휠: 투명도. Esc: 닫기. Ctrl+C: 복사
addEventListener('wheel', e => { opacity = Math.min(1, Math.max(0.2, opacity - Math.sign(e.deltaY) * 0.1)); img.style.opacity = opacity; });
addEventListener('keydown', e => {
  if (e.key === 'Escape' || e.key === 'Delete') close();
  if ((e.ctrlKey || e.metaKey) && e.code === 'KeyC' && bytes) invoke('copy_image', bytes);
});
