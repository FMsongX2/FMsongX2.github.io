(() => {
  const root = document.documentElement;

  // Theme: follows the system until the visitor picks one.
  const systemDark = matchMedia("(prefers-color-scheme: dark)");
  const currentTheme = () => root.dataset.theme || (systemDark.matches ? "dark" : "light");
  const applyCodeTheme = (theme) => {
    for (const link of document.querySelectorAll("link[data-code-theme]")) {
      link.media = link.dataset.codeTheme === theme ? "all" : "not all";
    }
  };
  document.querySelector("[data-theme-toggle]")?.addEventListener("click", () => {
    const next = currentTheme() === "dark" ? "light" : "dark";
    root.dataset.theme = next;
    applyCodeTheme(next);
    try {
      localStorage.setItem("theme", next);
    } catch {
      // Storage can be unavailable (private mode); the choice then lasts for this page only.
    }
  });

  // Header: slides back in while scrolling up.
  const header = document.querySelector(".site-header");
  if (header) {
    let lastY = scrollY;
    addEventListener(
      "scroll",
      () => {
        const y = scrollY;
        header.dataset.revealed = String(y > header.offsetHeight && y < lastY);
        lastY = y;
      },
      { passive: true },
    );
  }

  // Post search: filters the cards on the page against the full-text index.
  const searchInput = document.querySelector("[data-post-search]");
  if (searchInput) {
    const cards = [...document.querySelectorAll("[data-post-card]")].map((element) => ({
      element,
      path: new URL(element.querySelector("[data-post-link]").href).pathname,
      tags: element.dataset.tags,
    }));
    const status = document.querySelector("[data-search-status]");
    let documents;
    const loadDocuments = () =>
      (documents ??= fetch(searchInput.dataset.index)
        .then((response) => response.json())
        .then(
          (items) =>
            new Map(
              items.map((item) => [
                new URL(item.url, location.href).pathname,
                [item.title, item.description, item.body].filter(Boolean).join("\n").toLowerCase(),
              ]),
            ),
        ));

    const filter = async () => {
      const query = searchInput.value.trim().toLowerCase();
      const texts = query ? await loadDocuments() : null;
      if (searchInput.value.trim().toLowerCase() !== query) return;
      let shown = 0;
      for (const card of cards) {
        const hit = !query || (texts.get(card.path) ?? "").includes(query) || card.tags.includes(query);
        card.element.hidden = !hit;
        card.element.classList.toggle("is-first", hit && shown === 0);
        if (hit) shown += 1;
      }
      status.hidden = !query;
      status.textContent = shown ? `총 ${shown}개의 포스트를 찾았습니다.` : "검색 결과가 없습니다.";
    };

    searchInput.addEventListener("input", filter);
    searchInput.form.addEventListener("submit", (event) => event.preventDefault());
    const focusFromHash = () => {
      if (location.hash === "#search") searchInput.focus();
    };
    addEventListener("hashchange", focusFromHash);
    focusFromHash();
    document.querySelector("[data-search-link]")?.addEventListener("click", (event) => {
      event.preventDefault();
      searchInput.focus();
    });
  }

  // Copy link buttons.
  for (const button of document.querySelectorAll("[data-copy-link]")) {
    button.addEventListener("click", async () => {
      await navigator.clipboard.writeText(location.href.split("#")[0]);
      button.querySelector(".copy-feedback")?.remove();
      const feedback = document.createElement("span");
      feedback.className = "copy-feedback";
      feedback.setAttribute("role", "status");
      feedback.textContent = "링크가 복사되었습니다.";
      button.append(feedback);
      setTimeout(() => feedback.remove(), 2000);
    });
  }

  // Series card inside a post.
  const foldButton = document.querySelector("[data-series-card-fold]");
  if (foldButton) {
    const list = document.querySelector("[data-series-card-list]");
    const label = foldButton.querySelector("[data-series-card-fold-label]");
    foldButton.addEventListener("click", () => {
      list.hidden = !list.hidden;
      foldButton.setAttribute("aria-expanded", String(!list.hidden));
      label.textContent = list.hidden ? "목록 보기" : "숨기기";
    });
  }

  // Series page sort order.
  const sortButton = document.querySelector("[data-series-sort]");
  if (sortButton) {
    const list = document.querySelector("[data-series-list]");
    const label = sortButton.querySelector("[data-series-sort-label]");
    sortButton.addEventListener("click", () => {
      const order = list.dataset.order === "desc" ? "asc" : "desc";
      list.dataset.order = order;
      sortButton.dataset.order = order;
      label.textContent = order === "desc" ? "내림차순" : "오름차순";
    });
  }

  // Table of contents: highlights the last heading scrolled past.
  const toc = document.querySelector("[data-toc]");
  if (toc) {
    const entries = [...toc.querySelectorAll("a")]
      .map((link) => ({
        item: link.parentElement,
        heading: document.getElementById(decodeURIComponent(link.hash.slice(1))),
      }))
      .filter((entry) => entry.heading);
    const update = () => {
      const line = header.offsetHeight + 16;
      let active = null;
      for (const entry of entries) {
        if (entry.heading.getBoundingClientRect().top <= line) active = entry;
      }
      for (const entry of entries) entry.item.classList.toggle("is-active", entry === active);
    };
    addEventListener("scroll", update, { passive: true });
    update();
  }

  // Wide tables scroll inside their own box instead of the page.
  for (const table of document.querySelectorAll(".typography table")) {
    const wrapper = document.createElement("div");
    wrapper.className = "table-scroll";
    table.before(wrapper);
    wrapper.append(table);
  }
})();
