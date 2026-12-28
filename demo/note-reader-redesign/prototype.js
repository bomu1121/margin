(function () {
  const DOC_WIDTH = 1280;
  const body = document.body;
  const panes = Array.from(document.querySelectorAll('.pane'));
  const dataNode = document.getElementById('prototype-data');
  const prototypeData = dataNode
    ? JSON.parse(dataNode.textContent || '{}')
    : { occurrence: {}, counts: {}, layers: {} };
  let layoutFrame = 0;

  function syncSegment(control, value) {
    document.querySelectorAll('.seg[data-control="' + control + '"] button').forEach(function (button) {
      const active = button.dataset.value === value;
      button.classList.toggle('is-active', active);
      button.setAttribute('aria-pressed', String(active));
    });
  }

  function setMode(mode) {
    body.dataset.mode = mode;
    syncSegment('mode', mode);
    scheduleLayout(true);
  }

  function setTheme(theme) {
    body.dataset.theme = theme;
    syncSegment('theme', theme);
  }

  function setLayers(layout) {
    body.dataset.layers = layout;
    syncSegment('layers', layout);
    const copy = prototypeData.layers[layout] || {};
    const summary = document.querySelector('.js-layer-summary');
    const detail = document.querySelector('.js-layer-detail');
    if (summary) summary.textContent = copy.summary || '';
    if (detail) detail.textContent = copy.detail || '';
    scheduleLayout(false);
  }

  function setCompare(layout) {
    body.dataset.compare = layout;
    syncSegment('compare', layout);
    const copy = prototypeData.compare[layout] || {};
    const summary = document.querySelector('.js-compare-summary');
    const detail = document.querySelector('.js-compare-detail');
    if (summary) summary.textContent = copy.summary || '';
    if (detail) detail.textContent = copy.detail || '';
    scheduleLayout(false);
  }

  function syncCopy(note) {
    const summary = document.querySelector('.js-occurrence-summary');
    if (summary) summary.textContent = prototypeData.occurrence[note] || '';

    const counts = prototypeData.counts[note] || { current: 0, proposal: 0 };
    document.querySelectorAll('.js-current-count').forEach(function (node) {
      node.textContent = counts.current + ' 张视觉块';
    });
    document.querySelectorAll('.js-proposal-count').forEach(function (node) {
      node.textContent = counts.proposal + ' 张视觉块';
    });
  }

  function setNote(note) {
    body.dataset.note = note;
    document.querySelectorAll('.note-content').forEach(function (doc) {
      doc.hidden = doc.dataset.note !== note;
    });
    syncSegment('note', note);
    syncCopy(note);
    scheduleLayout(true);
  }

  function layoutPane(pane, resetScroll) {
    const canvas = pane.querySelector('.pane-canvas');
    const fit = pane.querySelector('.pane-fit');
    if (!canvas || !fit) return;

    const available = Math.max(1, canvas.clientWidth);
    const scale = Math.min(1, Math.max(0.2, available / DOC_WIDTH));
    const docs = Array.from(pane.querySelectorAll('.pane-doc'));
    let activeHeight = 1;

    docs.forEach(function (doc) {
      doc.style.transform = 'scale(' + scale + ')';
      if (!doc.hidden) activeHeight = Math.max(activeHeight, doc.offsetHeight);
    });

    fit.style.width = Math.floor(DOC_WIDTH * scale) + 'px';
    fit.style.height = Math.max(1, Math.ceil(activeHeight * scale)) + 'px';

    if (resetScroll) canvas.scrollTop = 0;
  }

  function layoutAll(resetScroll) {
    panes.forEach(function (pane) {
      const visible =
        body.dataset.mode === 'compare' ||
        (body.dataset.mode === 'current' && pane.classList.contains('pane--current')) ||
        ((body.dataset.mode === 'proposal' || body.dataset.mode === 'annotated') &&
          pane.classList.contains('pane--proposal'));
      if (!visible) return;
      layoutPane(pane, Boolean(resetScroll));
    });
  }

  function scheduleLayout(resetScroll) {
    window.cancelAnimationFrame(layoutFrame);
    layoutFrame = window.requestAnimationFrame(function () {
      layoutAll(resetScroll);
    });
  }

  function jumpToFirstVisual() {
    layoutAll(false);
    panes.forEach(function (pane) {
      const visible =
        body.dataset.mode === 'compare' ||
        (body.dataset.mode === 'current' && pane.classList.contains('pane--current')) ||
        ((body.dataset.mode === 'proposal' || body.dataset.mode === 'annotated') &&
          pane.classList.contains('pane--proposal'));
      if (!visible) return;
      const canvas = pane.querySelector('.pane-canvas');
      const doc = pane.querySelector('.pane-doc:not([hidden])');
      const target = doc && doc.querySelector('.yb-visual-frame');
      if (!canvas || !target) return;
      const top = target.getBoundingClientRect().top - canvas.getBoundingClientRect().top + canvas.scrollTop;
      canvas.scrollTop = Math.max(0, top - 18);
    });
  }

  document.querySelectorAll('.seg[data-control]').forEach(function (seg) {
    seg.addEventListener('click', function (event) {
      const button = event.target.closest('button[data-value]');
      if (!button) return;
      const control = seg.dataset.control;
      const value = button.dataset.value;
      if (control === 'mode') setMode(value);
      else if (control === 'note') setNote(value);
      else if (control === 'layers') setLayers(value);
      else if (control === 'compare') setCompare(value);
      else if (control === 'theme') setTheme(value);
    });
  });

  const resizeObserver = new ResizeObserver(function () {
    scheduleLayout(false);
  });
  panes.forEach(function (pane) {
    const canvas = pane.querySelector('.pane-canvas');
    if (canvas) resizeObserver.observe(canvas);
    pane.querySelectorAll('.pane-doc').forEach(function (doc) {
      resizeObserver.observe(doc);
    });
  });

  setTheme(body.dataset.theme || 'light');
  setLayers(body.dataset.layers || 'tri');
  setCompare(body.dataset.compare || 'matrix');
  setNote(body.dataset.note || 'orca');
  setMode(body.dataset.mode || 'compare');

  const jumpButton = document.getElementById('jumpVisual');
  if (jumpButton) jumpButton.addEventListener('click', jumpToFirstVisual);

  document.fonts.ready.then(function () {
    scheduleLayout(true);
  });
})();
