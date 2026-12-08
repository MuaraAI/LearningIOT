// LearningIOT UI kit: single source for shared chrome and cards.
// Static HTML in index.html is the first paint; this kit is the authority
// that keeps header, footer, and repeated cards consistent.
window.UiKit = (function () {
  const NAV_ITEMS = [
    { view: 'materi', label: 'Materi' },
    { view: 'simulator', label: 'Simulator' },
    { view: 'komponen', label: 'Komponen' },
    { view: 'koleksi', label: 'Koleksi' },
  ];

  function escapeHtml(text) {
    return String(text)
      .replaceAll('&', '&amp;')
      .replaceAll('<', '&lt;')
      .replaceAll('>', '&gt;')
      .replaceAll('"', '&quot;');
  }

  function syncHeader(activeView) {
    const nav = document.querySelector('.primary-nav');
    if (!nav) return;
    // Rebuild nav from NAV_ITEMS so no stale duplicate button can survive.
    nav.replaceChildren(
      ...NAV_ITEMS.map((item) => {
        const btn = document.createElement('button');
        btn.type = 'button';
        btn.className = 'nav-tab';
        btn.dataset.view = item.view;
        btn.setAttribute('aria-pressed', String(item.view === activeView));
        btn.textContent = item.label;
        return btn;
      })
    );
  }

  function setEngineStatus(runtime) {
    const el = document.getElementById('engine-status');
    if (el) el.textContent = runtime || 'Laravel Rust';
  }

  function emptyCollection({ title, hint, actionLabel }) {
    return '<div class="empty-collection">'
      + '<p><strong>' + escapeHtml(title) + '</strong></p>'
      + '<p class="muted-text">' + escapeHtml(hint) + '</p>'
      + (actionLabel ? '<button type="button" class="control-btn primary-btn" data-empty-action>' + escapeHtml(actionLabel) + '</button>' : '')
      + '</div>';
  }

  function projectMetaLine(p) {
    const parts = (p.parts || []).length;
    const wires = (p.wires || []).length;
    return parts + ' komponen, ' + wires + ' kabel';
  }

  return { NAV_ITEMS, escapeHtml, syncHeader, setEngineStatus, emptyCollection, projectMetaLine };
})();
