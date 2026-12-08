// Template picker: a categorized sheet over the simulator, keyboard friendly.
window.TemplatePicker = (function () {
  let projects = [];
  let activeCategory = 'Semua';
  let lastTrigger = null;
  const order = ['Semua', 'Dasar', 'Input', 'Sensor', 'Output', 'Layar', 'Gerak', 'Otomasi', 'Bebas'];

  const modal = () => document.getElementById('template-modal');
  const grid = () => document.getElementById('tmpl-grid');
  const filters = () => document.getElementById('tmpl-filters');

  function categories() {
    const present = new Set(projects.map((p) => p.category).filter(Boolean));
    return order.filter((c) => c === 'Semua' || present.has(c));
  }

  function renderFilters() {
    const host = filters();
    if (!host) {
      return;
    }
    host.innerHTML = categories().map((category) => `
      <button type="button" class="tmpl-chip${category === activeCategory ? ' is-active' : ''}"
        data-category="${category}" aria-pressed="${category === activeCategory}">${category}</button>
    `).join('');
    host.querySelectorAll('[data-category]').forEach((btn) => {
      btn.addEventListener('click', () => {
        activeCategory = btn.dataset.category;
        renderFilters();
        renderGrid();
      });
    });
  }

  function renderGrid() {
    const host = grid();
    if (!host) {
      return;
    }
    const visible = projects.filter((p) => activeCategory === 'Semua' || p.category === activeCategory);
    host.innerHTML = visible.map((p) => `
      <button type="button" class="tmpl-item" data-template="${p.id}">
                  <span class="tmpl-card-title">${p.title.replace(/^\d+\.\s*/, '')}</span>
        <span class="tmpl-card-summary">${p.summary}</span>
        <span class="tmpl-card-meta">${p.parts.length} komponen · ${p.wires.length} kabel · ${p.level}</span>
      </button>
    `).join('');
    host.querySelectorAll('[data-template]').forEach((card) => {
      card.addEventListener('click', () => choose(card.dataset.template));
    });
  }

  function open(trigger) {
    lastTrigger = trigger || document.activeElement;
    if (!modal()) {
      return;
    }
    renderFilters();
    renderGrid();
    modal().hidden = false;
    document.body.classList.add('has-modal');
    const first = grid() && grid().querySelector('.tmpl-item');
    if (first) {
      first.focus();
    }
  }

  function close() {
    if (!modal() || modal().hidden) {
      return;
    }
    modal().hidden = true;
    document.body.classList.remove('has-modal');
    if (lastTrigger && typeof lastTrigger.focus === 'function') {
      lastTrigger.focus();
    }
  }

  function choose(id) {
    close();
    if (window.BelajarWorkbench) {
      window.BelajarWorkbench.selectProject(id);
    }
    const note = document.getElementById('step-explainer-text');
    if (note) {
      const found = projects.find((p) => p.id === id);
      const title = found ? found.title.replace(/^\d+\.\s*/, '') : 'Template';
      note.textContent = found && found.goal ? title + ' dimuat. ' + found.goal : 'Template dimuat. Tekan Jalankan untuk melihat hasilnya.';
    }
  }

  let pendingOpen = false;

  function openIfReady(trigger) {
    if (projects.length) {
      open(trigger);
      return;
    }
    pendingOpen = true;
  }

  function init(list) {
    projects = Array.isArray(list) ? list : [];
    if (pendingOpen && projects.length) {
      pendingOpen = false;
      setTimeout(() => open(), 120);
    }
    const openBtn = document.getElementById('btn-open-templates');
    if (openBtn) {
      openBtn.addEventListener('click', () => open(openBtn));
    }
    const closeBtn = document.getElementById('btn-close-templates');
    if (closeBtn) {
      closeBtn.addEventListener('click', close);
    }
    if (modal()) {
      modal().addEventListener('click', (ev) => {
        if (ev.target === modal()) {
          close();
        }
      });
    }
    document.addEventListener('keydown', (ev) => {
      if (ev.key === 'Escape') {
        close();
      }
    });
  }

  return { init, open, openIfReady, close };
})();