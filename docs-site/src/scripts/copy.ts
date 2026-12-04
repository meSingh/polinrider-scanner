// A Copy button on every code block in a Markdown page and on the run block.
// Copies the text exactly as shown. Without JavaScript there is no button,
// and the text can still be selected by hand.
// The same strokes as the site's own copy and clean icons (Icon.astro).
const svg = (d: string) =>
  `<svg viewBox="0 0 24 24" width="15" height="15" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${d}</svg>`;
const COPY = svg('<rect x="9" y="9" width="11" height="11" rx="2"/><path d="M5 15V5a1 1 0 0 1 1-1h10"/>');
const TICK = svg('<path d="m5 12.5 4.5 4.5L19 7"/>');
const label = (btn: HTMLButtonElement, text: string, icon = COPY) => {
  btn.innerHTML = `${icon}<span>${text}</span>`;
};

for (const pre of document.querySelectorAll<HTMLPreElement>('.prose pre, .code-block pre')) {
  let wrap = pre.parentElement!;
  if (!wrap.classList.contains('copy-wrap')) {
    wrap = document.createElement('div');
    wrap.className = 'copy-wrap';
    pre.replaceWith(wrap);
    wrap.append(pre);
  }
  const btn = document.createElement('button');
  btn.type = 'button';
  btn.className = 'copy-btn';
  label(btn, 'Copy');
  btn.setAttribute('aria-label', 'Copy to clipboard');
  btn.addEventListener('click', async () => {
    try {
      await navigator.clipboard.writeText(pre.innerText.replace(/\n$/, ''));
      btn.dataset.copied = '';
      label(btn, 'Copied', TICK);
    } catch {
      label(btn, 'Select and copy');
    }
    setTimeout(() => {
      delete btn.dataset.copied;
      label(btn, 'Copy');
    }, 2000);
  });
  wrap.append(btn);
}
